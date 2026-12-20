# Записи 456001–457000

[По модулям](README.md) · [Предыдущий том](symbols-0456.md) · [Следующий том](symbols-0458.md)

<a id="sym-456001"></a>

## UE::GPUTextureTransfer::Private::FVulkanTextureTransfer::CreateGPUResource_Impl

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/VulkanTextureTransfer.cpp, строка 59 · function

```
DVPStatus UE::GPUTextureTransfer::Private::FVulkanTextureTransfer::CreateGPUResource_Impl(const FRegisterDMATextureArgs & InArgs,FTextureTransferBase::FTextureInfo * OutTextureInfo) const
```

AST · строки 59–94

```
61 Если (!OutTextureInfo || !VulkanDevice)
63   Возвращает DVP_STATUS_ERROR
66 Объявляет — IVulkanDynamicRHI* VulkanRHI = GetIVulkanDynamicRHI();
67 Объявляет — const FVulkanRHIAllocationInfo TextureAllocationInfo = VulkanRHI->RHIGetAllocationInfo(InArgs.RHITexture);
69 Объявляет — VkMemoryGetWin32HandleInfoKHR MemoryGetHandleInfoKHR = {};
70 Записывает в MemoryGetHandleInfoKHR.sType значение VK_STRUCTURE_TYPE_MEMORY_GET_WIN32_HANDLE_INFO_KHR
71 Записывает в MemoryGetHandleInfoKHR.pNext значение NULL
72 Записывает в MemoryGetHandleInfoKHR.memory значение TextureAllocationInfo.Handle
73 Записывает в MemoryGetHandleInfoKHR.handleType значение VK_EXTERNAL_MEMORY_HANDLE_TYPE_OPAQUE_WIN32_BIT
75 Объявляет — PFN_vkGetMemoryWin32HandleKHR GetMemoryWin32HandleKHR = (PFN_vkGetMemoryWin32HandleKHR)VulkanRHI->RHIGetVkDeviceProcAddr("vkGetMemoryWin32HandleKHR");
76 Если (!GetMemoryWin32HandleKHR)
78   Возвращает DVP_STATUS_ERROR
81 Объявляет — HANDLE Handle;
82 Вызывает VERIFYVULKANRESULT_EXTERNAL(GetMemoryWin32HandleKHR(VulkanDevice, &MemoryGetHandleInfoKHR, &Handle))
84 Объявляет — DVPGpuExternalResourceDesc Desc;
85 Записывает в Desc.width значение InArgs.Width
86 Записывает в Desc.height значение InArgs.Height
87 Записывает в Desc.size значение InArgs.Stride * Desc.height
88 Записывает в Desc.format значение InArgs.PixelFormat == EPixelFormat::PF_8Bit ? DVP_BGRA : DVP_RGBA_INTEGER
89 Записывает в Desc.type значение InArgs.PixelFormat == EPixelFormat::PF_8Bit ? DVP_UNSIGNED_BYTE : DVP_INT
90 Записывает в Desc.handleType значение DVP_OPAQUE_WIN32
91 Записывает в Desc.external.handle значение OutTextureInfo->External.Handle
93 Возвращает dvpCreateGPUExternalResourceVkDevice(VulkanDevice, &Desc, &OutTextureInfo->DVPHandle)
```

<a id="sym-456002"></a>

## UE::GPUTextureTransfer::Private::FVulkanTextureTransfer::UnbindBuffer_Impl

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/VulkanTextureTransfer.cpp, строка 96 · function

```
DVPStatus UE::GPUTextureTransfer::Private::FVulkanTextureTransfer::UnbindBuffer_Impl(DVPBufferHandle InBufferHandle) const
```

AST · строки 96–104

```
98 Если (!VulkanDevice)
100   Возвращает DVP_STATUS_ERROR
103 Возвращает dvpUnbindFromVkDevice(InBufferHandle, VulkanDevice)
```

<a id="sym-456003"></a>

## UE::GPUTextureTransfer::Private::FVulkanTextureTransfer::MapBufferWaitAPI_Impl

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/VulkanTextureTransfer.cpp, строка 106 · function

```
DVPStatus UE::GPUTextureTransfer::Private::FVulkanTextureTransfer::MapBufferWaitAPI_Impl(DVPBufferHandle InHandle) const
```

AST · строки 106–114

```
108 Если (!VulkanQueue)
110   Возвращает DVP_STATUS_ERROR
113 Возвращает (dvpMapBufferWaitVk(InHandle, VulkanQueue))
```

<a id="sym-456004"></a>

## UE::GPUTextureTransfer::Private::FVulkanTextureTransfer::MapBufferEndAPI_Impl

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/VulkanTextureTransfer.cpp, строка 116 · function

```
DVPStatus UE::GPUTextureTransfer::Private::FVulkanTextureTransfer::MapBufferEndAPI_Impl(DVPBufferHandle InHandle) const
```

AST · строки 116–124

```
118 Если (!VulkanQueue)
120   Возвращает DVP_STATUS_ERROR
123 Возвращает (dvpMapBufferEndVk(InHandle, VulkanQueue))
```

<a id="sym-456005"></a>

## UE::GPUTextureTransfer::Private::FVulkanTextureTransfer::Init_Impl

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/VulkanTextureTransfer.h, строка 15 · prototype

```
DVPStatus UE::GPUTextureTransfer::Private::FVulkanTextureTransfer::Init_Impl()
```

[Разбор связанной реализации](symbols-0456.md#sym-455997)

<a id="sym-456006"></a>

## UE::GPUTextureTransfer::Private::FVulkanTextureTransfer::GetConstants_Impl

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/VulkanTextureTransfer.h, строка 16 · prototype

```
DVPStatus UE::GPUTextureTransfer::Private::FVulkanTextureTransfer::GetConstants_Impl(uint32 * OutBufferAddrAlignment,uint32 * OutBufferGPUStrideAlignment,uint32 * OutSemaphoreAddrAlignment,uint32 * OutSemaphoreAllocSize,uint32 * OutSemaphorePayloadOffset,uint32 * OutSemaphorePayloadSize) const
```

[Разбор связанной реализации](symbols-0456.md#sym-455998)

<a id="sym-456007"></a>

## UE::GPUTextureTransfer::Private::FVulkanTextureTransfer::BindBuffer_Impl

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/VulkanTextureTransfer.h, строка 17 · prototype

```
DVPStatus UE::GPUTextureTransfer::Private::FVulkanTextureTransfer::BindBuffer_Impl(DVPBufferHandle InBufferHandle) const
```

[Разбор связанной реализации](symbols-0456.md#sym-456000)

<a id="sym-456008"></a>

## UE::GPUTextureTransfer::Private::FVulkanTextureTransfer::CreateGPUResource_Impl

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/VulkanTextureTransfer.h, строка 18 · prototype

```
DVPStatus UE::GPUTextureTransfer::Private::FVulkanTextureTransfer::CreateGPUResource_Impl(const FRegisterDMATextureArgs & InArgs,FTextureInfo * OutTextureInfo) const
```

Реализация для этой записи пока не установлена.

<a id="sym-456009"></a>

## UE::GPUTextureTransfer::Private::FVulkanTextureTransfer::UnbindBuffer_Impl

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/VulkanTextureTransfer.h, строка 19 · prototype

```
DVPStatus UE::GPUTextureTransfer::Private::FVulkanTextureTransfer::UnbindBuffer_Impl(DVPBufferHandle InBufferHandle) const
```

[Разбор связанной реализации](symbols-0457.md#sym-456002)

<a id="sym-456010"></a>

## UE::GPUTextureTransfer::Private::FVulkanTextureTransfer::CloseDevice_Impl

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/VulkanTextureTransfer.h, строка 20 · prototype

```
DVPStatus UE::GPUTextureTransfer::Private::FVulkanTextureTransfer::CloseDevice_Impl() const
```

[Разбор связанной реализации](symbols-0456.md#sym-455999)

<a id="sym-456011"></a>

## UE::GPUTextureTransfer::Private::FVulkanTextureTransfer::MapBufferWaitAPI_Impl

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/VulkanTextureTransfer.h, строка 21 · prototype

```
DVPStatus UE::GPUTextureTransfer::Private::FVulkanTextureTransfer::MapBufferWaitAPI_Impl(DVPBufferHandle InHandle) const
```

[Разбор связанной реализации](symbols-0457.md#sym-456003)

<a id="sym-456012"></a>

## UE::GPUTextureTransfer::Private::FVulkanTextureTransfer::MapBufferEndAPI_Impl

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/VulkanTextureTransfer.h, строка 22 · prototype

```
DVPStatus UE::GPUTextureTransfer::Private::FVulkanTextureTransfer::MapBufferEndAPI_Impl(DVPBufferHandle InHandle) const
```

[Разбор связанной реализации](symbols-0457.md#sym-456004)

<a id="sym-456013"></a>

## UE::GPUTextureTransfer::ITextureTransfer::~ITextureTransfer

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Public/GPUTextureTransfer.h, строка 59 · prototype

```
UE::GPUTextureTransfer::ITextureTransfer::~ITextureTransfer()
```

Явное объявление · строки 59–59

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-456014"></a>

## UE::GPUTextureTransfer::ITextureTransfer::WaitForGPU

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Public/GPUTextureTransfer.h, строка 62 · prototype

```
void UE::GPUTextureTransfer::ITextureTransfer::WaitForGPU(FRHITexture * InRHITexture)
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-456015"></a>

## UE::GPUTextureTransfer::ITextureTransfer::ThreadPrep

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Public/GPUTextureTransfer.h, строка 64 · prototype

```
void UE::GPUTextureTransfer::ITextureTransfer::ThreadPrep()
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-456016"></a>

## UE::GPUTextureTransfer::ITextureTransfer::ThreadCleanup

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Public/GPUTextureTransfer.h, строка 66 · prototype

```
void UE::GPUTextureTransfer::ITextureTransfer::ThreadCleanup()
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-456017"></a>

## UE::GPUTextureTransfer::ITextureTransfer::RegisterBuffer

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Public/GPUTextureTransfer.h, строка 68 · prototype

```
void UE::GPUTextureTransfer::ITextureTransfer::RegisterBuffer(const FRegisterDMABufferArgs & Args)
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-456018"></a>

## UE::GPUTextureTransfer::ITextureTransfer::UnregisterBuffer

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Public/GPUTextureTransfer.h, строка 69 · prototype

```
void UE::GPUTextureTransfer::ITextureTransfer::UnregisterBuffer(void * InBuffer)
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-456019"></a>

## UE::GPUTextureTransfer::ITextureTransfer::RegisterTexture

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Public/GPUTextureTransfer.h, строка 71 · prototype

```
void UE::GPUTextureTransfer::ITextureTransfer::RegisterTexture(const FRegisterDMATextureArgs & Args)
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-456020"></a>

## UE::GPUTextureTransfer::ITextureTransfer::UnregisterTexture

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Public/GPUTextureTransfer.h, строка 72 · prototype

```
void UE::GPUTextureTransfer::ITextureTransfer::UnregisterTexture(FRHITexture * RHITexture)
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-456021"></a>

## UE::GPUTextureTransfer::ITextureTransfer::LockTexture

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Public/GPUTextureTransfer.h, строка 77 · prototype

```
void UE::GPUTextureTransfer::ITextureTransfer::LockTexture(FRHITexture * RHITexture)
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-456022"></a>

## UE::GPUTextureTransfer::ITextureTransfer::UnlockTexture

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Public/GPUTextureTransfer.h, строка 82 · prototype

```
void UE::GPUTextureTransfer::ITextureTransfer::UnlockTexture(FRHITexture * RHITexture)
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-456023"></a>

## UE::GPUTextureTransfer::ITextureTransfer::BeginSync

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Public/GPUTextureTransfer.h, строка 84 · prototype

```
bool UE::GPUTextureTransfer::ITextureTransfer::BeginSync(void * InBuffer,ETransferDirection TransferDirection)
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-456024"></a>

## UE::GPUTextureTransfer::ITextureTransfer::EndSync

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Public/GPUTextureTransfer.h, строка 85 · prototype

```
void UE::GPUTextureTransfer::ITextureTransfer::EndSync(void * InBuffer)
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-456025"></a>

## UE::GPUTextureTransfer::ITextureTransfer::TransferTexture

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Public/GPUTextureTransfer.h, строка 98 · prototype

```
bool UE::GPUTextureTransfer::ITextureTransfer::TransferTexture(void * InBuffer,FRHITexture * RHITexture,ETransferDirection TransferDirection)
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-456026"></a>

## UE::GPUTextureTransfer::ITextureTransfer::GetBufferAlignment

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Public/GPUTextureTransfer.h, строка 103 · prototype

```
uint32 UE::GPUTextureTransfer::ITextureTransfer::GetBufferAlignment() const
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-456027"></a>

## UE::GPUTextureTransfer::ITextureTransfer::GetTextureStride

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Public/GPUTextureTransfer.h, строка 108 · prototype

```
uint32 UE::GPUTextureTransfer::ITextureTransfer::GetTextureStride() const
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-456028"></a>

## UE::GPUTextureTransfer::ITextureTransfer::Initialize

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Public/GPUTextureTransfer.h, строка 110 · prototype

```
bool UE::GPUTextureTransfer::ITextureTransfer::Initialize()
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-456029"></a>

## UE::GPUTextureTransfer::ITextureTransfer::Uninitialize

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Public/GPUTextureTransfer.h, строка 111 · prototype

```
bool UE::GPUTextureTransfer::ITextureTransfer::Uninitialize()
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-456030"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Public/GPUTextureTransferModule.h, строка 15 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogGPUTextureTransfer,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-456031"></a>

## FGPUTextureTransferModule::Get

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Public/GPUTextureTransferModule.h, строка 25 · prototype

```
UE_API FGPUTextureTransferModule & FGPUTextureTransferModule::Get()
```

[Разбор связанной реализации](symbols-0456.md#sym-455935)

<a id="sym-456032"></a>

## FGPUTextureTransferModule::IsAvailable

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Public/GPUTextureTransferModule.h, строка 28 · prototype

```
UE_API bool FGPUTextureTransferModule::IsAvailable()
```

[Разбор связанной реализации](symbols-0456.md#sym-455927)

<a id="sym-456033"></a>

## FGPUTextureTransferModule::StartupModule

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Public/GPUTextureTransferModule.h, строка 31 · prototype

```
UE_API void FGPUTextureTransferModule::StartupModule()
```

[Разбор связанной реализации](symbols-0456.md#sym-455928)

Комментарий исходника

```
~ Begin IModuleInterface
```

<a id="sym-456034"></a>

## FGPUTextureTransferModule::ShutdownModule

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Public/GPUTextureTransferModule.h, строка 32 · prototype

```
UE_API void FGPUTextureTransferModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0456.md#sym-455930)

<a id="sym-456035"></a>

## FGPUTextureTransferModule::Initialize

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Public/GPUTextureTransferModule.h, строка 36 · prototype

```
UE_API void FGPUTextureTransferModule::Initialize()
```

[Разбор связанной реализации](symbols-0456.md#sym-455931)

Комментарий исходника

```
Load the DVP DLL and intialize the API.Note: This is a blocking call and could take upwards of 2s.
```

<a id="sym-456036"></a>

## FGPUTextureTransferModule::GetTextureTransfer

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Public/GPUTextureTransferModule.h, строка 39 · prototype

```
UE_API UE::GPUTextureTransfer::TextureTransferPtr FGPUTextureTransferModule::GetTextureTransfer()
```

[Разбор связанной реализации](symbols-0456.md#sym-455932)

Комментарий исходника

```
Get a texture transfer object that acts as a layer above the DVP library.
```

<a id="sym-456037"></a>

## FGPUTextureTransferModule::IsInitialized

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Public/GPUTextureTransferModule.h, строка 42 · prototype

```
UE_API bool FGPUTextureTransferModule::IsInitialized() const
```

[Разбор связанной реализации](symbols-0456.md#sym-455933)

Комментарий исходника

```
Returns whether the DVP library was loaded and initialized. If this returns false, GetTextureTransfer will trigger the library to initialize.
```

<a id="sym-456038"></a>

## FGPUTextureTransferModule::IsEnabled

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Public/GPUTextureTransferModule.h, строка 45 · prototype

```
UE_API bool FGPUTextureTransferModule::IsEnabled() const
```

[Разбор связанной реализации](symbols-0456.md#sym-455934)

Комментарий исходника

```
Returns whether GPUDirect is enabled. This reflects the value of MediaIO.EnableGPUDirect. You should check IsAvailable to know if the library is initialized.
```

<a id="sym-456039"></a>

## FGPUTextureTransferModule::LoadGPUDirectBinary

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Public/GPUTextureTransferModule.h, строка 49 · prototype

```
UE_API bool FGPUTextureTransferModule::LoadGPUDirectBinary()
```

[Разбор связанной реализации](symbols-0456.md#sym-455936)

Комментарий исходника

```
Load the DVP dll.
```

<a id="sym-456040"></a>

## FGPUTextureTransferModule::InitializeTextureTransfer

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Public/GPUTextureTransferModule.h, строка 52 · prototype

```
UE_API void FGPUTextureTransferModule::InitializeTextureTransfer()
```

[Разбор связанной реализации](symbols-0456.md#sym-455937)

Комментарий исходника

```
Initialize the DVP library and creates the ITextureTransfer objects.
```

<a id="sym-456041"></a>

## FGPUTextureTransferModule::UninitializeTextureTransfer

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Public/GPUTextureTransferModule.h, строка 55 · prototype

```
UE_API void FGPUTextureTransferModule::UninitializeTextureTransfer()
```

[Разбор связанной реализации](symbols-0456.md#sym-455939)

Комментарий исходника

```
Clean up and uninitializes the DVP library.
```

<a id="sym-456042"></a>

## FGPUTextureTransferModule::OnEnableGPUDirectCVarChange

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Public/GPUTextureTransferModule.h, строка 58 · prototype

```
UE_API void FGPUTextureTransferModule::OnEnableGPUDirectCVarChange(class IConsoleVariable * ConsoleVariable)
```

[Разбор связанной реализации](symbols-0456.md#sym-455940)

Комментарий исходника

```
Initializes the DVP library when MediaIO.EnableGPUDirect is set to 1.
```

<a id="sym-456043"></a>

## UE::MediaIOCore::InterlaceFieldSync::IsEnabled

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Internal/MediaIOCoreDisplayedFieldRegistry.h, строка 43 · prototype

```
UE_API bool UE::MediaIOCore::InterlaceFieldSync::IsEnabled()
```

[Разбор связанной реализации](symbols-0457.md#sym-456412)

Комментарий исходника

```
Top-level runtime gate (MediaIO.InterlaceFieldSync.Enabled). When false the whole feature is inert and
adds no per-sample overhead.
```

<a id="sym-456044"></a>

## UE::MediaIOCore::InterlaceFieldSync::GetSyncName

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Internal/MediaIOCoreDisplayedFieldRegistry.h, строка 49 · prototype

```
UE_API FName UE::MediaIOCore::InterlaceFieldSync::GetSyncName()
```

[Разбор связанной реализации](symbols-0457.md#sym-456413)

Комментарий исходника

```
The sync name an interlaced output should follow, or NAME_None when disabled. This is a fixed internal
join key, not user-configurable; the hotfix supports the common one-input-to-one-output case.
```

<a id="sym-456045"></a>

## UE::MediaIOCore::InterlaceFieldSync::GetInputSyncName

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Internal/MediaIOCoreDisplayedFieldRegistry.h, строка 56 · prototype

```
UE_API FName UE::MediaIOCore::InterlaceFieldSync::GetInputSyncName(const FString & InSourceUrl)
```

[Разбор связанной реализации](symbols-0457.md#sym-456414)

Комментарий исходника

```
Sync name an interlaced input should tag its samples with: GetSyncName() when InSourceUrl matches the
configured input URL filter (or the filter is empty, matching any input), otherwise NAME_None (the
input is left untagged).
```

<a id="sym-456046"></a>

## UE::MediaIOCore::FDisplayedFieldRegistry::Get

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Internal/MediaIOCoreDisplayedFieldRegistry.h, строка 70 · prototype

```
UE_API FDisplayedFieldRegistry & UE::MediaIOCore::FDisplayedFieldRegistry::Get()
```

[Разбор связанной реализации](symbols-0457.md#sym-456415)

Комментарий исходника

```
Returns the process-wide singleton.
```

<a id="sym-456047"></a>

## UE::MediaIOCore::FDisplayedFieldRegistry::Initialize

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Internal/MediaIOCoreDisplayedFieldRegistry.h, строка 73 · prototype

```
UE_API void UE::MediaIOCore::FDisplayedFieldRegistry::Initialize()
```

[Разбор связанной реализации](symbols-0457.md#sym-456416)

Комментарий исходника

```
Subscribes the render-thread recorder to the media-sample-rendered delegate. Called once at module startup.
```

<a id="sym-456048"></a>

## UE::MediaIOCore::FDisplayedFieldRegistry::Shutdown

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Internal/MediaIOCoreDisplayedFieldRegistry.h, строка 76 · prototype

```
UE_API void UE::MediaIOCore::FDisplayedFieldRegistry::Shutdown()
```

[Разбор связанной реализации](symbols-0457.md#sym-456417)

Комментарий исходника

```
Unsubscribes the recorder and drops all state. Called once at module shutdown.
```

<a id="sym-456049"></a>

## UE::MediaIOCore::FDisplayedFieldRegistry::TagSample

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Internal/MediaIOCoreDisplayedFieldRegistry.h, строка 82 · prototype

```
UE_API void UE::MediaIOCore::FDisplayedFieldRegistry::TagSample(const FMediaIOCoreTextureSampleBase * InSample,FName InSyncTag,EDisplayedFieldIdentity InField)
```

[Разбор связанной реализации](symbols-0457.md#sym-456418)

Комментарий исходника

```
Associates a not-yet-rendered MediaIO sample with the input it came from and the field it represents.
No-op when InSyncTag is NAME_None. Safe to call from any thread.
```

<a id="sym-456050"></a>

## UE::MediaIOCore::FDisplayedFieldRegistry::PropagateTag

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Internal/MediaIOCoreDisplayedFieldRegistry.h, строка 89 · prototype

```
UE_API void UE::MediaIOCore::FDisplayedFieldRegistry::PropagateTag(const FMediaIOCoreTextureSampleBase * InSource,const FMediaIOCoreTextureSampleBase * InProxy)
```

[Разбор связанной реализации](symbols-0457.md#sym-456419)

Комментарий исходника

```
Carries a pending tag from a source sample to the just-in-time render proxy that is actually rendered.
Must be called wherever a proxy copies configuration from a source sample, or the displayed-field
record is lost for JIT-rendered inputs. No-op if InSource was never tagged.
```

<a id="sym-456051"></a>

## UE::MediaIOCore::FDisplayedFieldRegistry::Lookup

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Internal/MediaIOCoreDisplayedFieldRegistry.h, строка 95 · prototype

```
UE_API bool UE::MediaIOCore::FDisplayedFieldRegistry::Lookup(FName InSyncTag,uint64 InRenderFrame,EDisplayedFieldIdentity & OutField) const
```

[Разбор связанной реализации](symbols-0457.md#sym-456420)

Комментарий исходника

```
Looks up the field displayed for the named input at the given render-thread frame.
@return true if a matching record was found.
```

<a id="sym-456052"></a>

## UE::MediaIOCore::FDisplayedFieldRegistry::OnSampleRendered_RenderThread

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Internal/MediaIOCoreDisplayedFieldRegistry.h, строка 116 · prototype

```
void UE::MediaIOCore::FDisplayedFieldRegistry::OnSampleRendered_RenderThread(const FTextureResource * InTextureResource,TSharedPtr<IMediaTextureSample,ESPMode::ThreadSafe> InSample)
```

[Разбор связанной реализации](symbols-0457.md#sym-456422)

Комментарий исходника

```
Render-thread handler broadcast by FMediaDelegates::OnSampleRendered_RenderThread.
```

<a id="sym-456053"></a>

## UE::MediaIOCore::FDisplayedFieldRegistry::Record

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Internal/MediaIOCoreDisplayedFieldRegistry.h, строка 119 · prototype

```
void UE::MediaIOCore::FDisplayedFieldRegistry::Record(FName InSyncTag,uint64 InRenderFrame,EDisplayedFieldIdentity InField)
```

[Разбор связанной реализации](symbols-0457.md#sym-456421)

Комментарий исходника

```
Records that the named input displayed the given field at the given render frame.
```

<a id="sym-456054"></a>

## UCaptureCardMediaSource::UCaptureCardMediaSource

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/CaptureCardMediaSource.cpp, строка 10 · function

```
UCaptureCardMediaSource::UCaptureCardMediaSource()
```

AST · строки 10–14

```
11 Инициализирует — : NativeSourceColorSettings(MakeShared<FNativeMediaSourceColorSettings, ESPMode::ThreadSafe>())
13 Записывает в Deinterlacer значение CreateDefaultSubobject<UBobDeinterlacer>("Deinterlacer")
```

<a id="sym-456055"></a>

## UCaptureCardMediaSource::GetMediaOption

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/CaptureCardMediaSource.cpp, строка 16 · function

```
int64 UCaptureCardMediaSource::GetMediaOption(const FName & Key,int64 DefaultValue) const
```

AST · строки 16–29

```
18 Если (Key == UE::CaptureCardMediaSource::InterlaceFieldOrder)
20   Возвращает static_cast<int64>(InterlaceFieldOrder)
23 Если (Key == UE::CaptureCardMediaSource::EvaluationType)
25   Возвращает (int64) EvaluationType
28 Возвращает UTimeSynchronizableMediaSource::GetMediaOption(Key, DefaultValue)
```

<a id="sym-456056"></a>

## UCaptureCardMediaSource::GetMediaOption

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/CaptureCardMediaSource.cpp, строка 31 · function

```
TSharedPtr<IMediaOptions::FDataContainer,ESPMode::ThreadSafe> UCaptureCardMediaSource::GetMediaOption(const FName & Key,const TSharedPtr<FDataContainer,ESPMode::ThreadSafe> & DefaultValue) const
```

AST · строки 31–47

```
33 Если (Key == UE::CaptureCardMediaSource::OpenColorIOSettings)
35   Объявляет — FOpenColorIODataContainer Container;
36   Записывает в Container.ColorConversionSettings значение ColorConversionSettings
37   Возвращает MakeShared<FOpenColorIODataContainer>(MoveTemp(Container))
40 Если (Key == UE::CaptureCardMediaSource::SourceColorSettingsOption)
42   Вызывает NativeSourceColorSettings->Update(SourceColorSettings)
43   Возвращает NativeSourceColorSettings
46 Возвращает Super::GetMediaOption(Key, DefaultValue)
```

<a id="sym-456057"></a>

## UCaptureCardMediaSource::GetMediaOption

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/CaptureCardMediaSource.cpp, строка 49 · function

```
FString UCaptureCardMediaSource::GetMediaOption(const FName & Key,const FString & DefaultValue) const
```

AST · строки 49–60

```
51 Если (Key == UE::CaptureCardMediaSource::Deinterlacer)
53   Если (Deinterlacer)
55     Возвращает Deinterlacer->GetPathName()
59 Возвращает UTimeSynchronizableMediaSource::GetMediaOption(Key, DefaultValue)
```

<a id="sym-456058"></a>

## UCaptureCardMediaSource::GetMediaOption

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/CaptureCardMediaSource.cpp, строка 62 · function

```
bool UCaptureCardMediaSource::GetMediaOption(const FName & Key,bool bDefaultValue) const
```

AST · строки 62–75

```
64 Если (Key == UE::CaptureCardMediaSource::RenderJIT)
66   Возвращает bRenderJIT
69 Если (Key == UE::CaptureCardMediaSource::Framelock)
71   Возвращает bFramelock
74 Возвращает UTimeSynchronizableMediaSource::GetMediaOption(Key, bDefaultValue)
```

<a id="sym-456059"></a>

## UCaptureCardMediaSource::HasMediaOption

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/CaptureCardMediaSource.cpp, строка 77 · function

```
bool UCaptureCardMediaSource::HasMediaOption(const FName & Key) const
```

AST · строки 77–91

```
79 Если (Key == UE::CaptureCardMediaSource::Deinterlacer || Key == UE::CaptureCardMediaSource::InterlaceFieldOrder || Key == UE::CaptureCardMediaSource::SourceColorSettingsOption || Key == UE::CaptureCardMediaSource::RenderJIT || Key == UE::CaptureCardMediaSource::Framelock || Key == UE::CaptureCardMediaSource::EvaluationType || Key == UE::CaptureCardMediaSource::OpenColorIOSettings)
87   Возвращает true
90 Возвращает UTimeSynchronizableMediaSource::HasMediaOption(Key)
```

<a id="sym-456060"></a>

## UCaptureCardMediaSource::Serialize

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/CaptureCardMediaSource.cpp, строка 93 · function

```
void UCaptureCardMediaSource::Serialize(FArchive & Ar)
```

AST · строки 93–98

```
95 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
97 Вызывает Super::Serialize(Ar)
```

<a id="sym-456061"></a>

## UCaptureCardMediaSource::PostLoad

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/CaptureCardMediaSource.cpp, строка 100 · function

```
void UCaptureCardMediaSource::PostLoad()
```

AST с фрагментами · строки 100–122

```
102 Вызывает Super::PostLoad()
104 Ветка препроцессора — #if WITH_EDITORONLY_DATA
105   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (GetLinkerCustomVersion(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::MediaColorSettingsUnification)
108   Если (bOverrideSourceEncoding_DEPRECATED)
110     Записывает в SourceColorSettings.EncodingOverride значение static_cast<EMediaSourceEncoding>(OverrideSourceEncoding_DEPRECATED)
111     Записывает в bOverrideSourceEncoding_DEPRECATED значение false
114   Если (bOverrideSourceColorSpace_DEPRECATED)
116     Записывает в SourceColorSettings.ColorSpaceOverride значение OverrideSourceColorSpace_DEPRECATED
117     Записывает в bOverrideSourceColorSpace_DEPRECATED значение false
120   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-456062"></a>

## UCaptureCardMediaSource::CanEditChange

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/CaptureCardMediaSource.cpp, строка 125 · function

```
bool UCaptureCardMediaSource::CanEditChange(const FProperty * InProperty) const
```

AST · строки 125–144

```
127 Если (!Super::CanEditChange(InProperty))
129   Возвращает false
132 Если (InProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UCaptureCardMediaSource, bFramelock))
134   Возвращает bRenderJIT && EvaluationType == EMediaIOSampleEvaluationType::Timecode && bUseTimeSynchronization
137 Если (InProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UCaptureCardMediaSource, SourceColorSettings))
140   Возвращает !ColorConversionSettings.IsValid()
143 Возвращает true
```

<a id="sym-456063"></a>

## UCaptureCardMediaSource::PostEditChangeChainProperty

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/CaptureCardMediaSource.cpp, строка 146 · function

```
void UCaptureCardMediaSource::PostEditChangeChainProperty(struct FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 146–186

```
148 Вызывает Super::PostEditChangeChainProperty(PropertyChangedEvent)
150 Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UCaptureCardMediaSource, bUseTimeSynchronization))
152   Если (!bUseTimeSynchronization)
154     Записывает в bFramelock значение false
155     Записывает в EvaluationType значение EMediaIOSampleEvaluationType::PlatformTime
159 Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UCaptureCardMediaSource, bRenderJIT))
161   Если (!bRenderJIT)
163     Записывает в bFramelock значение false
164     Записывает в EvaluationType значение (EvaluationType == EMediaIOSampleEvaluationType::Latest ? EMediaIOSampleEvaluationType::PlatformTime : EvaluationType)
168 Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UCaptureCardMediaSource, EvaluationType))
170   Если (EvaluationType != EMediaIOSampleEvaluationType::Timecode)
172     Записывает в bFramelock значение false
176 Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(FMediaSourceColorSettings, ColorSpaceOverride))
178   Вызывает SourceColorSettings.UpdateColorSpaceChromaticities()
181 Объявляет — const FName StructName = PropertyChangedEvent.PropertyChain.GetActiveMemberNode()->GetValue()->GetFName();
182 Если (StructName == GET_MEMBER_NAME_CHECKED(ThisClass, SourceColorSettings))
184   Вызывает NativeSourceColorSettings->Update(SourceColorSettings)
```

<a id="sym-456064"></a>

## UCaptureCardMediaSource::SetLastDetectedConfiguration

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/CaptureCardMediaSource.cpp, строка 188 · function

```
void UCaptureCardMediaSource::SetLastDetectedConfiguration(const FMediaIOConfiguration & InConfiguration)
```

AST · строки 188–194

```
190 Вызывает check(IsInGameThread())
191 Записывает в LastDetectedConfiguration значение InConfiguration
192 Записывает в bHasLastDetectedConfiguration значение true
193 Вызывает LastDetectedConfigurationChanged.Broadcast()
```

<a id="sym-456065"></a>

## UCaptureCardMediaSource::ClearLastDetectedConfiguration

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/CaptureCardMediaSource.cpp, строка 196 · function

```
void UCaptureCardMediaSource::ClearLastDetectedConfiguration()
```

AST · строки 196–206

```
198 Вызывает check(IsInGameThread())
199 Если (!bHasLastDetectedConfiguration)
201   Завершает вызов без значения
203 Записывает в bHasLastDetectedConfiguration значение false
204 Записывает в LastDetectedConfiguration значение FMediaIOConfiguration()
205 Вызывает LastDetectedConfigurationChanged.Broadcast()
```

<a id="sym-456066"></a>

## FileMediaCaptureAnalytics::SendCaptureEvent

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/FileMediaCapture.cpp, строка 29 · function

```
void FileMediaCaptureAnalytics::SendCaptureEvent(const EImageFormat ImageFormat,int32 CompressionQuality,const FString & CaptureType)
```

AST · строки 29–68

```
31 Если (FEngineAnalytics::IsAvailable())
33   Объявляет — FString ImageFormatString;
34   Выбор ветви — switch (ImageFormat)
36     Ветка EImageFormat::PNG
37       Записывает в ImageFormatString значение TEXT("PNG")
38       Выходит из ближайшего цикла или switch — break;
39     Ветка EImageFormat::JPEG
40       Записывает в ImageFormatString значение TEXT("JPEG")
41       Выходит из ближайшего цикла или switch — break;
42     Ветка EImageFormat::GrayscaleJPEG
43       Записывает в ImageFormatString значение TEXT("GrayscaleJPEG")
44       Выходит из ближайшего цикла или switch — break;
45     Ветка EImageFormat::BMP
46       Записывает в ImageFormatString значение TEXT("BMP")
47       Выходит из ближайшего цикла или switch — break;
48     Ветка EImageFormat::ICO
49       Записывает в ImageFormatString значение TEXT("ICO")
50       Выходит из ближайшего цикла или switch — break;
51     Ветка EImageFormat::EXR
52       Записывает в ImageFormatString значение TEXT("EXR")
53       Выходит из ближайшего цикла или switch — break;
54     Ветка EImageFormat::ICNS
55       Записывает в ImageFormatString значение TEXT("ICNS")
56       Выходит из ближайшего цикла или switch — break;
57     Ветка default
58       Записывает в ImageFormatString значение TEXT("Unknown")
59       Выходит из ближайшего цикла или switch — break;
62   Объявляет — TArray<FAnalyticsEventAttribute> EventAttributes;
63   Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("CaptureType"), CaptureType))
64   Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("ImageFormat"), MoveTemp(ImageFormatString)))
65   Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("CompresionQuality"), FString::Printf(TEXT("%d"), CompressionQuality)))
66   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("MediaFramework.FileMediaCaptureStarted"), EventAttributes)
```

<a id="sym-456067"></a>

## UFileMediaCapture::OnFrameCaptured_RenderingThread

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/FileMediaCapture.cpp, строка 72 · function

```
void UFileMediaCapture::OnFrameCaptured_RenderingThread(const FCaptureBaseData & InBaseData,TSharedPtr<FMediaCaptureUserData,ESPMode::ThreadSafe> InUserData,void * InBuffer,int32 Width,int32 Height,int32 BytesPerRow)
```

AST · строки 72–139

```
74 Объявляет — IImageWriteQueueModule* ImageWriteQueueModule = FModuleManager::Get().GetModulePtr<IImageWriteQueueModule>("ImageWriteQueue");
75 Если (ImageWriteQueueModule == nullptr)
77   Вызывает SetState(EMediaCaptureState::Error)
78   Завершает вызов без значения
81 Объявляет — IImageWrapperModule* ImageModulePtr = FModuleManager::Get().GetModulePtr<IImageWrapperModule>("ImageWrapper");
82 Если (ImageModulePtr == nullptr)
84   Вызывает SetState(EMediaCaptureState::Error)
85   Завершает вызов без значения
88 Объявляет — TUniquePtr<FImageWriteTask> ImageTask = MakeUnique<FImageWriteTask>();
89 Записывает в ImageTask->Format значение ImageFormat
90 Записывает в ImageTask->Filename значение FString::Printf(TEXT("%s%05lld.%s"), *BaseFilePathName, InBaseData.SourceFrameNumber, ImageModulePtr->GetExtension(ImageFormat))
91 Записывает в ImageTask->bOverwriteFile значение bOverwriteFile
92 Записывает в ImageTask->CompressionQuality значение CompressionQuality
93 Записывает в ImageTask->OnCompleted значение OnCompleteWrapper
95 Объявляет — EPixelFormat PixelFormat = GetDesiredPixelFormat();
96 Если (PixelFormat == PF_B8G8R8A8)
99   Если ((BytesPerRow != 0) && (BytesPerRow != (Width * 4)))
101     Вызывает UE_LOGF(LogMediaIOCore, Error, "File media capture only supports tightly packed rows. Expected stride: %d. Received stride: %d. It might also mean that output resolution is too small.", Width * 4, BytesPerRow)
102     Вызывает SetState(EMediaCaptureState::Error)
103     Завершает вызов без значения
106   Объявляет — TUniquePtr<TImagePixelData<FColor>> PixelData = MakeUnique<TImagePixelData<FColor>>(FIntPoint(Width, Height), TArray<FColor, FDefaultAllocator64>(reinterpret_cast<FColor*>(InBuffer), Width * Height));
108   Записывает в ImageTask->PixelData значение MoveTemp(PixelData)
110 Иначе
110   Если (PixelFormat == PF_FloatRGBA)
113     Если ((BytesPerRow != 0) && (BytesPerRow != (Width * 8)))
115       Вызывает UE_LOGF(LogMediaIOCore, Error, "File media capture only supports tightly packed rows. Expected stride: %d. Received stride: %d. It might also mean that output resolution is too small.", Width * 8, BytesPerRow)
116       Вызывает SetState(EMediaCaptureState::Error)
117       Завершает вызов без значения
120     Объявляет — TUniquePtr<TImagePixelData<FFloat16Color>> PixelData = MakeUnique<TImagePixelData<FFloat16Color>>(FIntPoint(Width, Height), TArray<FFloat16Color, FDefaultAllocator64>(reinterpret_cast<FFloat16Color*>(InBuffer), Width * Height));
122     Записывает в ImageTask->PixelData значение MoveTemp(PixelData)
124   Иначе
126     Вызывает check(false)
129 Объявляет — TFuture<bool> DispatchedTask = ImageWriteQueueModule->GetWriteQueue().Enqueue(MoveTemp(ImageTask));
131 Если (!bAsync)
134   Если (DispatchedTask.IsValid())
136     Вызывает DispatchedTask.Wait()
```

<a id="sym-456068"></a>

## UFileMediaCapture::InitializeCapture

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/FileMediaCapture.cpp, строка 141 · function

```
bool UFileMediaCapture::InitializeCapture()
```

AST · строки 141–153

```
143 Вызывает FModuleManager::Get().LoadModuleChecked<IImageWriteQueueModule>("ImageWriteQueue")
144 Вызывает CacheMediaOutputValues()
146 Вызывает SetState(EMediaCaptureState::Capturing)
148 Ветка препроцессора — #if WITH_EDITOR
149   Вызывает FileMediaCaptureAnalytics::SendCaptureEvent(ImageFormat, CompressionQuality, GetCaptureSourceType())
152 Возвращает true
```

<a id="sym-456069"></a>

## UFileMediaCapture::CacheMediaOutputValues

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/FileMediaCapture.cpp, строка 155 · function

```
void UFileMediaCapture::CacheMediaOutputValues()
```

AST · строки 155–172

```
157 Объявляет — UFileMediaOutput* FileMediaOutput = CastChecked<UFileMediaOutput>(MediaOutput);
158 Записывает в BaseFilePathName значение FPaths::Combine(FileMediaOutput->FilePath.Path, FileMediaOutput->BaseFileName)
159 Записывает в ImageFormat значение ImageFormatFromDesired(FileMediaOutput->WriteOptions.Format)
160 Записывает в CompressionQuality значение FileMediaOutput->WriteOptions.CompressionQuality
161 Записывает в bOverwriteFile значение FileMediaOutput->WriteOptions.bOverwriteFile
162 Записывает в bAsync значение FileMediaOutput->WriteOptions.bAsync
164 Записывает в OnCompleteWrapper значение [NativeCB = FileMediaOutput->WriteOptions.NativeOnComplete, DynamicCB = FileMediaOutput->WriteOptions.OnComplete](bool bSuccess) { if (NativeCB) { NativeCB(bSuccess); } DynamicCB.ExecuteIfBound(bSuccess); }
```

<a id="sym-456070"></a>

## UFileMediaCapture::CacheMediaOutputValues::__anon08af39f90102

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/FileMediaCapture.cpp, строка 165 · function

```
UFileMediaCapture::CacheMediaOutputValues::__anon08af39f90102(bool bSuccess)
```

Лямбда AST · строки 165–171

```
164 Захват лямбды — [NativeCB = FileMediaOutput->WriteOptions.NativeOnComplete, DynamicCB = FileMediaOutput->WriteOptions.OnComplete]
166 Если (NativeCB)
168   Вызывает NativeCB(bSuccess)
170 Вызывает DynamicCB.ExecuteIfBound(bSuccess)
```

<a id="sym-456071"></a>

## UFileMediaOutput::UFileMediaOutput

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/FileMediaOutput.cpp, строка 13 · function

```
UFileMediaOutput::UFileMediaOutput()
```

AST · строки 13–18

```
14 Инициализирует — : Super() , bInvertAlpha(true)
17 Записывает в FilePath.Path значение FPaths::Combine(*FPaths::ProjectSavedDir(), *FString("MediaOutput"))
```

<a id="sym-456072"></a>

## UFileMediaOutput::Validate

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/FileMediaOutput.cpp, строка 21 · function

```
bool UFileMediaOutput::Validate(FString & OutFailureReason) const
```

AST · строки 21–47

```
23 Если (!Super::Validate(OutFailureReason))
25   Возвращает false
28 Если (FilePath.Path.IsEmpty())
30   Записывает в OutFailureReason значение FString::Printf(TEXT("Can't validate MediaOutput '%s'. The file path is null."), *GetName())
31   Возвращает false
34 Если (GetRequestedPixelFormat() == PF_A2B10G10R10)
36   Записывает в OutFailureReason значение FString::Printf(TEXT("Can't validate MediaOutput '%s'. File media output doesn't support 10bits format."), *GetName())
37   Возвращает false
40 Если (GetRequestedPixelFormat() != PF_B8G8R8A8 && WriteOptions.Format != EDesiredImageFormat::EXR)
42   Записывает в OutFailureReason значение FString::Printf(TEXT("Can't validate MediaOutput '%s'. Only EXR export is currently supported for PF_FloatRGBA and PF_A32B32G32R32F formats."), *GetName())
43   Возвращает false
46 Возвращает true
```

<a id="sym-456073"></a>

## UFileMediaOutput::GetRequestedSize

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/FileMediaOutput.cpp, строка 50 · function

```
FIntPoint UFileMediaOutput::GetRequestedSize() const
```

AST · строки 50–58

```
52 Если (bOverrideDesiredSize)
54   Возвращает DesiredSize
57 Возвращает UMediaOutput::RequestCaptureSourceSize
```

<a id="sym-456074"></a>

## UFileMediaOutput::GetRequestedPixelFormat

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/FileMediaOutput.cpp, строка 61 · function

```
EPixelFormat UFileMediaOutput::GetRequestedPixelFormat() const
```

AST · строки 61–79

```
63 Если (bOverridePixelFormat)
65   Возвращает DesiredPixelFormat == EFileMediaOutputPixelFormat::FloatRGBA ? PF_FloatRGBA : PF_B8G8R8A8
68 Объявляет — static const auto CVarDefaultBackBufferPixelFormat = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.DefaultBackBufferPixelFormat"));
69 Объявляет — EPixelFormat SceneTargetFormat = EDefaultBackBufferPixelFormat::Convert2PixelFormat(EDefaultBackBufferPixelFormat::FromInt(CVarDefaultBackBufferPixelFormat->GetValueOnAnyThread()));
71 Если (WriteOptions.Format == EDesiredImageFormat::EXR)
73   Возвращает SceneTargetFormat == EPixelFormat::PF_A2B10G10R10 ? PF_B8G8R8A8 : SceneTargetFormat
75 Иначе
77   Возвращает PF_B8G8R8A8
```

<a id="sym-456075"></a>

## UFileMediaOutput::GetConversionOperation

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/FileMediaOutput.cpp, строка 82 · function

```
EMediaCaptureConversionOperation UFileMediaOutput::GetConversionOperation(EMediaCaptureSourceType InSourceType) const
```

AST · строки 82–104

```
85 Если (WriteOptions.Format == EDesiredImageFormat::EXR || WriteOptions.Format == EDesiredImageFormat::PNG)
88   Объявляет — static const auto CVarPropagateAlpha = IConsoleManager::Get().FindConsoleVariable(TEXT("r.PostProcessing.PropagateAlpha"));
89   Объявляет — const bool bPropagateAlpha = CVarPropagateAlpha->GetBool();
90   Если (bPropagateAlpha || (InSourceType == EMediaCaptureSourceType::RENDER_TARGET))
92     Возвращает bInvertAlpha ? EMediaCaptureConversionOperation::INVERT_ALPHA : EMediaCaptureConversionOperation::NONE
95   Иначе
97     Возвращает EMediaCaptureConversionOperation::SET_ALPHA_ONE
100 Иначе
102   Возвращает EMediaCaptureConversionOperation::NONE
```

<a id="sym-456076"></a>

## UFileMediaOutput::GetDescriptionString

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/FileMediaOutput.cpp, строка 107 · function

```
FString UFileMediaOutput::GetDescriptionString() const
```

AST · строки 107–110

```
109 Возвращает FilePath.Path
```

<a id="sym-456077"></a>

## UFileMediaOutput::GetDetailsPanelInfoElements

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/FileMediaOutput.cpp, строка 112 · function

```
void UFileMediaOutput::GetDetailsPanelInfoElements(TArray<FInfoElement> & OutInfoElements) const
```

AST · строки 112–118

```
114 Вызывает OutInfoElements.Add(FInfoElement( NSLOCTEXT("FileMediaOutput", "MediaConfigurationHeader", "Media Configuration"), NSLOCTEXT("FileMediaOutput", "FilePathLabel", "File Path"), FText::FromString(FilePath.Path)))
```

<a id="sym-456078"></a>

## UFileMediaOutput::CreateMediaCaptureImpl

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/FileMediaOutput.cpp, строка 121 · function

```
UMediaCapture * UFileMediaOutput::CreateMediaCaptureImpl()
```

AST · строки 121–129

```
123 Объявляет — UMediaCapture* Result = NewObject<UFileMediaCapture>();
124 Если (Result)
126   Вызывает Result->SetMediaOutput(this)
128 Возвращает Result
```

<a id="sym-456079"></a>

## __anonfadb30790102

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCapture.cpp, строка 76 · function

```
__anonfadb30790102()
```

Лямбда AST · строки 76–78

```
75 Захват лямбды — []
77 Записывает в bSimulateError значение true
```

<a id="sym-456080"></a>

## DECLARE_GPU_STAT

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCapture.cpp, строка 81 · prototype

```
DECLARE_GPU_STAT(MediaCapture_ProcessCapture)
```

[Одноимённые определения макроса](macros.md#macro-318)

<a id="sym-456081"></a>

## MediaCaptureDetails::FindSceneViewportAndLevel

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCapture.cpp, строка 91 · prototype

```
bool MediaCaptureDetails::FindSceneViewportAndLevel(TSharedPtr<FSceneViewport> & OutSceneViewport)
```

[Разбор связанной реализации](symbols-0457.md#sym-456167)

<a id="sym-456082"></a>

## MediaCaptureDetails::ValidateIsCapturing

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCapture.cpp, строка 94 · prototype

```
bool MediaCaptureDetails::ValidateIsCapturing(const UMediaCapture * CaptureToBeValidated)
```

[Разбор связанной реализации](symbols-0457.md#sym-456168)

Комментарий исходника

```
Validation that there is a capture
```

<a id="sym-456083"></a>

## MediaCaptureDetails::ShowSlateNotification

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCapture.cpp, строка 96 · prototype

```
void MediaCaptureDetails::ShowSlateNotification()
```

[Разбор связанной реализации](symbols-0457.md#sym-456169)

<a id="sym-456084"></a>

## UE::MediaCaptureAnalytics::SendCaptureEvent

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCapture.cpp, строка 110 · function

```
void UE::MediaCaptureAnalytics::SendCaptureEvent(const FString & CaptureType)
```

AST · строки 110–118

```
112 Если (FEngineAnalytics::IsAvailable())
114   Объявляет — TArray<FAnalyticsEventAttribute> EventAttributes;
115   Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("CaptureType"), CaptureType))
116   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("MediaFramework.CaptureStarted"), EventAttributes)
```

<a id="sym-456085"></a>

## FMediaCaptureOptions::FMediaCaptureOptions

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCapture.cpp, строка 125 · function

```
FMediaCaptureOptions::FMediaCaptureOptions()
```

AST · строки 125–134

```
126 Инициализирует — : Crop(EMediaCaptureCroppingType::None) , CustomCapturePoint(FIntPoint::ZeroValue) , bSkipFrameWhenRunningExpensiveTasks(true) , bConvertToDesiredPixelFormat(true) , bForceAlphaToOneOnConversion(false) , bAutostopOnCapture(false) , NumberOfFramesToCapture(-1)
133 Пустое тело функции.
```

<a id="sym-456086"></a>

## FMediaCaptureOptions::PostSerialize

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCapture.cpp, строка 136 · function

```
void FMediaCaptureOptions::PostSerialize(const FArchive & Ar)
```

AST с фрагментами · строки 136–149

```
138 Ветка препроцессора — #if WITH_EDITOR
139   Если (Ar.IsLoading())
141     Если (Ar.CustomVer(FUE5ReleaseStreamObjectVersion::GUID) < FUE5ReleaseStreamObjectVersion::MediaCaptureNewResizeMethods)
143       Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ResizeMethod = bResizeSourceBuffer_DEPRECATED ? EMediaCaptureResizeMethod::ResizeSource : EMediaCaptureResizeMethod::ResizeInRenderPass;
145       Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-456087"></a>

## FMediaCaptureOptions::GetColorConversionSettingsString

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCapture.cpp, строка 151 · function

```
FString FMediaCaptureOptions::GetColorConversionSettingsString() const
```

Возвращает результат ColorConversionSettings.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 151–154

```
153 Возвращает ColorConversionSettings.ToString()
```

<a id="sym-456088"></a>

## FMediaCaptureTransform::GetRotationValue

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCapture.cpp, строка 156 · function

```
float FMediaCaptureTransform::GetRotationValue(bool bInDegrees) const
```

AST · строки 156–177

```
158 Объявляет — float RotationValue;
159 Выбор ветви — switch (Rotation)
161   Ветка EMediaCaptureRotation::CW90
162     Записывает в RotationValue значение -90.0f
163     Выходит из ближайшего цикла или switch — break;
164   Ветка EMediaCaptureRotation::CCW90
165     Записывает в RotationValue значение 90.0f
166     Выходит из ближайшего цикла или switch — break;
167   Ветка EMediaCaptureRotation::CW180
168     Записывает в RotationValue значение 180.0f
169     Выходит из ближайшего цикла или switch — break;
170   Ветка EMediaCaptureRotation::None
171   Ветка default
172     Записывает в RotationValue значение 0.0f
173     Выходит из ближайшего цикла или switch — break;
176 Возвращает bInDegrees ? RotationValue : FMath::DegreesToRadians(RotationValue)
```

<a id="sym-456089"></a>

## FMediaCaptureTransform::GetScaleValue

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCapture.cpp, строка 179 · function

```
FVector2f FMediaCaptureTransform::GetScaleValue() const
```

AST · строки 179–192

```
181 Объявляет — FVector2f Scale = FVector2f::UnitVector;
182 Если (bFlipHorizontal)
184   Обновляет Scale.X операцией *= с -1.0f
186 Если (bFlipVertical)
188   Обновляет Scale.Y операцией *= с -1.0f
191 Возвращает Scale
```

<a id="sym-456090"></a>

## UMediaCapture::UMediaCapture

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCapture.cpp, строка 197 · function

```
UMediaCapture::UMediaCapture()
```

AST · строки 197–205

```
198 Инициализирует — : ValidSourceGPUMask(FRHIGPUMask::All()) , bPendingOutputResourcesInitialized(false) , bShouldCaptureRHIResource(false) , WaitingForRenderCommandExecutionCounter(0) , PendingFrameCount(0) , bIsAutoRestartRequired(false)
204 Пустое тело функции.
```

<a id="sym-456091"></a>

## UMediaCapture::~UMediaCapture

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCapture.cpp, строка 207 · prototype

```
UMediaCapture::~UMediaCapture()
```

Явное объявление · строки 207–207

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-456092"></a>

## UMediaCapture::GetSupportedRgbaSwizzleFormats

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCapture.cpp, строка 209 · function

```
const TSet<EPixelFormat> & UMediaCapture::GetSupportedRgbaSwizzleFormats()
```

Границы Ctags · строки 209–250

```
211 Объявляет — static TSet<EPixelFormat> SupportedFormats = { PF_A32B32G32R32F, PF_B8G8R8A8, PF_G8, PF_G16, PF_FloatRGB, PF_FloatRGBA, PF_R32_FLOAT, PF_G16R16, PF_G16R16F, PF_G32R32F, PF_A2B10G10R10, PF_A16B16G16R16, PF_R16F, PF_FloatR11G11B10, PF_A8, PF_R32_UINT, PF_R32_SINT, PF_R16_UINT, PF_R16_SINT, PF_R16G16B16A16_UINT, PF_R16G16B16A16_SINT, PF_R5G6B5_UNORM, PF_R8G8B8A8, PF_A8R8G8B8, PF_R8G8, PF_R32G32B32A32_UINT, PF_R16G16_UINT, PF_R8_UINT, PF_R8G8B8A8_UINT, PF_R8G8B8A8_SNORM, PF_R16G16B16A16_UNORM, PF_R16G16B16A16_SNORM, PF_R32G32_UINT, PF_R8, };
249 Возвращает SupportedFormats
```

<a id="sym-456093"></a>

## UMediaCapture::BeginDestroy

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCapture.cpp, строка 252 · function

```
void UMediaCapture::BeginDestroy()
```

AST · строки 252–261

```
254 Если (GetState() == EMediaCaptureState::Capturing || GetState() == EMediaCaptureState::Preparing)
256   Вызывает UE_LOGF(LogMediaIOCore, Warning, "%ls will be destroyed and the capture was not stopped.", *GetName())
258 Вызывает StopCapture(false)
260 Вызывает Super::BeginDestroy()
```

<a id="sym-456094"></a>

## UMediaCapture::GetDesc

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCapture.cpp, строка 263 · function

```
FString UMediaCapture::GetDesc()
```

AST · строки 263–270

```
265 Если (MediaOutput)
267   Возвращает FString::Printf(TEXT("%s [%s]"), *Super::GetDesc(), *MediaOutput->GetDesc())
269 Возвращает FString::Printf(TEXT("%s [none]"), *Super::GetDesc())
```

<a id="sym-456095"></a>

## UMediaCapture::CaptureActiveSceneViewport

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCapture.cpp, строка 272 · function

```
bool UMediaCapture::CaptureActiveSceneViewport(FMediaCaptureOptions CaptureOptions)
```

AST · строки 272–286

```
274 Вызывает StopCapture(false)
276 Вызывает check(IsInGameThread())
278 Объявляет — TSharedPtr<FSceneViewport> FoundSceneViewport;
279 Если (!MediaCaptureDetails::FindSceneViewportAndLevel(FoundSceneViewport) || !FoundSceneViewport.IsValid())
281   Вызывает UE_LOGF(LogMediaIOCore, Warning, "Can not start the capture. No viewport could be found.")
282   Возвращает false
285 Возвращает CaptureSceneViewport(FoundSceneViewport, CaptureOptions)
```

<a id="sym-456096"></a>

## UMediaCapture::CaptureSceneViewport

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCapture.cpp, строка 288 · function

```
bool UMediaCapture::CaptureSceneViewport(TSharedPtr<FSceneViewport> & SceneViewport,FMediaCaptureOptions CaptureOptions)
```

AST · строки 288–292

```
290 Объявляет — using namespace UE::MediaCapture::Private;
291 Возвращает StartSourceCapture(MakeShared<FSceneViewportCaptureSource>(this, CaptureOptions, SceneViewport))
```

<a id="sym-456097"></a>

## UMediaCapture::CaptureRHITexture

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCapture.cpp, строка 294 · function

```
bool UMediaCapture::CaptureRHITexture(const FRHICaptureResourceDescription & ResourceDescription,FMediaCaptureOptions CaptureOptions)
```

AST · строки 294–298

```
296 Объявляет — using namespace UE::MediaCapture::Private;
297 Возвращает StartSourceCapture(MakeShared<FRHIResourceCaptureSource>(this, CaptureOptions, ResourceDescription))
```

<a id="sym-456098"></a>

## UMediaCapture::CaptureTextureRenderTarget2D

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCapture.cpp, строка 300 · function

```
bool UMediaCapture::CaptureTextureRenderTarget2D(UTextureRenderTarget2D * RenderTarget,FMediaCaptureOptions CaptureOptions)
```

AST · строки 300–304

```
302 Объявляет — using namespace UE::MediaCapture::Private;
303 Возвращает StartSourceCapture(MakeShared<FRenderTargetCaptureSource>(this, CaptureOptions, RenderTarget))
```

<a id="sym-456099"></a>

## UMediaCapture::CaptureMediaTexture

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCapture.cpp, строка 306 · function

```
bool UMediaCapture::CaptureMediaTexture(UMediaTexture * InMediaTexture,FMediaCaptureOptions CaptureOptions,float Rotation,const FVector2f & Scale)
```

AST · строки 306–310

```
308 Объявляет — using namespace UE::MediaCapture::Private;
309 Возвращает StartSourceCapture(MakeShared<FMediaTextureCaptureSource>(this, CaptureOptions, InMediaTexture, Rotation, Scale))
```

<a id="sym-456100"></a>

## UMediaCapture::StartSourceCapture

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCapture.cpp, строка 312 · function

```
bool UMediaCapture::StartSourceCapture(TSharedPtr<UE::MediaCapture::Private::FCaptureSource> InSource)
```

AST · строки 312–467

```
314 Вызывает StopCapture(false)
316 Если (!InSource)
318   Вызывает ensure(false)
319   Возвращает false
322 Вызывает check(IsInGameThread())
324 Записывает в DesiredCaptureOptions значение InSource->CaptureOptions
328 Если (DesiredCaptureOptions.CapturePhase == EMediaCapturePhase::BackBufferReady)
330   Записывает в DesiredCaptureOptions.bForceAlphaToOneOnConversion значение true
333 Если (!ValidateMediaOutput())
335   Вызывает MediaCaptureDetails::ShowSlateNotification()
336   Возвращает false
339 Вызывает CacheMediaOutput(InSource->GetSourceType())
341 Если (bUseRequestedTargetSize)
343   Записывает в DesiredSize значение InSource->GetSize()
345 Иначе
345   Если (DesiredCaptureOptions.ResizeMethod == EMediaCaptureResizeMethod::ResizeSource)
347     Вызывает InSource->ResizeSourceBuffer(DesiredSize)
350 Вызывает CacheOutputOptions()
352 Объявляет — constexpr bool bCurrentlyCapturing = false;
353 Если (!InSource->ValidateSource(DesiredSize, DesiredPixelFormat, bCurrentlyCapturing))
355   Вызывает MediaCaptureDetails::ShowSlateNotification()
356   Возвращает false
359 Вызывает SetState(EMediaCaptureState::Preparing)
361 Объявляет — bool bInitialized = InitializeCapture();
362 Если (bInitialized)
364   Записывает в bInitialized значение InSource->PostInitialize()
366   Ветка препроцессора — #if WITH_EDITOR
367     Если (ShouldAutoRecordCaptureStartedEvent())
369       Вызывает RecordCaptureStartedEvent()
375 Записывает в bShouldCaptureRHIResource значение ShouldCaptureRHIResource()
377 Записывает в CaptureRenderPipeline значение MakePimpl<UE::MediaCapture::FRenderPipeline>(this)
378 Записывает в SyncPointWatcher значение MakePimpl<UE::MediaCaptureData::FSyncPointWatcher>(this)
380 Если (bInitialized)
382   Вызывает InitializeOutputResources(MediaOutput->NumberOfTextureBuffers)
383   Записывает в bInitialized значение GetState() != EMediaCaptureState::Stopped && GetState() != EMediaCaptureState::Error
386 Если (bInitialized)
389   Записывает в CaptureSource значение MoveTemp(InSource)
390   Вызывает CaptureSource->ApplyShowFlagChanges()
392   Вызывает CaptureSource->AddPasses(*CaptureRenderPipeline)
394   Если (DesiredCaptureOptions.CapturePhase != EMediaCapturePhase::EndFrame && DesiredCaptureOptions.CapturePhase != EMediaCapturePhase::BackBufferReady)
397     Объявляет — const int32 Priority = DesiredCaptureOptions.ColorConversionSettings.IsValid() ? OPENCOLORIO_SCENE_VIEW_EXTENSION_PRIORITY + 1 : 0;
399     Объявляет — FRenderTarget* RenderTarget = nullptr;
400     Если (CaptureSource->GetSceneViewport())
402       Записывает в RenderTarget значение CaptureSource->GetSceneViewport().Get()
404     Иначе
404       Если (CaptureSource->GetRenderTarget())
406         Записывает в RenderTarget значение CaptureSource->GetRenderTarget()->GameThread_GetRenderTargetResource()
409     Если (RenderTarget)
411       Записывает в ViewExtension значение FSceneViewExtensions::NewExtension<FMediaCaptureSceneViewExtension>(this, DesiredCaptureOptions.CapturePhase, Priority, RenderTarget)
413     Иначе
415       Вызывает UE_LOGF(LogMediaIOCore, Warning, "Could not acquire a render target to initialize the scene view extension. Consider changing the capture phase to End Frame.")
419   Если (ViewExtension)
421     Вызывает ensure(CaptureSource->GetCaptureType() == UE::MediaCapture::Private::ECaptureType::Immediate)
424   Если (CaptureSource->GetCaptureType() == UE::MediaCapture::Private::ECaptureType::Immediate)
426     Если (DesiredCaptureOptions.CapturePhase == EMediaCapturePhase::BackBufferReady)
428       Если (FSlateApplication::Get().GetRenderer())
430         Вызывает FSlateApplication::Get().GetRenderer()->OnBackBufferReadyToPresent().AddUObject(this, &UMediaCapture::OnBackBufferReadyToPresent)
435     Вызывает FCoreDelegates::OnBeginFrame.AddUObject(this, &UMediaCapture::OnBeginFrame_GameThread)
438     Вызывает AddFrameInfoForCaptureImmediate(GFrameCounter)
440   Иначе
442     Вызывает FCoreDelegates::OnEndFrame.AddUObject(this, &UMediaCapture::OnEndFrame_GameThread)
443     Вызывает UGameViewportClient::OnViewportRendered().AddUObject(this, &UMediaCapture::OnViewportRendered_GameThread)
446 Иначе
448   Вызывает StopCapture(/*bAllowPendingFrameToBeProcess*/ false)
449   Вызывает MediaCaptureDetails::ShowSlateNotification()
452 Ветка препроцессора — #if WITH_EDITOR
453   Вызывает UE::MediaCaptureAnalytics::SendCaptureEvent(GetCaptureSourceType())
457 Если (!GRHISupportsMultithreading)
459   Вызывает UE_LOGF(LogMediaIOCore, Display, "Experimental scheduling and AnyThread Capture was disabled because the current RHI does not support Multithreading.")
461 Иначе
461   Если (!SupportsAnyThreadCapture())
463     Вызывает UE_LOGF(LogMediaIOCore, Display, "AnyThread Capture was disabled because the media capture implementation does not have a AnyThread callback or explicitly disabled AnyThread capture.")
466 Возвращает bInitialized
```

<a id="sym-456101"></a>

## UMediaCapture::CacheMediaOutput

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCapture.cpp, строка 469 · function

```
void UMediaCapture::CacheMediaOutput(EMediaCaptureSourceType InSourceType)
```

AST · строки 469–477

```
471 Вызывает check(MediaOutput)
472 Записывает в CaptureSourceType значение InSourceType
473 Записывает в DesiredSize значение MediaOutput->GetRequestedSize()
474 Записывает в bUseRequestedTargetSize значение DesiredSize == UMediaOutput::RequestCaptureSourceSize
475 Записывает в DesiredPixelFormat значение MediaOutput->GetRequestedPixelFormat()
476 Записывает в ConversionOperation значение MediaOutput->GetConversionOperation(InSourceType)
```

<a id="sym-456102"></a>

## UMediaCapture::CacheOutputOptions

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCapture.cpp, строка 479 · function

```
void UMediaCapture::CacheOutputOptions()
```

AST · строки 479–488

```
481 Записывает в DesiredOutputSize значение GetOutputSize()
482 Записывает в DesiredOutputResourceType значение GetOutputResourceType()
483 Записывает в DesiredOutputPixelFormat значение GetOutputPixelFormat()
484 Записывает в DesiredOutputTextureDescription значение GetOutputTextureDescription()
485 Записывает в DesiredOutputBufferDescription значение GetOutputBufferDescription()
486 Записывает в MediaOutputName значение *MediaOutput->GetName()
487 Записывает в bShouldCaptureRHIResource значение ShouldCaptureRHIResource()
```

<a id="sym-456103"></a>

## UMediaCapture::GetOutputSize

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCapture.cpp, строка 490 · function

```
FIntPoint UMediaCapture::GetOutputSize() const
```

AST · строки 490–505

```
492 Выбор ветви — switch (ConversionOperation)
494   Ветка EMediaCaptureConversionOperation::RGBA8_TO_YUV_8BIT
495     Возвращает FIntPoint(DesiredSize.X / 2, DesiredSize.Y)
496   Ветка EMediaCaptureConversionOperation::RGB10_TO_YUVv210_10BIT
498     Возвращает FIntPoint((((DesiredSize.X + 47) / 48) * 48) / 6, DesiredSize.Y)
499   Ветка EMediaCaptureConversionOperation::CUSTOM
500     Возвращает GetCustomOutputSize(DesiredSize)
501   Ветка EMediaCaptureConversionOperation::NONE
502   Ветка default
503     Возвращает DesiredSize
```

<a id="sym-456104"></a>

## UMediaCapture::GetOutputPixelFormat

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCapture.cpp, строка 507 · function

```
EPixelFormat UMediaCapture::GetOutputPixelFormat() const
```

AST · строки 507–521

```
509 Выбор ветви — switch (ConversionOperation)
511   Ветка EMediaCaptureConversionOperation::RGBA8_TO_YUV_8BIT
512     Возвращает EPixelFormat::PF_B8G8R8A8
513   Ветка EMediaCaptureConversionOperation::RGB10_TO_YUVv210_10BIT
514     Возвращает EPixelFormat::PF_R32G32B32A32_UINT
515   Ветка EMediaCaptureConversionOperation::CUSTOM
516     Возвращает GetCustomOutputPixelFormat(DesiredPixelFormat)
517   Ветка EMediaCaptureConversionOperation::NONE
518   Ветка default
519     Возвращает DesiredPixelFormat
```

<a id="sym-456105"></a>

## UMediaCapture::GetOutputResourceType

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCapture.cpp, строка 523 · function

```
EMediaCaptureResourceType UMediaCapture::GetOutputResourceType() const
```

AST · строки 523–532

```
525 Выбор ветви — switch (ConversionOperation)
527   Ветка EMediaCaptureConversionOperation::CUSTOM
528     Возвращает GetCustomOutputResourceType()
529   Ветка default
530     Возвращает EMediaCaptureResourceType::Texture
```

<a id="sym-456106"></a>

## UMediaCapture::GetOutputBufferDescription

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCapture.cpp, строка 534 · function

```
FRDGBufferDesc UMediaCapture::GetOutputBufferDescription() const
```

AST · строки 534–543

```
536 Выбор ветви — switch (ConversionOperation)
538   Ветка EMediaCaptureConversionOperation::CUSTOM
539     Возвращает GetCustomBufferDescription(DesiredSize)
540   Ветка default
541     Возвращает FRDGBufferDesc()
```

<a id="sym-456107"></a>

## UMediaCapture::GetOutputTextureDescription

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCapture.cpp, строка 545 · function

```
FRDGTextureDesc UMediaCapture::GetOutputTextureDescription() const
```

AST · строки 545–552

```
547 Возвращает FRDGTextureDesc::Create2D( GetOutputSize(), GetOutputPixelFormat(), FClearValueBinding::None, GetOutputTextureFlags())
```

<a id="sym-456108"></a>

## UMediaCapture::UpdateSource

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCapture.cpp, строка 554 · function

```
bool UMediaCapture::UpdateSource(TSharedPtr<UE::MediaCapture::Private::FCaptureSource> InCaptureSource)
```

AST · строки 554–601

```
556 Если (!MediaCaptureDetails::ValidateIsCapturing(this))
558   Вызывает StopCapture(false)
559   Возвращает false
562 Вызывает check(IsInGameThread())
564 Объявляет — const TSharedPtr<UE::MediaCapture::Private::FCaptureSource> PreviousCaptureSource = CaptureSource;
565 Записывает в CaptureSource значение MoveTemp(InCaptureSource)
567 Если (!bUseRequestedTargetSize && DesiredCaptureOptions.ResizeMethod == EMediaCaptureResizeMethod::ResizeSource)
569   Вызывает CaptureSource->ResizeSourceBuffer(DesiredSize)
572 Объявляет — const bool bCurrentlyCapturing = true;
573 Если (!CaptureSource->ValidateSource(DesiredSize, DesiredPixelFormat, bCurrentlyCapturing))
575   Объявляет — constexpr bool bFlushRenderingCommands = false;
576   Вызывает CaptureSource->ResetSourceBufferSize(bFlushRenderingCommands)
577   Вызывает StopCapture(false)
578   Вызывает MediaCaptureDetails::ShowSlateNotification()
579   Возвращает false
582 Если (!CaptureSource->UpdateSourceImpl())
584   Объявляет — constexpr bool bFlushRenderingCommands = false;
585   Вызывает CaptureSource->ResetSourceBufferSize(bFlushRenderingCommands)
586   Вызывает StopCapture(false)
587   Вызывает MediaCaptureDetails::ShowSlateNotification()
588   Возвращает false
592 Объявляет — FScopeLock Lock(&AccessingCapturingSource);
594 Вызывает WaitForPendingTasks()
596 Объявляет — constexpr bool bFlushRenderingCommands = false;
597 Вызывает PreviousCaptureSource->ResetSourceBufferSize(bFlushRenderingCommands)
600 Возвращает true
```

<a id="sym-456109"></a>

## UMediaCapture::UseExperimentalScheduling

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCapture.cpp, строка 603 · function

```
bool UMediaCapture::UseExperimentalScheduling() const
```

AST · строки 603–606

```
605 Возвращает GRHISupportsMultithreading && CVarMediaIOEnableExperimentalScheduling.GetValueOnAnyThread() == 1
```

<a id="sym-456110"></a>

## UMediaCapture::GetAnalyticsEventAttributes

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCapture.cpp, строка 609 · function

```
void UMediaCapture::GetAnalyticsEventAttributes(const FString & EventName,TArray<FAnalyticsEventAttribute> & InOutAttributes) const
```

AST · строки 609–617

```
611 Объявляет — const FIntPoint Resolution = GetDesiredSize();
613 Вызывает InOutAttributes.Add(FAnalyticsEventAttribute(TEXT("CaptureType"), GetCaptureSourceType()))
614 Вызывает InOutAttributes.Add(FAnalyticsEventAttribute(TEXT("ResolutionWidth"), FString::Printf(TEXT("%d"), Resolution.X)))
615 Вызывает InOutAttributes.Add(FAnalyticsEventAttribute(TEXT("ResolutionHeight"), FString::Printf(TEXT("%d"), Resolution.Y)))
616 Вызывает InOutAttributes.Add(FAnalyticsEventAttribute(TEXT("UsesOCIO"), DesiredCaptureOptions.ColorConversionSettings.IsValid() ? TEXT("Yes") : TEXT("No")))
```

<a id="sym-456111"></a>

## UMediaCapture::RecordCaptureStartedEvent

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCapture.cpp, строка 619 · function

```
void UMediaCapture::RecordCaptureStartedEvent() const
```

AST · строки 619–630

```
621 Если (FEngineAnalytics::IsAvailable())
623   Объявляет — const FString EventName = TEXT("CaptureStarted");
625   Объявляет — TArray<FAnalyticsEventAttribute> EventAttributes;
626   Вызывает GetAnalyticsEventAttributes(EventName, EventAttributes)
628   Вызывает FEngineAnalytics::GetProvider().RecordEvent(GetAnalyticsEventPrefix() + EventName, EventAttributes)
```

<a id="sym-456112"></a>

## UMediaCapture::UseAnyThreadCapture

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCapture.cpp, строка 633 · function

```
bool UMediaCapture::UseAnyThreadCapture() const
```

AST · строки 633–639

```
635 Возвращает GRHISupportsMultithreading && CVarMediaIOEnableExperimentalScheduling.GetValueOnAnyThread() && CVarMediaIOScheduleOnAnyThread.GetValueOnAnyThread() && SupportsAnyThreadCapture()
```

<a id="sym-456113"></a>

## UMediaCapture::UpdateSceneViewport

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCapture.cpp, строка 641 · function

```
bool UMediaCapture::UpdateSceneViewport(TSharedPtr<FSceneViewport> & InSceneViewport)
```

AST · строки 641–645

```
643 Вызывает check(CaptureSource)
644 Возвращает UpdateSource(MakeShared<UE::MediaCapture::Private::FSceneViewportCaptureSource>(this, CaptureSource->CaptureOptions, InSceneViewport))
```

<a id="sym-456114"></a>

## UMediaCapture::UpdateTextureRenderTarget2D

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCapture.cpp, строка 647 · function

```
bool UMediaCapture::UpdateTextureRenderTarget2D(UTextureRenderTarget2D * InRenderTarget2D)
```

AST · строки 647–651

```
649 Вызывает check(CaptureSource)
650 Возвращает UpdateSource(MakeShared<UE::MediaCapture::Private::FRenderTargetCaptureSource>(this, CaptureSource->CaptureOptions, InRenderTarget2D))
```

<a id="sym-456115"></a>

## UMediaCapture::StopCapture

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCapture.cpp, строка 653 · function

```
void UMediaCapture::StopCapture(bool bAllowPendingFrameToBeProcess)
```

Передаёт управление StopCapture_Callback с аргументами bAllowPendingFrameToBeProcess, FSimpleDelegate{}. Сам вызов записан как отдельная инструкция.

AST · строки 653–656

```
655 Вызывает StopCapture_Callback(bAllowPendingFrameToBeProcess, FSimpleDelegate{})
```

<a id="sym-456116"></a>

## UMediaCapture::StopCapture_Callback

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCapture.cpp, строка 658 · function

```
void UMediaCapture::StopCapture_Callback(bool bAllowPendingFrameToBeProcess,FSimpleDelegate Callback)
```

AST · строки 658–773

```
660 Если (bWaitingForStopCapture)
663   Завершает вызов без значения
666 Если (!IsInGameThread())
668   Объявляет — TWeakObjectPtr<UMediaCapture> Self = this;
669   Вызывает AsyncTask(ENamedThreads::GameThread, [Self, bAllowPendingFrameToBeProcess, Callback]() { UMediaCapture* MediaCapture = Self.Get(); if (UObjectInitialized() && MediaCapture) { MediaCapture->StopCapture_Callback(bAllowPendingFrameToBeProcess, Callback); } })
678   Завершает вызов без значения
681 Если (GetState() != EMediaCaptureState::StopRequested && GetState() != EMediaCaptureState::Capturing)
683   Записывает в bAllowPendingFrameToBeProcess значение false
686 Если (bAllowPendingFrameToBeProcess)
688   Если (GetState() != EMediaCaptureState::Stopped && GetState() != EMediaCaptureState::StopRequested)
690     Вызывает SetState(EMediaCaptureState::StopRequested)
693     Если (DesiredCaptureOptions.bAutostopOnCapture != true)
695       Вызывает WaitForPendingTasks()
699 Иначе
701   Если (FSlateApplication::IsInitialized())
703     Если (FSlateApplication::Get().GetRenderer())
705       Вызывает FSlateApplication::Get().GetRenderer()->OnBackBufferReadyToPresent().RemoveAll(this)
709   Если (FrameManager)
711     Вызывает FrameManager->ForEachFrame([](const TSharedPtr<UE::MediaCaptureData::FFrame> InFrame) { StaticCastSharedPtr<UE::MediaCaptureData::FCaptureFrame>(InFrame)->bMediaCaptureActive = false; })
717   Если (GetState() != EMediaCaptureState::Stopped)
719     Если (SupportsStopCapture_Future())
721       Вызывает SetState(EMediaCaptureState::StopRequested)
724       Записывает в bWaitingForStopCapture значение true
726     Иначе
728       Вызывает SetState(EMediaCaptureState::Stopped)
731     Вызывает FCoreDelegates::OnBeginFrame.RemoveAll(this)
732     Вызывает FCoreDelegates::OnEndFrame.RemoveAll(this)
733     Вызывает UGameViewportClient::OnViewportRendered().RemoveAll(this)
735     Цикл с условием — while (WaitingForRenderCommandExecutionCounter.load() > 0 || bPendingOutputResourcesInitialized)
737       Вызывает FlushRenderingCommands()
740     Если (SupportsStopCapture_Future())
742       Объявляет — TWeakObjectPtr<UMediaCapture> Self = this;
744       Вызывает TRACE_BOOKMARK(TEXT("UMediaCapture::InitiateStopCapture"))
745       Вызывает StopCapture_Future().Then([Self, Callback](TFuture<void>) mutable { AsyncTask(ENamedThreads::GameThread, [Self, Callback] { // Setting bEvenifPendingKill because this might be called as part of BeginDestroy, // but we still want to cleanup card connections. if (TStrongObjectPtr<UMediaCapture> Capture = Self.Pin(/*bEvenIfPendingKill=*/true)) { Capture->SetState(EMediaCaptureState::Stopped); Capture->PostCaptureCleanup(); Callback.ExecuteIfBound(); TRACE_BOOKMARK(TEXT("UMediaCapture::CompleteStopCapture")); } }); })
761     Иначе
763       Вызывает StopCaptureImpl(false)
764       Вызывает PostCaptureCleanup()
765       Вызывает Callback.ExecuteIfBound()
768   Иначе
770     Вызывает Callback.ExecuteIfBound()
```

<a id="sym-456117"></a>

## UMediaCapture::StopCapture_Callback::__anonfadb30790202

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCapture.cpp, строка 670 · function

```
UMediaCapture::StopCapture_Callback::__anonfadb30790202()
```

Лямбда AST · строки 670–676

```
669 Захват лямбды — [Self, bAllowPendingFrameToBeProcess, Callback]
671 Объявляет — UMediaCapture* MediaCapture = Self.Get();
672 Если (UObjectInitialized() && MediaCapture)
674   Вызывает MediaCapture->StopCapture_Callback(bAllowPendingFrameToBeProcess, Callback)
```

<a id="sym-456118"></a>

## UMediaCapture::StopCapture_Callback::__anonfadb30790302

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCapture.cpp, строка 712 · function

```
UMediaCapture::StopCapture_Callback::__anonfadb30790302(const TSharedPtr<UE::MediaCaptureData::FFrame> InFrame)
```

Лямбда AST · строки 712–714

```
711 Захват лямбды — []
713 Записывает в StaticCastSharedPtr<UE::MediaCaptureData::FCaptureFrame>(InFrame)->bMediaCaptureActive значение false
```

<a id="sym-456119"></a>

## UMediaCapture::StopCapture_Callback::__anonfadb30790402

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCapture.cpp, строка 746 · function

```
UMediaCapture::StopCapture_Callback::__anonfadb30790402(TFuture<void>)
```

Лямбда AST · строки 746–759

```
745 Захват лямбды — [Self, Callback]
747 Вызывает AsyncTask(ENamedThreads::GameThread, [Self, Callback] { // Setting bEvenifPendingKill because this might be called as part of BeginDestroy, // but we still want to cleanup card connections. if (TStrongObjectPtr<UMediaCapture> Capture = Self.Pin(/*bEvenIfPendingKill=*/true)) { Capture->SetState(EMediaCaptureState::Stopped); Capture->PostCaptureCleanup(); Callback.ExecuteIfBound(); TRACE_BOOKMARK(TEXT("UMediaCapture::CompleteStopCapture")); } })
```

<a id="sym-456120"></a>

## UMediaCapture::StopCapture_Callback::__anonfadb30790402::__anonfadb30790502

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCapture.cpp, строка 748 · function

```
UMediaCapture::StopCapture_Callback::__anonfadb30790402::__anonfadb30790502
```

Лямбда AST · строки 748–758

```
747 Захват лямбды — [Self, Callback]
751 Если (TStrongObjectPtr<UMediaCapture> Capture = Self.Pin(/*bEvenIfPendingKill=*/true))
753   Вызывает Capture->SetState(EMediaCaptureState::Stopped)
754   Вызывает Capture->PostCaptureCleanup()
755   Вызывает Callback.ExecuteIfBound()
756   Вызывает TRACE_BOOKMARK(TEXT("UMediaCapture::CompleteStopCapture"))
```

<a id="sym-456121"></a>

## UMediaCapture::SetMediaOutput

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCapture.cpp, строка 775 · function

```
void UMediaCapture::SetMediaOutput(UMediaOutput * InMediaOutput)
```

AST · строки 775–781

```
777 Если (GetState() == EMediaCaptureState::Stopped)
779   Записывает в MediaOutput значение InMediaOutput
```

<a id="sym-456122"></a>

## UMediaCapture::SetCaptureAudioDevice

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCapture.cpp, строка 783 · function

```
bool UMediaCapture::SetCaptureAudioDevice(const FAudioDeviceHandle & InAudioDeviceHandle)
```

AST · строки 783–795

```
785 Объявляет — bool bSuccess = true;
786 Если (CaptureSource)
788   Записывает в bSuccess значение UpdateAudioDeviceImpl(InAudioDeviceHandle)
790 Если (bSuccess)
792   Записывает в AudioDeviceHandle значение InAudioDeviceHandle
794 Возвращает bSuccess
```

<a id="sym-456123"></a>

## UMediaCapture::CaptureImmediate_RenderThread

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCapture.cpp, строка 797 · function

```
void UMediaCapture::CaptureImmediate_RenderThread(FRDGBuilder & GraphBuilder,FRHITexture * InSourceTexture,FIntRect SourceViewRect)
```

AST · строки 797–804

```
799 Объявляет — bool bCaptureSucceeded = TryCaptureImmediate_RenderThread(GraphBuilder, InSourceTexture, SourceViewRect);
800 Если (!bCaptureSucceeded)
802   Вызывает UE_LOGF(LogMediaIOCore, VeryVerbose, "[%ls] - Failed to capture resource.", *MediaOutputName)
```

<a id="sym-456124"></a>

## UMediaCapture::TryCaptureImmediate_RenderThread

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCapture.cpp, строка 806 · function

```
bool UMediaCapture::TryCaptureImmediate_RenderThread(FRDGBuilder & GraphBuilder,FRHITexture * InSourceTexture,FIntRect SourceViewRect)
```

AST · строки 806–815

```
808 Объявляет — UE::MediaCaptureData::FCaptureFrameArgs CaptureArgs{ GraphBuilder };
809 Записывает в CaptureArgs.MediaCapture значение this
810 Записывает в CaptureArgs.DesiredSize значение DesiredSize
811 Записывает в CaptureArgs.ResourceToCapture значение InSourceTexture
812 Записывает в CaptureArgs.SourceViewRect значение SourceViewRect
814 Возвращает CaptureImmediate_RenderThread(CaptureArgs)
```

<a id="sym-456125"></a>

## UMediaCapture::CaptureImmediate_RenderThread

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCapture.cpp, строка 817 · function

```
void UMediaCapture::CaptureImmediate_RenderThread(FRDGBuilder & GraphBuilder,FRDGTextureRef InSourceTextureRef,FIntRect SourceViewRect)
```

AST · строки 817–824

```
819 Объявляет — bool bCaptureSucceeded = TryCaptureImmediate_RenderThread(GraphBuilder, InSourceTextureRef, SourceViewRect);
820 Если (!bCaptureSucceeded)
822   Вызывает UE_LOGF(LogMediaIOCore, VeryVerbose, "[%ls] - Failed to capture resource.", *MediaOutputName)
```

<a id="sym-456126"></a>

## UMediaCapture::TryCaptureImmediate_RenderThread

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCapture.cpp, строка 826 · function

```
bool UMediaCapture::TryCaptureImmediate_RenderThread(FRDGBuilder & GraphBuilder,FRDGTextureRef InSourceTextureRef,FIntRect SourceViewRect)
```

AST с фрагментами · строки 826–844

```
830 Операция — ++WaitingForRenderCommandExecutionCounter
832 Операция — ON_SCOPE_EXIT { --WaitingForRenderCommandExecutionCounter; }
837 Объявляет — UE::MediaCaptureData::FCaptureFrameArgs CaptureArgs{GraphBuilder};
838 Записывает в CaptureArgs.MediaCapture значение this
839 Записывает в CaptureArgs.DesiredSize значение DesiredSize
840 Записывает в CaptureArgs.RDGResourceToCapture значение InSourceTextureRef
841 Записывает в CaptureArgs.SourceViewRect значение SourceViewRect
843 Возвращает CaptureImmediate_RenderThread(CaptureArgs)
```

<a id="sym-456127"></a>

## UMediaCapture::CaptureImmediate_RenderThread

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCapture.cpp, строка 846 · function

```
bool UMediaCapture::CaptureImmediate_RenderThread(const UE::MediaCaptureData::FCaptureFrameArgs & Args)
```

AST · строки 846–1006

```
848 Объявляет — using namespace UE::MediaCaptureData;
849 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UMediaCapture::CaptureImmediate_RenderThread)
850 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*FString::Printf(TEXT("MediaCapturePipe: %llu"), GFrameCounterRenderThread % 10))
852 Вызывает check(IsInRenderingThread())
854 Если (bIsAutoRestartRequired)
856   Возвращает false
860 Если (bPendingOutputResourcesInitialized)
862   Вызывает UE_LOGF(LogMediaIOCore, VeryVerbose, "Could not capture frame. Output resources haven't been initialized")
863   Возвращает false
866 Если (!MediaOutput)
868   Возвращает false
871 Если (GetState() == EMediaCaptureState::Error)
873   Возвращает false
876 Если (CaptureSource && CaptureSource->GetCaptureType() != UE::MediaCapture::Private::ECaptureType::Immediate)
878   Вызывает UE_LOGF(LogMediaIOCore, Error, "[%ls] - Trying to capture a RHI resource with another capture type.", *MediaOutputName)
879   Вызывает SetState(EMediaCaptureState::Error)
882 Если (GetState() != EMediaCaptureState::Capturing && GetState() != EMediaCaptureState::StopRequested)
884   Возвращает false
887 Если (DesiredCaptureOptions.bSkipFrameWhenRunningExpensiveTasks && !FSlateThrottleManager::Get().IsAllowingExpensiveTasks())
889   Возвращает false
892 Если (CaptureSource.IsValid() == false)
894   Вызывает UE_LOGF(LogMediaIOCore, Error, "[%ls] - Trying to capture a RHI resource with an invalid source.", *MediaOutputName)
895   Вызывает SetState(EMediaCaptureState::Error)
896   Возвращает false
899 Если (CaptureSource->GetSourceType() == EMediaCaptureSourceType::RHI_RESOURCE)
902   Записывает в StaticCastSharedPtr<UE::MediaCapture::Private::FRHIResourceCaptureSource>(CaptureSource)->ResourceDescription.ResourceSize значение Args.GetSizeXY()
906 Объявляет — bool bFoundMatchingData = false;
907 Объявляет — FQueuedCaptureData NextCaptureData;
910 Объявляет — FScopeLock ScopeLock(&CaptureDataQueueCriticalSection);
911 Цикл — for (auto It = CaptureDataQueue.CreateIterator(); It; ++It)
913   Если (It->BaseData.SourceFrameNumberRenderThread == GFrameCounterRenderThread)
915     Записывает в NextCaptureData значение *It
916     Записывает в bFoundMatchingData значение true
917     Вызывает It.RemoveCurrent()
918     Выходит из ближайшего цикла или switch — break;
920   Иначе
920     Если (GFrameCounterRenderThread > It->BaseData.SourceFrameNumberRenderThread && GFrameCounterRenderThread - It->BaseData.SourceFrameNumberRenderThread > MaxCaptureDataAgeInFrames)
924       Вызывает It.RemoveCurrent()
928 Если (bFoundMatchingData == false)
930   Вызывает UE_LOGF(LogMediaIOCore, Warning, "Can't capture frame. Could not find the matching game frame %llu.", GFrameCounterRenderThread)
931   Возвращает false
934 Если (GetState() == EMediaCaptureState::StopRequested && PendingFrameCount.load() <= 0)
937   Вызывает StopCapture(false)
938   Возвращает false
942 Объявляет — TSharedPtr<FCaptureFrame> CapturingFrame;
943 Если (GetState() != EMediaCaptureState::StopRequested)
945   Записывает в CapturingFrame значение FrameManager->GetNextAvailable<FCaptureFrame>()
948 Если (!CapturingFrame && GetState() != EMediaCaptureState::StopRequested)
950   Если (DesiredCaptureOptions.OverrunAction == EMediaCaptureOverrunAction::Flush)
952     Вызывает WaitForSingleExperimentalSchedulingTaskToComplete()
954     Записывает в CapturingFrame значение FrameManager->GetNextAvailable<FCaptureFrame>()
956     Если (!CapturingFrame)
958       Вызывает UE_LOGF(LogMediaIOCore, Error, "[%ls] - No frames available for capture for frame %llu. This should not happen.", *MediaOutputName, GFrameCounterRenderThread)
961       Вызывает SetState(EMediaCaptureState::Error)
962       Возвращает false
965   Иначе
968     Вызывает UE_LOGF(LogMediaIOCore, Warning, "[%ls] - No frames available for capture of frame %llu. Skipping", *MediaOutputName, GFrameCounterRenderThread)
973 Вызывает PrintFrameState()
975 Если (!CapturingFrame || CapturingFrame->FrameId == -1)
977   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UMediaCapture::Capture_Invalid)
980 Вызывает UE_LOGF(LogMediaIOCore, Verbose, "[%ls - %ls] - Capturing frame %d", *MediaOutputName, *FThreadManager::GetThreadName(FPlatformTLS::GetCurrentThreadId()), CapturingFrame ? CapturingFrame->FrameId : -1)
982 Объявляет — bool bCaptureSucceeded = false;
983 Если (CapturingFrame)
988   Записывает в CapturingFrame->CaptureBaseData значение MoveTemp(NextCaptureData.BaseData)
989   Записывает в CapturingFrame->CaptureBaseData.SourceFrameNumber значение ++CaptureRequestCount
990   Записывает в CapturingFrame->UserData значение MoveTemp(NextCaptureData.UserData)
992   Записывает в bCaptureSucceeded значение ProcessCapture_RenderThread(CapturingFrame, Args)
996 Если (!UseExperimentalScheduling())
998   Если (TSharedPtr<FCaptureFrame> NextPending = FrameManager->PeekNextPending<FCaptureFrame>())
1000     Вызывает UE_LOGF(LogMediaIOCore, Verbose, "[%ls - %ls] - Processing pending frame %d", *MediaOutputName, *FThreadManager::GetThreadName(FPlatformTLS::GetCurrentThreadId()), NextPending ? NextPending->FrameId : -1)
1001     Записывает в bCaptureSucceeded значение ProcessReadyFrame_RenderThread(Args.GraphBuilder.RHICmdList, this, NextPending)
1005 Возвращает bCaptureSucceeded
```

<a id="sym-456128"></a>

## UMediaCapture::GetTextureRenderTarget

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCapture.cpp, строка 1008 · function

```
UTextureRenderTarget2D * UMediaCapture::GetTextureRenderTarget() const
```

AST · строки 1008–1015

```
1010 Если (CaptureSource)
1012   Возвращает CaptureSource->GetRenderTarget()
1014 Возвращает nullptr
```

<a id="sym-456129"></a>

## UMediaCapture::GetCapturingSceneViewport

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCapture.cpp, строка 1017 · function

```
TSharedPtr<FSceneViewport> UMediaCapture::GetCapturingSceneViewport() const
```

AST · строки 1017–1024

```
1019 Если (CaptureSource)
1021   Возвращает CaptureSource->GetSceneViewport()
1023 Возвращает nullptr
```

<a id="sym-456130"></a>

## UMediaCapture::GetCaptureSourceType

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCapture.cpp, строка 1026 · function

```
FString UMediaCapture::GetCaptureSourceType() const
```

AST · строки 1026–1031

```
1028 Объявляет — const UEnum* EnumType = StaticEnum<EMediaCaptureSourceType>();
1029 Вызывает check(EnumType)
1030 Возвращает EnumType->GetNameStringByValue((int8)CaptureSourceType)
```

<a id="sym-456131"></a>

## UMediaCapture::SetState

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCapture.cpp, строка 1033 · function

```
void UMediaCapture::SetState(EMediaCaptureState InNewState)
```

AST · строки 1033–1055

```
1035 Если (MediaState != InNewState)
1037   Записывает в MediaState значение InNewState
1038   Если (IsInGameThread())
1040     Вызывает BroadcastStateChanged()
1042   Иначе
1044     Объявляет — TWeakObjectPtr<UMediaCapture> Self = this;
1045     Вызывает AsyncTask(ENamedThreads::GameThread, [Self] { UMediaCapture* MediaCapture = Self.Get(); if (UObjectInitialized() && MediaCapture) { MediaCapture->BroadcastStateChanged(); } })
```

<a id="sym-456132"></a>

## UMediaCapture::SetState::__anonfadb30790602

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCapture.cpp, строка 1046 · function

```
UMediaCapture::SetState::__anonfadb30790602
```

Лямбда AST · строки 1046–1052

```
1045 Захват лямбды — [Self]
1047 Объявляет — UMediaCapture* MediaCapture = Self.Get();
1048 Если (UObjectInitialized() && MediaCapture)
1050   Вызывает MediaCapture->BroadcastStateChanged()
```

<a id="sym-456133"></a>

## UMediaCapture::RestartCapture

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCapture.cpp, строка 1057 · function

```
void UMediaCapture::RestartCapture()
```

AST · строки 1057–1106

```
1059 Вызывает check(IsInGameThread())
1061 Вызывает UE_LOGF(LogMediaIOCore, Log, "Media Capture restarting for new size %dx%d", CaptureSource->GetSize().X, CaptureSource->GetSize().Y)
1063 Если (FrameManager)
1065   Вызывает FrameManager->ForEachFrame([](const TSharedPtr<UE::MediaCaptureData::FFrame> InFrame) { StaticCastSharedPtr<UE::MediaCaptureData::FCaptureFrame>(InFrame)->bMediaCaptureActive = false; })
1071 Объявляет — constexpr bool bAllowPendingFrameToBeProcess = false;
1072 Если (GetState() != EMediaCaptureState::Stopped)
1074   Вызывает SetState(EMediaCaptureState::Preparing)
1076   Вызывает WaitForPendingTasks()
1078   Вызывает StopCaptureImpl(bAllowPendingFrameToBeProcess)
1080   Записывает в DesiredSize значение CaptureSource->GetSize()
1081   Вызывает CacheOutputOptions()
1083   Объявляет — bool bInitialized = InitializeCapture();
1084   Если (bInitialized)
1086     Записывает в bInitialized значение CaptureSource->PostInitialize()
1090   Записывает в bShouldCaptureRHIResource значение ShouldCaptureRHIResource()
1092   Если (bInitialized)
1094     Вызывает InitializeOutputResources(MediaOutput->NumberOfTextureBuffers)
1095     Записывает в bInitialized значение GetState() != EMediaCaptureState::Stopped
1098   Если (!bInitialized)
1100     Вызывает SetState(EMediaCaptureState::Stopped)
1101     Вызывает MediaCaptureDetails::ShowSlateNotification()
1105 Записывает в bIsAutoRestartRequired значение false
```

<a id="sym-456134"></a>

## UMediaCapture::RestartCapture::__anonfadb30790702

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCapture.cpp, строка 1066 · function

```
UMediaCapture::RestartCapture::__anonfadb30790702(const TSharedPtr<UE::MediaCaptureData::FFrame> InFrame)
```

Лямбда AST · строки 1066–1068

```
1065 Захват лямбды — []
1067 Записывает в StaticCastSharedPtr<UE::MediaCaptureData::FCaptureFrame>(InFrame)->bMediaCaptureActive значение false
```

<a id="sym-456135"></a>

## UMediaCapture::BroadcastStateChanged

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCapture.cpp, строка 1108 · function

```
void UMediaCapture::BroadcastStateChanged()
```

AST · строки 1108–1112

```
1110 Вызывает OnStateChanged.Broadcast()
1111 Вызывает OnStateChangedNative.Broadcast()
```

<a id="sym-456136"></a>

## UMediaCapture::SetFixedViewportSize

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCapture.cpp, строка 1114 · function

```
void UMediaCapture::SetFixedViewportSize(TSharedPtr<FSceneViewport> InSceneViewport,FIntPoint InSize)
```

AST · строки 1114–1118

```
1116 Вызывает InSceneViewport->SetFixedViewportSize(InSize.X, InSize.Y)
1117 Записывает в bViewportHasFixedViewportSize значение true
```

<a id="sym-456137"></a>

## UMediaCapture::ResetFixedViewportSize

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCapture.cpp, строка 1120 · function

```
void UMediaCapture::ResetFixedViewportSize(TSharedPtr<FSceneViewport> InViewport,bool bInFlushRenderingCommands)
```

AST · строки 1120–1131

```
1122 Если (bViewportHasFixedViewportSize && InViewport.IsValid())
1124   Если (bInFlushRenderingCommands)
1126     Вызывает WaitForPendingTasks()
1128   Вызывает InViewport->SetFixedViewportSize(0, 0)
1129   Записывает в bViewportHasFixedViewportSize значение false
```

<a id="sym-456138"></a>

## UMediaCapture::GetRGBToYUVConversionMatrix

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCapture.cpp, строка 1133 · function

```
const FMatrix & UMediaCapture::GetRGBToYUVConversionMatrix() const
```

Границы Ctags · строки 1133–1136

```
1135 Возвращает MediaShaders::RgbToYuvRec709Scaled
```

<a id="sym-456139"></a>

## UMediaCapture::WaitForSingleExperimentalSchedulingTaskToComplete

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCapture.cpp, строка 1138 · function

```
void UMediaCapture::WaitForSingleExperimentalSchedulingTaskToComplete()
```

AST · строки 1138–1154

```
1140 Если (UseExperimentalScheduling())
1143   Вызывает SyncPointWatcher->WaitForSinglePendingTaskToComplete()
1145   Если (!UseAnyThreadCapture())
1148     Если (IsInGameThread())
1150       Вызывает FlushRenderingCommands()
```

<a id="sym-456140"></a>

## UMediaCapture::WaitForAllExperimentalSchedulingTasksToComplete

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCapture.cpp, строка 1156 · function

```
void UMediaCapture::WaitForAllExperimentalSchedulingTasksToComplete()
```

AST · строки 1156–1171

```
1158 Если (UseExperimentalScheduling())
1160   Вызывает SyncPointWatcher->WaitForAllPendingTasksToComplete()
1162   Если (!UseAnyThreadCapture())
1165     Если (IsInGameThread())
1167       Вызывает FlushRenderingCommands()
```

<a id="sym-456141"></a>

## UMediaCapture::WaitForPendingTasks

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCapture.cpp, строка 1173 · function

```
void UMediaCapture::WaitForPendingTasks()
```

AST · строки 1173–1181

```
1175 Цикл с условием — while (WaitingForRenderCommandExecutionCounter.load() > 0)
1177   Вызывает FlushRenderingCommands()
1180 Вызывает WaitForAllExperimentalSchedulingTasksToComplete()
```

<a id="sym-456142"></a>

## UMediaCapture::OnBackBufferReadyToPresent

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCapture.cpp, строка 1183 · function

```
void UMediaCapture::OnBackBufferReadyToPresent(SWindow & SlateWindow,ISlateViewportProvider & ViewportProvider)
```

AST · строки 1183–1194

```
1185 Если (GetState() != EMediaCaptureState::Stopped)
1187   Если (CaptureSource->GetTargetWindow().Get() == &SlateWindow)
1189     Объявляет — FRDGBuilder GraphBuilder(FRHICommandListImmediate::Get());
1190     Вызывает TryCaptureImmediate_RenderThread(GraphBuilder, ViewportProvider.GetBackBufferResource())
1191     Вызывает GraphBuilder.Execute()
```

<a id="sym-456143"></a>

## UMediaCapture::ProcessCapture_GameThread

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCapture.cpp, строка 1196 · function

```
void UMediaCapture::ProcessCapture_GameThread()
```

AST · строки 1196–1242

```
1198 Объявляет — using namespace UE::MediaCaptureData;
1201 Объявляет — TSharedPtr<FCaptureFrame> CapturingFrame;
1202 Если (GetState() != EMediaCaptureState::StopRequested)
1204   Записывает в CapturingFrame значение FrameManager->GetNextAvailable<FCaptureFrame>()
1208 Если (!CapturingFrame && GetState() != EMediaCaptureState::StopRequested)
1210   Если (DesiredCaptureOptions.OverrunAction == EMediaCaptureOverrunAction::Flush)
1212     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MediaCapture::FlushRenderingCommands)
1213     Вызывает UE_LOGF(LogMediaIOCore, VeryVerbose, "[%ls] - Flushing commands.", *MediaOutputName)
1215     Вызывает FlushRenderingCommands()
1217     Вызывает WaitForSingleExperimentalSchedulingTaskToComplete()
1220     Записывает в CapturingFrame значение FrameManager->GetNextAvailable<FCaptureFrame>()
1222     Если (!CapturingFrame)
1224       Вызывает UE_LOGF(LogMediaIOCore, Error, "[%ls] - Flushing commands didn't give us back available frames to process." , *MediaOutputName)
1225       Вызывает StopCapture(false)
1226       Завершает вызов без значения
1229   Иначе
1229     Если (DesiredCaptureOptions.OverrunAction == EMediaCaptureOverrunAction::Skip)
1232       Вызывает UE_LOGF(LogMediaIOCore, Verbose, "[%ls] - No frames available for capture. Skipping", *MediaOutputName)
1237 Вызывает InitializeCaptureFrame(CapturingFrame)
1239 Вызывает PrintFrameState()
1241 Вызывает PrepareAndDispatchCapture_GameThread(CapturingFrame)
```

<a id="sym-456144"></a>

## UMediaCapture::PrepareAndDispatchCapture_GameThread

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCapture.cpp, строка 1244 · function

```
void UMediaCapture::PrepareAndDispatchCapture_GameThread(const TSharedPtr<UE::MediaCaptureData::FCaptureFrame> & CapturingFrame)
```

AST · строки 1244–1319

```
1246 Объявляет — using namespace UE::MediaCaptureData;
1251 Объявляет — FScopeLock Lock(&AccessingCapturingSource);
1253 Если (CaptureSource.IsValid())
1255   Операция — ++WaitingForRenderCommandExecutionCounter
1257   Объявляет — const FRHIGPUMask SourceGPUMask = ValidSourceGPUMask;
1259   Объявляет — TWeakObjectPtr<UMediaCapture> WeakThis = this;
1261   Вызывает UE_LOGF(LogMediaIOCore, Verbose, "[%ls] - Queuing frame to capture %d", *MediaOutputName, CapturingFrame ? CapturingFrame->FrameId : -1)
1264   Вызывает ENQUEUE_RENDER_COMMAND(FMediaOutputCaptureFrameCreateTexture)( [WeakThis, CaptureSource_RT = CaptureSource, CapturingFrame, InDesiredSize = DesiredSize, SourceGPUMask](FRHICommandListImmediate& RHICmdList) { SCOPED_GPU_MASK(RHICmdList, SourceGPUMask); TStrongObjectPtr<UMediaCapture> This = WeakThis.Pin(); if (!This.IsValid()) { return; } TSharedPtr<FCaptureFrame> NextPending = This->FrameManager->PeekNextPending<FCaptureFrame>(); if (NextPending && CapturingFrame) { ensure(NextPending->FrameId != CapturingFrame->FrameId); } // Capture frame { FRDGBuilder GraphBuilder(RHICmdList); FTextureRHIRef SourceTexture = CaptureSource_RT->GetSourceTextureForInput_RenderThread(); FCaptureFrameArgs CaptureArgs{ GraphBuilder }; CaptureArgs.MediaCapture = This.Get(); CaptureArgs.DesiredSize = InDesiredSize; CaptureArgs.ResourceToCapture = MoveTemp(SourceTexture); This->ProcessCapture_RenderThread(CapturingFrame, CaptureArgs); UE_LOGF(LogMediaIOCore, Verbose, "[%ls] - Captured frame %d", *This->MediaOutputName, CapturingFrame ? CapturingFrame->FrameId : -1); GraphBuilder.Execute(); } if (!This->UseExperimentalScheduling()) { //Process the next pending frame UE_LOGF(LogMediaIOCore, Verbose, "[%ls] - Processing pending frame %d", *This->MediaOutputName, NextPending ? NextPending->FrameId : -1); if (NextPending) { This->ProcessReadyFrame_RenderThread(RHICmdList, This.Get(), NextPending); } } // Whatever happens, we want to decrement our counter to track enqueued commands --This->WaitingForRenderCommandExecutionCounter; })
1313   Если (DesiredCaptureOptions.bAutostopOnCapture && GetState() == EMediaCaptureState::Capturing && CaptureRequestCount == DesiredCaptureOptions.NumberOfFramesToCapture)
1315     Вызывает StopCapture(true)
```

<a id="sym-456145"></a>

## UMediaCapture::PrepareAndDispatchCapture_GameThread::__anonfadb30790802

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCapture.cpp, строка 1266 · function

```
UMediaCapture::PrepareAndDispatchCapture_GameThread::__anonfadb30790802(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 1266–1310

```
1265 Захват лямбды — [WeakThis, CaptureSource_RT = CaptureSource, CapturingFrame, InDesiredSize = DesiredSize, SourceGPUMask]
1267 Вызывает SCOPED_GPU_MASK(RHICmdList, SourceGPUMask)
1269 Объявляет — TStrongObjectPtr<UMediaCapture> This = WeakThis.Pin();
1270 Если (!This.IsValid())
1272   Завершает вызов без значения
1275 Объявляет — TSharedPtr<FCaptureFrame> NextPending = This->FrameManager->PeekNextPending<FCaptureFrame>();
1276 Если (NextPending && CapturingFrame)
1278   Вызывает ensure(NextPending->FrameId != CapturingFrame->FrameId)
1283 Объявляет — FRDGBuilder GraphBuilder(RHICmdList);
1285 Объявляет — FTextureRHIRef SourceTexture = CaptureSource_RT->GetSourceTextureForInput_RenderThread();
1287 Объявляет — FCaptureFrameArgs CaptureArgs{ GraphBuilder };
1288 Записывает в CaptureArgs.MediaCapture значение This.Get()
1289 Записывает в CaptureArgs.DesiredSize значение InDesiredSize
1290 Записывает в CaptureArgs.ResourceToCapture значение MoveTemp(SourceTexture)
1292 Вызывает This->ProcessCapture_RenderThread(CapturingFrame, CaptureArgs)
1293 Вызывает UE_LOGF(LogMediaIOCore, Verbose, "[%ls] - Captured frame %d", *This->MediaOutputName, CapturingFrame ? CapturingFrame->FrameId : -1)
1295 Вызывает GraphBuilder.Execute()
1298 Если (!This->UseExperimentalScheduling())
1301   Вызывает UE_LOGF(LogMediaIOCore, Verbose, "[%ls] - Processing pending frame %d", *This->MediaOutputName, NextPending ? NextPending->FrameId : -1)
1302   Если (NextPending)
1304     Вызывает This->ProcessReadyFrame_RenderThread(RHICmdList, This.Get(), NextPending)
1309 Операция — --This->WaitingForRenderCommandExecutionCounter
```

<a id="sym-456146"></a>

## UMediaCapture::HasFinishedProcessing

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCapture.cpp, строка 1321 · function

```
bool UMediaCapture::HasFinishedProcessing() const
```

AST · строки 1321–1326

```
1323 Возвращает WaitingForRenderCommandExecutionCounter.load() == 0 || GetState() == EMediaCaptureState::Error || GetState() == EMediaCaptureState::Stopped
```

<a id="sym-456147"></a>

## UMediaCapture::SetValidSourceGPUMask

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCapture.cpp, строка 1328 · function

```
void UMediaCapture::SetValidSourceGPUMask(FRHIGPUMask GPUMask)
```

Выполняет присваивание ValidSourceGPUMask из GPUMask. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1328–1331

```
1330 Записывает в ValidSourceGPUMask значение GPUMask
```

<a id="sym-456148"></a>

## UMediaCapture::InitializeOutputResources

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCapture.cpp, строка 1333 · function

```
void UMediaCapture::InitializeOutputResources(int32 InNumberOfBuffers)
```

AST · строки 1333–1410

```
1335 Объявляет — using namespace UE::MediaCaptureData;
1337 Если (DesiredOutputSize.X <= 0 || DesiredOutputSize.Y <= 0)
1339   Вызывает UE_LOGF(LogMediaIOCore, Error, "Can't start the capture. The size requested is negative or zero.")
1340   Вызывает SetState(EMediaCaptureState::Error)
1341   Завершает вызов без значения
1345 Записывает в FrameManager значение MakePimpl<FFrameManager>()
1347 Записывает в bPendingOutputResourcesInitialized значение true
1348 Записывает в bSyncHandlersInitialized значение false
1349 Записывает в NumberOfCaptureFrame значение InNumberOfBuffers
1351 Объявляет — TWeakObjectPtr<UMediaCapture> WeakThis = this;
1352 Вызывает ENQUEUE_RENDER_COMMAND(MediaOutputCaptureFrameCreateResources)( [WeakThis](FRHICommandListImmediate& RHICmdList) { TStrongObjectPtr<UMediaCapture> This = WeakThis.Pin(); if (!This.IsValid()) { return; } for (int32 Index = 0; Index < This->NumberOfCaptureFrame; ++Index) { if (This->DesiredOutputResourceType == EMediaCaptureResourceType::Texture) { TSharedPtr<FTextureCaptureFrame> NewFrame = MakeShared<FTextureCaptureFrame>(Index); // Only create CPU readback resource when we are using the CPU callback if (!This->bShouldCaptureRHIResource) { NewFrame->ReadbackTexture = MakeUnique<FRHIGPUTextureReadback>(*FString::Printf(TEXT("MediaCaptureTextureReadback_%d"), Index)); } if (This->GetDesiredCaptureOptions().bAutostopOnCapture || !CVarMediaIOPrerollFrames.GetValueOnRenderThread()) { // Don't preroll if capturing a set number of frames since we discard the first frames.
						NewFrame->bPrerollFrame = false;
					}

					This->FrameManager->AddFrame(MoveTemp(NewFrame));
				}
				else
				{
					TSharedPtr<FBufferCaptureFrame> NewFrame = MakeShared<FBufferCaptureFrame>(Index);
					
					if (This->DesiredOutputBufferDescription.NumElements > 0)
					{
						// Only create CPU readback resource when we are using the CPU callback
						if (!This->bShouldCaptureRHIResource)
						{
							NewFrame->ReadbackBuffer = MakeUnique<FRHIGPUBufferReadback>(*FString::Printf(TEXT("MediaCaptureBufferReadback_%d"), Index));
						}

						if (This->GetDesiredCaptureOptions().bAutostopOnCapture)
						{
							// Don't preroll if capturing a set number of frames since we discard the first frames. NewFrame->bPrerollFrame = false; } This->FrameManager->AddFrame(MoveTemp(NewFrame)); } else { UE_LOGF(LogMediaIOCore, Error, "Can't start the capture. Trying to allocate buffer resource but number of elements to allocate was 0."); This->SetState(EMediaCaptureState::Error); } } } This->bPendingOutputResourcesInitialized = false; })
```

<a id="sym-456149"></a>

## UMediaCapture::InitializeOutputResources::__anonfadb30790902

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCapture.cpp, строка 1354 · function

```
UMediaCapture::InitializeOutputResources::__anonfadb30790902(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 1354–1409

```
1353 Захват лямбды — [WeakThis]
1355 Объявляет — TStrongObjectPtr<UMediaCapture> This = WeakThis.Pin();
1356 Если (!This.IsValid())
1358   Завершает вызов без значения
1361 Цикл — for (int32 Index = 0; Index < This->NumberOfCaptureFrame; ++Index)
1363   Если (This->DesiredOutputResourceType == EMediaCaptureResourceType::Texture)
1365     Объявляет — TSharedPtr<FTextureCaptureFrame> NewFrame = MakeShared<FTextureCaptureFrame>(Index);
1368     Если (!This->bShouldCaptureRHIResource)
1370       Записывает в NewFrame->ReadbackTexture значение MakeUnique<FRHIGPUTextureReadback>(*FString::Printf(TEXT("MediaCaptureTextureReadback_%d"), Index))
1373     Если (This->GetDesiredCaptureOptions().bAutostopOnCapture || !CVarMediaIOPrerollFrames.GetValueOnRenderThread())
1376       Записывает в NewFrame->bPrerollFrame значение false
1379     Вызывает This->FrameManager->AddFrame(MoveTemp(NewFrame))
1381   Иначе
1383     Объявляет — TSharedPtr<FBufferCaptureFrame> NewFrame = MakeShared<FBufferCaptureFrame>(Index);
1385     Если (This->DesiredOutputBufferDescription.NumElements > 0)
1388       Если (!This->bShouldCaptureRHIResource)
1390         Записывает в NewFrame->ReadbackBuffer значение MakeUnique<FRHIGPUBufferReadback>(*FString::Printf(TEXT("MediaCaptureBufferReadback_%d"), Index))
1393       Если (This->GetDesiredCaptureOptions().bAutostopOnCapture)
1396         Записывает в NewFrame->bPrerollFrame значение false
1399       Вызывает This->FrameManager->AddFrame(MoveTemp(NewFrame))
1401     Иначе
1403       Вызывает UE_LOGF(LogMediaIOCore, Error, "Can't start the capture. Trying to allocate buffer resource but number of elements to allocate was 0.")
1404       Вызывает This->SetState(EMediaCaptureState::Error)
1408 Записывает в This->bPendingOutputResourcesInitialized значение false
```

<a id="sym-456150"></a>

## UMediaCapture::InitializeSyncHandlers_RenderThread

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCapture.cpp, строка 1412 · function

```
void UMediaCapture::InitializeSyncHandlers_RenderThread()
```

AST · строки 1412–1426

```
1414 Вызывает SyncHandlers.Reset(NumberOfCaptureFrame)
1415 Цикл — for (int32 Index = 0; Index < NumberOfCaptureFrame; ++Index)
1417   Объявляет — TSharedPtr<FMediaCaptureSyncData> SyncData = MakeShared<FMediaCaptureSyncData>();
1418   Если (!ShouldCaptureRHIResource())
1420     Записывает в SyncData->RHIFence значение RHICreateGPUFence(*FString::Printf(TEXT("MediaCaptureSync_%02d"), Index))
1422   Вызывает SyncHandlers.Add(MoveTemp(SyncData))
1425 Записывает в bSyncHandlersInitialized значение true
```

<a id="sym-456151"></a>

## UMediaCapture::InitializeCaptureFrame

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCapture.cpp, строка 1428 · function

```
void UMediaCapture::InitializeCaptureFrame(const TSharedPtr<UE::MediaCaptureData::FCaptureFrame> & CaptureFrame)
```

AST · строки 1428–1438

```
1430 Если (CaptureFrame)
1432   Записывает в CaptureFrame->CaptureBaseData.SourceFrameTimecode значение FApp::GetTimecode()
1433   Записывает в CaptureFrame->CaptureBaseData.SourceFrameTimecodeFramerate значение FApp::GetTimecodeFrameRate()
1434   Записывает в CaptureFrame->CaptureBaseData.SourceFrameNumberRenderThread значение GFrameCounter
1435   Записывает в CaptureFrame->CaptureBaseData.SourceFrameNumber значение ++CaptureRequestCount
1436   Записывает в CaptureFrame->UserData значение GetCaptureFrameUserData_GameThread()
```

<a id="sym-456152"></a>

## UMediaCapture::GetAvailableSyncHandler

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCapture.cpp, строка 1440 · function

```
TSharedPtr<UMediaCapture::FMediaCaptureSyncData> UMediaCapture::GetAvailableSyncHandler() const
```

AST · строки 1440–1458

```
1442 Объявляет — const auto FindAvailableHandlerFunc = [](const TSharedPtr<FMediaCaptureSyncData>& Item) { if (Item->bIsBusy == false) { return true; } return false; };
1452 Если (const TSharedPtr<FMediaCaptureSyncData>* FoundItem = SyncHandlers.FindByPredicate(FindAvailableHandlerFunc))
1454   Возвращает *FoundItem
1457 Возвращает nullptr
```

<a id="sym-456153"></a>

## UMediaCapture::GetAvailableSyncHandler::__anonfadb30790a02

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCapture.cpp, строка 1443 · function

```
UMediaCapture::GetAvailableSyncHandler::__anonfadb30790a02(const TSharedPtr<FMediaCaptureSyncData>& Item)
```

Лямбда AST · строки 1443–1450

```
1442 Захват лямбды — []
1444 Если (Item->bIsBusy == false)
1446   Возвращает true
1449 Возвращает false
```

<a id="sym-456154"></a>

## UMediaCapture::ValidateMediaOutput

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCapture.cpp, строка 1460 · function

```
bool UMediaCapture::ValidateMediaOutput() const
```

AST · строки 1460–1482

```
1462 Если (MediaOutput == nullptr)
1464   Вызывает UE_LOGF(LogMediaIOCore, Error, "Can not start the capture. The Media Output is invalid.")
1465   Возвращает false
1468 Объявляет — FString FailureReason;
1469 Если (!MediaOutput->Validate(FailureReason))
1471   Вызывает UE_LOGF(LogMediaIOCore, Error, "Can not start the capture. %ls.", *FailureReason)
1472   Возвращает false
1475 Если (DesiredCaptureOptions.bAutostopOnCapture && DesiredCaptureOptions.NumberOfFramesToCapture < 1)
1477   Вызывает UE_LOGF(LogMediaIOCore, Error, "Can not start the capture. Please set the Number Of Frames To Capture when using Autostop On Capture in the Media Capture Options")
1478   Возвращает false
1481 Возвращает true
```

<a id="sym-456155"></a>

## UMediaCapture::CaptureSceneViewportImpl

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCapture.cpp, строка 1484 · function

```
bool UMediaCapture::CaptureSceneViewportImpl(TSharedPtr<FSceneViewport> & InSceneViewport)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1484–1487

```
1486 Возвращает false
```

<a id="sym-456156"></a>

## UMediaCapture::CaptureRenderTargetImpl

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCapture.cpp, строка 1489 · function

```
bool UMediaCapture::CaptureRenderTargetImpl(UTextureRenderTarget2D * InRenderTarget)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1489–1492

```
1491 Возвращает false
```

<a id="sym-456157"></a>

## UMediaCapture::AddFrameInfoForCaptureImmediate

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCapture.cpp, строка 1494 · function

```
void UMediaCapture::AddFrameInfoForCaptureImmediate(const uint64 FrameNumber)
```

AST · строки 1494–1518

```
1498 Объявляет — FQueuedCaptureData CaptureData;
1499 Записывает в CaptureData.BaseData.SourceFrameTimecode значение FApp::GetTimecode()
1500 Записывает в CaptureData.BaseData.SourceFrameTimecodeFramerate значение FApp::GetTimecodeFrameRate()
1501 Записывает в CaptureData.BaseData.SourceFrameNumberRenderThread значение FrameNumber
1502 Записывает в CaptureData.UserData значение GetCaptureFrameUserData_GameThread()
1506 Объявляет — FScopeLock Lock(&CaptureDataQueueCriticalSection);
1510 Если (CaptureDataQueue.Num() > 0 && CaptureDataQueue[0].BaseData.SourceFrameNumberRenderThread >= FrameNumber)
1512   Завершает вызов без значения
1515 Вызывает TRACE_BOOKMARK(TEXT("MediaCapture GT push frame %llu"), FrameNumber)
1516 Вызывает CaptureDataQueue.Insert(MoveTemp(CaptureData), 0)
```

<a id="sym-456158"></a>

## UMediaCapture::OnBeginFrame_GameThread

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCapture.cpp, строка 1520 · function

```
void UMediaCapture::OnBeginFrame_GameThread()
```

AST · строки 1520–1544

```
1522 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MediaCapture::BeginFrame)
1524 Если (ViewExtension && !ViewExtension->IsValid())
1526   Вызывает SetState(EMediaCaptureState::Error)
1529 Если (CaptureSource && !CaptureSource->IsValid())
1531   Вызывает SetState(EMediaCaptureState::Error)
1534 Если (GetState() == EMediaCaptureState::Error)
1536   Вызывает StopCapture(false)
1537   Завершает вызов без значения
1540 Если (CaptureSource->GetCaptureType() == UE::MediaCapture::Private::ECaptureType::Immediate && (GetState() == EMediaCaptureState::Capturing))
1542   Вызывает AddFrameInfoForCaptureImmediate(GFrameCounter)
```

<a id="sym-456159"></a>

## UMediaCapture::OnViewportRendered_GameThread

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCapture.cpp, строка 1546 · function

```
void UMediaCapture::OnViewportRendered_GameThread(FViewport * Viewport)
```

AST · строки 1546–1552

```
1548 Если (CaptureSource.IsValid() && CaptureSource->GetSceneViewport().Get() == Viewport)
1550   Вызывает ProcessCapture_GameThread()
```

<a id="sym-456160"></a>

## UMediaCapture::OnEndFrame_GameThread

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCapture.cpp, строка 1554 · function

```
void UMediaCapture::OnEndFrame_GameThread()
```

AST · строки 1554–1603

```
1556 Объявляет — using namespace UE::MediaCaptureData;
1558 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MediaCaptureEndFrame)
1559 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*FString::Printf(TEXT("MediaCapturePipe: %llu"), GFrameCounter % 10))
1561 Если (bPendingOutputResourcesInitialized)
1563   Вызывает FlushRenderingCommands()
1566 Если (bIsAutoRestartRequired)
1568   Завершает вызов без значения
1571 Если (!MediaOutput)
1573   Завершает вызов без значения
1576 Если (GetState() == EMediaCaptureState::Error)
1578   Вызывает StopCapture(false)
1581 Если (GetState() != EMediaCaptureState::Capturing && GetState() != EMediaCaptureState::StopRequested)
1583   Завершает вызов без значения
1586 Если (DesiredCaptureOptions.bSkipFrameWhenRunningExpensiveTasks && !FSlateThrottleManager::Get().IsAllowingExpensiveTasks())
1588   Завершает вызов без значения
1591 Если (GetState() == EMediaCaptureState::StopRequested && PendingFrameCount.load() <= 0)
1594   Вызывает StopCapture(false)
1595   Завершает вызов без значения
1599 Если (!CaptureSource.IsValid() || !CaptureSource->GetSceneViewport().IsValid())
1601   Вызывает ProcessCapture_GameThread()
```

<a id="sym-456161"></a>

## UMediaCapture::ProcessCapture_RenderThread

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCapture.cpp, строка 1605 · function

```
bool UMediaCapture::ProcessCapture_RenderThread(const TSharedPtr<UE::MediaCaptureData::FCaptureFrame> & CapturingFrame,UE::MediaCaptureData::FCaptureFrameArgs Args)
```

AST · строки 1605–1742

```
1607 Объявляет — using namespace UE::MediaCaptureData;
1609 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UMediaCapture::ProcessCapture_RenderThread)
1611 Объявляет — int FrameNumber = -1;
1612 Если (CapturingFrame)
1614   Записывает в FrameNumber значение CapturingFrame->CaptureBaseData.SourceFrameNumberRenderThread
1617 Вызывает RDG_EVENT_SCOPE_STAT(Args.GraphBuilder, MediaCapture_ProcessCapture, "MediaCapture_ProcessCapture", FrameNumber % 10)
1618 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*FString::Printf(TEXT("Process Capture Render Thread Frame %d"), FrameNumber % 10))
1620 Если (bSimulateError)
1622   Вызывает Args.MediaCapture->SetState(EMediaCaptureState::Error)
1623   Записывает в bSimulateError значение false
1624   Возвращает false
1627 Если (CapturingFrame)
1629   Объявляет — bool bHasCaptureSuceeded = false;
1630   Объявляет — bool bBeforeCaptureSuccess = true;
1632   Если (Args.RDGResourceToCapture || Args.ResourceToCapture)
1635     Если (!Args.RDGResourceToCapture)
1638       Записывает в Args.RDGResourceToCapture значение Args.GraphBuilder.RegisterExternalTexture(CreateRenderTarget(Args.ResourceToCapture, TEXT("MediaCaptureSourceTexture")))
1641     Если (CapturingFrame->bPrerollFrame)
1644       Вызывает check(!GetDesiredCaptureOptions().bAutostopOnCapture)
1647     Если (CapturingFrame->bPrerollFrame || GetDesiredCaptureOptions().bAutostopOnCapture || !CVarMediaIOPrerollFrames.GetValueOnRenderThread())
1649       Вызывает Args.MediaCapture->CaptureRenderPipeline->InitializeResources_RenderThread(CapturingFrame, Args.GraphBuilder, Args.RDGResourceToCapture)
1652     Объявляет — bool bIsReadyToStartOutput = Args.MediaCapture->IsReadyToOutput();
1654     Если (!CapturingFrame->bPrerollFrame && !bIsReadyToStartOutput && !bLoggedOutputNotReady)
1656       Записывает в bLoggedOutputNotReady значение true
1657       Вызывает UE_LOGF(LogMediaIOCore, Display, "Skipping frame since capture implementation is not ready to output yet.")
1660     Если (!CapturingFrame->bPrerollFrame && bIsReadyToStartOutput)
1662       Вызывает UE_LOGF(LogMediaIOCore, Verbose, "Capturing %ls frame (%d)", FApp::GetTimecode().Frames % 2 == 0 ? TEXT("Even") : TEXT("Odd"), FApp::GetTimecode().Frames)
1664       Если (Args.MediaCapture->ShouldCaptureThisFrame(CapturingFrame->CaptureBaseData))
1667         Если (DesiredOutputResourceType == EMediaCaptureResourceType::Texture)
1669           Если (ensure(CapturingFrame->IsTextureResource()))
1671             Вызывает Args.MediaCapture->BeforeFrameCaptured_RenderingThread(CapturingFrame->CaptureBaseData, CapturingFrame->UserData, CapturingFrame->GetTextureResource())
1673           Иначе
1675             Записывает в bBeforeCaptureSuccess значение false
1676             Вызывает UE_LOGF(LogMediaIOCore, Error, "The capture will stop for '%ls'. Capture frame was expected to use Texture resource but wasn't.", *Args.MediaCapture->MediaOutputName)
1679         Иначе
1681           Если (ensure(CapturingFrame->IsBufferResource()))
1683             Вызывает Args.MediaCapture->BeforeFrameCaptured_RenderingThread(CapturingFrame->CaptureBaseData, CapturingFrame->UserData, CapturingFrame->GetBufferResource())
1685           Иначе
1687             Записывает в bBeforeCaptureSuccess значение false
1688             Вызывает UE_LOGF(LogMediaIOCore, Error, "The capture will stop for '%ls'. Capture frame was expected to use Buffer resource but wasn't.", *Args.MediaCapture->MediaOutputName)
1692         Если (bBeforeCaptureSuccess)
1694           Записывает в bHasCaptureSuceeded значение UE::MediaCaptureData::FMediaCaptureHelper::CaptureFrame(Args, CapturingFrame)
1697       Иначе
1700         Записывает в bHasCaptureSuceeded значение true
1701         Вызывает FrameManager->MarkAvailable(*CapturingFrame)
1703         Вызывает UE_LOGF(LogMediaIOCore, Verbose, "=============================================================== Skipping frame %d", FApp::GetTimecode().Frames)
1706     Иначе
1708       Записывает в bHasCaptureSuceeded значение true
1709       Записывает в CapturingFrame->bPrerollFrame значение false
1710       Вызывает FrameManager->MarkAvailable(*CapturingFrame)
1713   Иначе
1715     Вызывает UE_LOGF(LogMediaIOCore, Error, "The capture will stop for '%ls'. No texture was acquired for the capture.", *Args.MediaCapture->MediaOutputName)
1718   Если (bHasCaptureSuceeded == false)
1720     Если (Args.MediaCapture->bIsAutoRestartRequired)
1722       Объявляет — TWeakObjectPtr<UMediaCapture> Self = this;
1723       Вызывает AsyncTask(ENamedThreads::GameThread, [Self] { TStrongObjectPtr<UMediaCapture> MediaCapture = Self.Pin(); if (UObjectInitialized() && MediaCapture.IsValid()) { MediaCapture->RestartCapture(); } })
1732     Иначе
1734       Вызывает Args.MediaCapture->SetState(EMediaCaptureState::Error)
1738   Возвращает bHasCaptureSuceeded
1741 Возвращает false
```

<a id="sym-456162"></a>

## UMediaCapture::ProcessCapture_RenderThread::__anonfadb30790b02

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCapture.cpp, строка 1724 · function

```
UMediaCapture::ProcessCapture_RenderThread::__anonfadb30790b02
```

Лямбда AST · строки 1724–1730

```
1723 Захват лямбды — [Self]
1725 Объявляет — TStrongObjectPtr<UMediaCapture> MediaCapture = Self.Pin();
1726 Если (UObjectInitialized() && MediaCapture.IsValid())
1728   Вызывает MediaCapture->RestartCapture()
```

<a id="sym-456163"></a>

## UMediaCapture::ProcessReadyFrame_RenderThread

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCapture.cpp, строка 1744 · function

```
bool UMediaCapture::ProcessReadyFrame_RenderThread(FRHICommandListImmediate & RHICmdList,UMediaCapture * InMediaCapture,const TSharedPtr<UE::MediaCaptureData::FCaptureFrame> & ReadyFrame)
```

AST с фрагментами · строки 1744–1834

```
1746 Объявляет — using namespace UE::MediaCaptureData;
1747 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UMediaCapture::ProcessReadyFrame_RenderThread)
1749 Объявляет — bool bWasFrameProcessed = true;
1750 Если (InMediaCapture->GetState() != EMediaCaptureState::Error)
1752   Если (ReadyFrame->bReadbackRequested)
1754     Объявляет — FRHIGPUMask GPUMask;
1755     Ветка препроцессора — #if WITH_MGPU
1756       Записывает в GPUMask значение RHICmdList.GetGPUMask()
1759       Если (!GPUMask.HasSingleIndex())
1761         Записывает в GPUMask значение FRHIGPUMask::FromIndex(GPUMask.GetFirstIndex())
1764       Вызывает SCOPED_GPU_MASK(RHICmdList, GPUMask)
1767     Объявляет — void* ColorDataBuffer = nullptr;
1768     Объявляет — int32 RowStride = 0;
1772     Объявляет — const bool bIsReadbackReady = InMediaCapture->DesiredCaptureOptions.OverrunAction == EMediaCaptureOverrunAction::Flush || ReadyFrame->IsReadbackReady(GPUMask) == true;
1773     Если (bIsReadbackReady)
1775       Вызывает SCOPE_CYCLE_COUNTER(STAT_MediaCapture_RenderThread_LockResource)
1776       Записывает в ColorDataBuffer значение ReadyFrame->Lock(RHICmdList, RowStride)
1778     Иначе
1780       Вызывает UE_LOGF(LogMediaIOCore, VeryVerbose, "[%ls] - Readback %d not ready. Skipping.", *InMediaCapture->MediaOutputName, ReadyFrame->FrameId)
1781       Записывает в bWasFrameProcessed значение false
1784     Если (ColorDataBuffer)
1787       Вызывает SCOPE_CYCLE_COUNTER(STAT_MediaCapture_RenderThread_RHI_CaptureCallback)
1788       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*FString::Printf(TEXT("MediaCapture Output Frame %lld"), ReadyFrame->CaptureBaseData.SourceFrameNumberRenderThread % 10))
1792       Вызывает InMediaCapture->OnFrameCaptured_RenderingThread(ReadyFrame->CaptureBaseData, ReadyFrame->UserData, ColorDataBuffer, InMediaCapture->DesiredOutputSize.X, InMediaCapture->DesiredOutputSize.Y, RowStride)
1795       Вызывает ReadyFrame->Unlock()
1798     Если (bIsReadbackReady)
1800       Вызывает UE_LOGF(LogMediaIOCore, Verbose, "[%ls - %ls] - Completed pending frame %d.", *InMediaCapture->MediaOutputName, *FThreadManager::GetThreadName(FPlatformTLS::GetCurrentThreadId()), ReadyFrame->FrameId)
1801       Записывает в ReadyFrame->bReadbackRequested значение false
1802       Операция — --PendingFrameCount
1803       Вызывает InMediaCapture->FrameManager->CompleteNextPending(*ReadyFrame)
1806   Иначе
1806     Если (InMediaCapture->bShouldCaptureRHIResource && ReadyFrame->bDoingGPUCopy)
1808       Если (ReadyFrame->IsTextureResource())
1811         Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UMediaCapture::UnlockDMATexture_RenderThread)
1812         Вызывает UnlockDMATexture_RenderThread(ReadyFrame->GetTextureResource())
1815         Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UMediaCapture::RHIResourceCaptured)
1816         Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*FString::Printf(TEXT("MediaCapture Output Frame %lld"), ReadyFrame->CaptureBaseData.SourceFrameNumberRenderThread % 10))
1817         Вызывает SCOPE_CYCLE_COUNTER(STAT_MediaCapture_RenderThread_CaptureCallback)
1818         Вызывает InMediaCapture->OnRHIResourceCaptured_RenderingThread(RHICmdList, ReadyFrame->CaptureBaseData, ReadyFrame->UserData, ReadyFrame->GetTextureResource())
1820       Иначе
1822         Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UMediaCapture::RHIResourceCaptured)
1823         Вызывает InMediaCapture->OnRHIResourceCaptured_RenderingThread(RHICmdList, ReadyFrame->CaptureBaseData, ReadyFrame->UserData, ReadyFrame->GetBufferResource())
1826       Вызывает UE_LOGF(LogMediaIOCore, Verbose, "[%ls - %ls] - Completed pending frame %d.", *InMediaCapture->MediaOutputName, *FThreadManager::GetThreadName(FPlatformTLS::GetCurrentThreadId()), ReadyFrame->FrameId)
1827       Записывает в ReadyFrame->bDoingGPUCopy значение false
1828       Вызывает InMediaCapture->FrameManager->CompleteNextPending(*ReadyFrame)
1829       Операция — --PendingFrameCount
1833 Возвращает bWasFrameProcessed
```

<a id="sym-456164"></a>

## UMediaCapture::PrintFrameState

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCapture.cpp, строка 1836 · function

```
void UMediaCapture::PrintFrameState()
```

AST · строки 1836–1839

```
1838 Вызывает UE_LOGF(LogMediaIOCore, VeryVerbose, "%ls", *FrameManager->GetFramesState())
```

<a id="sym-456165"></a>

## UMediaCapture::GetBytesPerPixel

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCapture.cpp, строка 1841 · function

```
int32 UMediaCapture::GetBytesPerPixel(EPixelFormat InPixelFormat)
```

AST · строки 1841–1908

```
1844 Выбор ветви — switch (InPixelFormat)
1847   Ветка PF_A8
1848   Ветка PF_R8_UINT
1849   Ветка PF_R8_SINT
1850   Ветка PF_G8
1852     Возвращает 1
1854   Ветка PF_R16_UINT
1855   Ветка PF_R16_SINT
1856   Ветка PF_R5G6B5_UNORM
1857   Ветка PF_R8G8
1858   Ветка PF_R16F
1859   Ветка PF_R16F_FILTER
1860   Ветка PF_V8U8
1861   Ветка PF_R8G8_UINT
1862   Ветка PF_B5G5R5A1_UNORM
1864     Возвращает 2
1866   Ветка PF_R32_UINT
1867   Ветка PF_R32_SINT
1868   Ветка PF_R8G8B8A8
1869   Ветка PF_A8R8G8B8
1870   Ветка PF_FloatR11G11B10
1871   Ветка PF_A2B10G10R10
1872   Ветка PF_G16R16
1873   Ветка PF_G16R16F
1874   Ветка PF_G16R16F_FILTER
1875   Ветка PF_R32_FLOAT
1876   Ветка PF_R16G16_UINT
1877   Ветка PF_R8G8B8A8_UINT
1878   Ветка PF_R8G8B8A8_SNORM
1879   Ветка PF_B8G8R8A8
1880   Ветка PF_G16R16_SNORM
1881   Ветка PF_FloatRGB
1883     Возвращает 4
1885   Ветка PF_R16G16B16A16_UINT
1886   Ветка PF_R16G16B16A16_SINT
1887   Ветка PF_A16B16G16R16
1888   Ветка PF_G32R32F
1889   Ветка PF_R16G16B16A16_UNORM
1890   Ветка PF_R16G16B16A16_SNORM
1891   Ветка PF_R32G32_UINT
1892   Ветка PF_R64_UINT
1893   Ветка PF_FloatRGBA
1895     Возвращает 8
1897   Ветка PF_A32B32G32R32F
1898   Ветка PF_R32G32B32A32_UINT
1900     Возвращает 16
1902   Ветка default
1904     Вызывает ensureMsgf(false, TEXT("MediaCapture - Pixel format (%d) not handled. Invalid bytes per pixel returned."), InPixelFormat)
1905     Возвращает 0
```

<a id="sym-456166"></a>

## UMediaCapture::PostCaptureCleanup

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCapture.cpp, строка 1910 · function

```
void UMediaCapture::PostCaptureCleanup()
```

AST · строки 1910–1938

```
1913 Вызывает PostCaptureCleanupImpl()
1915 Вызывает SetCaptureAudioDevice(FAudioDeviceHandle())
1917 Если (CaptureSource)
1919   Вызывает CaptureSource->RestoreShowFlags()
1920   Объявляет — constexpr bool bFlushRenderingCommands = false;
1921   Вызывает CaptureSource->ResetSourceBufferSize(bFlushRenderingCommands)
1922   Вызывает CaptureSource.Reset()
1925 Записывает в DesiredSize значение FIntPoint(1280, 720)
1926 Записывает в DesiredPixelFormat значение EPixelFormat::PF_A2B10G10R10
1927 Записывает в DesiredOutputSize значение FIntPoint(1280, 720)
1928 Записывает в DesiredOutputPixelFormat значение EPixelFormat::PF_A2B10G10R10
1929 Записывает в DesiredCaptureOptions значение FMediaCaptureOptions()
1930 Записывает в ConversionOperation значение EMediaCaptureConversionOperation::NONE
1931 Вызывает SyncPointWatcher.Reset()
1932 Вызывает ViewExtension.Reset()
1933 Вызывает CaptureRenderPipeline.Reset()
1934 Записывает в bLoggedOutputNotReady значение false
1935 Вызывает MediaOutputName.Reset()
1937 Записывает в bWaitingForStopCapture значение false
```

<a id="sym-456167"></a>

## MediaCaptureDetails::FindSceneViewportAndLevel

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCapture.cpp, строка 1944 · function

```
bool MediaCaptureDetails::FindSceneViewportAndLevel(TSharedPtr<FSceneViewport> & OutSceneViewport)
```

AST с фрагментами · строки 1944–1989

```
1946 Ветка препроцессора — #if WITH_EDITOR
1947   Если (GIsEditor)
1949     Перебор — for (const FWorldContext& Context : GEngine->GetWorldContexts())
1951       Если (Context.WorldType == EWorldType::PIE)
1953         Объявляет — UEditorEngine* EditorEngine = CastChecked<UEditorEngine>(GEngine);
1954         Объявляет — FSlatePlayInEditorInfo& Info = EditorEngine->SlatePlayInEditorMap.FindChecked(Context.ContextHandle);
1957         Если (TSharedPtr<IAssetViewport> DestinationLevelViewport = Info.DestinationSlateViewport.Pin())
1959           Записывает в OutSceneViewport значение DestinationLevelViewport->GetSharedActiveViewport()
1960           Выходит из ближайшего цикла или switch — break;
1962         Иначе
1962           Если (Info.SlatePlayInEditorWindowViewport.IsValid())
1964             Записывает в OutSceneViewport значение Info.SlatePlayInEditorWindowViewport
1965             Выходит из ближайшего цикла или switch — break;
1968       Иначе
1968         Если (Context.WorldType == EWorldType::Editor)
1970           Если (FLevelEditorModule* LevelEditorModule = FModuleManager::GetModulePtr<FLevelEditorModule>(LevelEditorName))
1972             Объявляет — TSharedPtr<IAssetViewport> ActiveLevelViewport = LevelEditorModule->GetFirstActiveViewport();
1973             Если (ActiveLevelViewport.IsValid())
1975               Записывает в OutSceneViewport значение ActiveLevelViewport->GetSharedActiveViewport()
1981   Фрагмент с неоднозначным синтаксисом — else
1984 Объявляет — UGameEngine* GameEngine = CastChecked<UGameEngine>(GEngine);
1985 Записывает в OutSceneViewport значение GameEngine->SceneViewport
1988 Возвращает (OutSceneViewport.IsValid())
```

<a id="sym-456168"></a>

## MediaCaptureDetails::ValidateIsCapturing

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCapture.cpp, строка 1991 · function

```
bool MediaCaptureDetails::ValidateIsCapturing(const UMediaCapture * CaptureToBeValidated)
```

AST с фрагментами · строки 1991–2001

```
1993 Если (CaptureToBeValidated->GetState() != EMediaCaptureState::Capturing && CaptureToBeValidated->GetState() != EMediaCaptureState::Preparing)
1995   Операция — UE_LOG
```

<a id="sym-456169"></a>

## MediaCaptureDetails::ShowSlateNotification

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCapture.cpp, строка 2003 · function

```
void MediaCaptureDetails::ShowSlateNotification()
```

AST · строки 2003–2022

```
2005 Ветка препроцессора — #if WITH_EDITOR
2006   Если (GIsEditor)
2008     Объявляет — static double PreviousWarningTime = 0.0;
2009     Объявляет — const double TimeNow = FPlatformTime::Seconds();
2010     Объявляет — const double TimeBetweenWarningsInSeconds = 3.0f;
2012     Если (TimeNow - PreviousWarningTime > TimeBetweenWarningsInSeconds)
2014       Объявляет — FNotificationInfo NotificationInfo(LOCTEXT("MediaCaptureFailedError", "The media failed to capture. Check Output Log for details!"));
2015       Записывает в NotificationInfo.ExpireDuration значение 2.0f
2016       Вызывает FSlateNotificationManager::Get().AddNotification(NotificationInfo)
2018       Записывает в PreviousWarningTime значение TimeNow
```

<a id="sym-456170"></a>

## DECLARE_GPU_STAT

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureHelper.cpp, строка 14 · prototype

```
DECLARE_GPU_STAT(MediaCapture_CaptureFrame)
```

[Одноимённые определения макроса](macros.md#macro-318)

<a id="sym-456171"></a>

## DECLARE_GPU_STAT

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureHelper.cpp, строка 15 · prototype

```
DECLARE_GPU_STAT(MediaCapture_SyncPoint)
```

[Одноимённые определения макроса](macros.md#macro-318)

<a id="sym-456172"></a>

## DECLARE_GPU_STAT

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureHelper.cpp, строка 16 · prototype

```
DECLARE_GPU_STAT(MediaCapture_CustomCapture)
```

[Одноимённые определения макроса](macros.md#macro-318)

<a id="sym-456173"></a>

## DECLARE_GPU_STAT

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureHelper.cpp, строка 17 · prototype

```
DECLARE_GPU_STAT(MediaCapture_Readback)
```

[Одноимённые определения макроса](macros.md#macro-318)

<a id="sym-456174"></a>

## UE::MediaCaptureData::FMediaCaptureHelper::AreInputsValid

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureHelper.cpp, строка 26 · function

```
bool UE::MediaCaptureData::FMediaCaptureHelper::AreInputsValid(const UE::MediaCaptureData::FCaptureFrameArgs & Args)
```

AST · строки 26–126

```
30 Если (Args.MediaCapture->GetDesiredPixelFormat() != Args.GetFormat())
32   Объявляет — const bool bIsCompressedFormat = IsDXTCBlockCompressedTextureFormat(Args.GetFormat());
33   Если (!bIsCompressedFormat && (!UMediaCapture::GetSupportedRgbaSwizzleFormats().Contains(Args.GetFormat()) || !Args.MediaCapture->DesiredCaptureOptions.bConvertToDesiredPixelFormat))
35     Вызывает UE_LOGF(LogMediaIOCore, Error, "The capture will stop for '%ls'. The Source pixel format doesn't match with the user requested pixel format. %lsRequested: %ls Source: %ls" , *Args.MediaCapture->MediaOutputName , (UMediaCapture::GetSupportedRgbaSwizzleFormats().Contains(Args.GetFormat()) && !Args.MediaCapture->DesiredCaptureOptions.bConvertToDesiredPixelFormat) ? TEXT("Please enable \"Convert To Desired Pixel Format\" option in Media Capture settings. ") : TEXT("") , GetPixelFormatString(Args.MediaCapture->GetDesiredPixelFormat()) , GetPixelFormatString(Args.GetFormat()))
41     Возвращает false
45 Если (Args.MediaCapture->DesiredCaptureOptions.ResizeMethod == EMediaCaptureResizeMethod::ResizeInCapturePass && Args.MediaCapture->GetConversionOperation() != EMediaCaptureConversionOperation::CUSTOM)
48   Вызывает UE_LOGF(LogMediaIOCore, Error, "The capture will stop for '%ls'. The resize method of ResizeInCapturePass expects GetConversionOperation() to return EMediaCaptureConversionOperation::CUSTOM" , *Args.MediaCapture->MediaOutputName)
51   Возвращает false
54 Если (Args.MediaCapture->DesiredCaptureOptions.ResizeMethod != EMediaCaptureResizeMethod::ResizeInRenderPass && Args.MediaCapture->DesiredCaptureOptions.ResizeMethod != EMediaCaptureResizeMethod::ResizeInCapturePass)
57   Объявляет — bool bFoundSizeMismatch = false;
58   Объявляет — FIntPoint RequestSize = FIntPoint::ZeroValue;
60   Если (Args.MediaCapture->DesiredCaptureOptions.Crop == EMediaCaptureCroppingType::None)
62     Если (Args.SourceViewRect.Area() != 0)
64       Если (Args.DesiredSize.X != Args.SourceViewRect.Width() || Args.DesiredSize.Y != Args.SourceViewRect.Height())
66         Записывает в RequestSize значение { Args.SourceViewRect.Width(), Args.SourceViewRect.Height() }
67         Записывает в bFoundSizeMismatch значение true
69       Иначе
72         Записывает в Args.MediaCapture->DesiredCaptureOptions.Crop значение EMediaCaptureCroppingType::Custom
73         Записывает в Args.MediaCapture->DesiredCaptureOptions.CustomCapturePoint значение Args.SourceViewRect.Min
76     Иначе
76       Если ((Args.DesiredSize.X != Args.GetSizeX() || Args.DesiredSize.Y != Args.GetSizeY()))
78         Записывает в RequestSize значение { Args.DesiredSize }
79         Записывает в bFoundSizeMismatch значение true
82   Иначе
84     Объявляет — FIntPoint StartCapturePoint = FIntPoint::ZeroValue;
85     Если (Args.MediaCapture->DesiredCaptureOptions.Crop == EMediaCaptureCroppingType::Custom)
87       Записывает в StartCapturePoint значение Args.MediaCapture->DesiredCaptureOptions.CustomCapturePoint
90     Если ((Args.DesiredSize.X + StartCapturePoint.X) > Args.GetSizeX() || (Args.DesiredSize.Y + StartCapturePoint.Y) > Args.GetSizeY())
92       Записывает в RequestSize значение { Args.DesiredSize }
93       Записывает в bFoundSizeMismatch значение true
97   Если (bFoundSizeMismatch)
99     Если (Args.MediaCapture->SupportsAutoRestart() && Args.MediaCapture->bUseRequestedTargetSize && Args.MediaCapture->DesiredCaptureOptions.bAutoRestartOnSourceSizeChange)
103       Записывает в Args.MediaCapture->bIsAutoRestartRequired значение true
105       Вызывает UE_LOGF(LogMediaIOCore, Log, "The capture will auto restart for '%ls'. The Source size doesn't match with the user requested size. Requested: %d,%d  Source: %d,%d" , *Args.MediaCapture->MediaOutputName , RequestSize.X, RequestSize.Y , Args.GetSizeX(), Args.GetSizeY())
110       Возвращает false
112     Иначе
114       Вызывает UE_LOGF(LogMediaIOCore, Error, "The capture will stop for '%ls'. The Source size doesn't match with the user requested size. Requested: %d,%d  Source: %d,%d" , *Args.MediaCapture->MediaOutputName , RequestSize.X, RequestSize.Y , Args.GetSizeX(), Args.GetSizeY())
119       Возвращает false
125 Возвращает true
```

<a id="sym-456175"></a>

## UE::MediaCaptureData::FMediaCaptureHelper::CaptureFrame

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureHelper.cpp, строка 128 · function

```
bool UE::MediaCaptureData::FMediaCaptureHelper::CaptureFrame(const UE::MediaCaptureData::FCaptureFrameArgs & Args,TSharedPtr<UE::MediaCaptureData::FCaptureFrame> CapturingFrame)
```

AST · строки 128–198

```
130 Вызывает RDG_EVENT_SCOPE_STAT(Args.GraphBuilder, MediaCapture_CaptureFrame, "MediaCapture_CaptureFrame")
132 Если (!Args.HasValidResource())
134   Вызывает UE_LOGF(LogMediaIOCore, Error, "Can't grab the Texture to capture for '%ls'.", *Args.MediaCapture->MediaOutputName)
135   Возвращает false
139 Если (!AreInputsValid(Args))
141   Возвращает false
144 Если (CapturingFrame->IsTextureResource())
146   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UMediaCapture::LockDMATexture_RenderThread)
147   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*FString::Printf(TEXT("LockDmaTexture Output Frame %lld"), CapturingFrame->CaptureBaseData.SourceFrameNumberRenderThread % 10))
148   Вызывает Args.MediaCapture->LockDMATexture_RenderThread(CapturingFrame->GetTextureResource())
152 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UMediaCapture::FrameCapture)
153 Вызывает SCOPE_CYCLE_COUNTER(STAT_MediaCaptureHelper_RenderThread_FrameCapture)
155 Объявляет — FRDGTextureRef SourceRGBTexture = Args.RDGResourceToCapture;
157 Объявляет — FRDGViewableResource* FinalPassOutputResource = CapturingFrame->RenderPassResources.GetFinalRDGResource(Args.GraphBuilder);
160 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UMediaCapture::GraphSetup)
161 Вызывает SCOPED_DRAW_EVENTF(Args.GraphBuilder.RHICmdList, MediaCapture, TEXT("MediaCapture"))
163 Вызывает Args.MediaCapture->CaptureRenderPipeline->ExecutePasses_RenderThread(Args, CapturingFrame, Args.GraphBuilder, SourceRGBTexture)
166 Если (Args.MediaCapture->bShouldCaptureRHIResource == false)
168   Вызывает RDG_EVENT_SCOPE_STAT(Args.GraphBuilder, MediaCapture_Readback, "MediaCapture_Readback")
169   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UMediaCapture::EnqueueReadback)
171   Вызывает CapturingFrame->EnqueueCopy(Args.GraphBuilder, FinalPassOutputResource, Args.MediaCapture->UseAnyThreadCapture())
172   Записывает в CapturingFrame->bReadbackRequested значение true
174 Иначе
176   Записывает в CapturingFrame->bDoingGPUCopy значение true
179 Вызывает Args.MediaCapture->FrameManager->MarkPending(*CapturingFrame)
180 Операция — ++Args.MediaCapture->PendingFrameCount
182 Если (Args.MediaCapture->UseExperimentalScheduling())
184   Вызывает RDG_EVENT_SCOPE_STAT(Args.GraphBuilder, MediaCapture_SyncPoint, "MediaCapture_SyncPoint")
186   Если (CapturingFrame->IsTextureResource())
188     Вызывает AddSyncPointPass<FTextureCaptureFrame>(Args.GraphBuilder, Args.MediaCapture, CapturingFrame, FinalPassOutputResource)
190   Иначе
192     Вызывает AddSyncPointPass<FBufferCaptureFrame>(Args.GraphBuilder, Args.MediaCapture, CapturingFrame, FinalPassOutputResource)
197 Возвращает true
```

<a id="sym-456176"></a>

## UE::MediaCaptureData::FMediaCaptureHelper::ExecuteSyncPointPass

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureHelper.cpp, строка 200 · function

```
void UE::MediaCaptureData::FMediaCaptureHelper::ExecuteSyncPointPass(FRHICommandListImmediate & RHICmdList,UMediaCapture * MediaCapture,TSharedPtr<UE::MediaCaptureData::FCaptureFrame> CapturingFrame)
```

AST · строки 200–237

```
202 Если (CapturingFrame && CapturingFrame->bMediaCaptureActive)
204   Если (MediaCapture->ShouldCaptureRHIResource())
206     Вызывает MediaCapture->UnlockDMATexture_RenderThread(CapturingFrame->GetTextureResource())
208     Объявляет — UE::MediaCaptureData::FPendingCaptureData NewCaptureData;
209     Записывает в NewCaptureData.CapturingFrame значение CapturingFrame
210     Вызывает MediaCapture->SyncPointWatcher->QueuePendingCapture(MoveTemp(NewCaptureData))
212   Иначе
215     Объявляет — TSharedPtr<UMediaCapture::FMediaCaptureSyncData> SyncDataPtr = MediaCapture->GetAvailableSyncHandler();
216     Если (ensure(SyncDataPtr))
219       Вызывает RHICmdList.WriteGPUFence(SyncDataPtr->RHIFence)
220       Записывает в SyncDataPtr->bIsBusy значение true
224       Объявляет — UE::MediaCaptureData::FPendingCaptureData NewCaptureData;
225       Записывает в NewCaptureData.SyncHandler значение SyncDataPtr
226       Записывает в NewCaptureData.CapturingFrame значение CapturingFrame
227       Вызывает MediaCapture->SyncPointWatcher->QueuePendingCapture(MoveTemp(NewCaptureData))
230     Иначе
232       Вызывает UE_LOGF(LogMediaIOCore, Error, "GetAvailableSyncHandler of MediaCapture '%ls' failed to provide a fence, the captured buffers may not become available anymore.", *MediaCapture->MediaOutputName)
```

<a id="sym-456177"></a>

## UE::MediaCaptureData::FMediaCaptureHelper::OnReadbackComplete

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureHelper.cpp, строка 239 · function

```
void UE::MediaCaptureData::FMediaCaptureHelper::OnReadbackComplete(UMediaCapture * MediaCapture,TSharedPtr<UE::MediaCaptureData::FCaptureFrame> ReadyFrame)
```

AST с фрагментами · строки 239–371

```
241 Вызывает UE_LOGF(LogMediaIOCore, Verbose, "[%ls - %ls] - Processing pending frame %d", *MediaCapture->GetMediaOutputName(), *FThreadManager::GetThreadName(FPlatformTLS::GetCurrentThreadId()), ReadyFrame->GetId())
242 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UMediaCapture::OnReadbackComplete)
245 Операция — ON_SCOPE_EXIT { if (IsInRenderingThread()) { --MediaCapture->WaitingForRenderCommandExecutionCounter; } }
254 Если (IsInRenderingThread())
256   Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get();
260   Объявляет — FRHIGPUMask GPUMask;
261   Ветка препроцессора — #if WITH_MGPU
262     Записывает в GPUMask значение RHICmdList.GetGPUMask()
265     Если (!GPUMask.HasSingleIndex())
267       Записывает в GPUMask значение FRHIGPUMask::FromIndex(GPUMask.GetFirstIndex())
269     Вызывает SCOPED_GPU_MASK(RHICmdList, GPUMask)
273   Если (MediaCapture->ShouldCaptureRHIResource())
275     Если (ReadyFrame->IsTextureResource())
278       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UMediaCapture::UnlockDMATexture_RenderThread)
279       Вызывает MediaCapture->UnlockDMATexture_RenderThread(ReadyFrame->GetTextureResource())
282       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UMediaCapture::RHIResourceCaptured)
283       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*FString::Printf(TEXT("MediaCapture Output Frame %lld"), ReadyFrame->CaptureBaseData.SourceFrameNumberRenderThread % 10))
284       Вызывает SCOPE_CYCLE_COUNTER(STAT_MediaCaptureHelper_RenderThread_RHI_CaptureCallback)
286       Вызывает MediaCapture->OnRHIResourceCaptured_RenderingThread(RHICmdList, ReadyFrame->CaptureBaseData, ReadyFrame->UserData, ReadyFrame->GetTextureResource())
288     Иначе
290       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UMediaCapture::RHIResourceCaptured)
291       Вызывает MediaCapture->OnRHIResourceCaptured_RenderingThread(RHICmdList, ReadyFrame->CaptureBaseData, ReadyFrame->UserData, ReadyFrame->GetBufferResource())
294   Иначе
297     Объявляет — void* ColorDataBuffer = nullptr;
298     Объявляет — int32 RowStride = 0;
301     Вызывает SCOPE_CYCLE_COUNTER(STAT_MediaCaptureHelper_RenderThread_LockResource)
302     Записывает в ColorDataBuffer значение ReadyFrame->Lock(RHICmdList, RowStride)
304     Если (ensure(ColorDataBuffer))
307       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*FString::Printf(TEXT("MediaCapture Output Frame %d"), ReadyFrame->GetId() % 10))
308       Вызывает SCOPE_CYCLE_COUNTER(STAT_MediaCaptureHelper_AnyThread_LockResource)
309       Вызывает MediaCapture->OnFrameCaptured_RenderingThread(ReadyFrame->CaptureBaseData, ReadyFrame->UserData, ColorDataBuffer, MediaCapture->DesiredOutputSize.X, MediaCapture->DesiredOutputSize.Y, RowStride)
312       Вызывает ReadyFrame->Unlock()
316 Иначе
319   Если (MediaCapture->ShouldCaptureRHIResource())
321     Если (ReadyFrame->IsTextureResource())
323       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UMediaCapture::RHIResourceCaptured)
324       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*FString::Printf(TEXT("MediaCapture Output Frame %lld"), ReadyFrame->CaptureBaseData.SourceFrameNumberRenderThread % 10))
325       Вызывает SCOPE_CYCLE_COUNTER(STAT_MediaCaptureHelper_RenderThread_RHI_CaptureCallback)
327       Вызывает MediaCapture->OnRHIResourceCaptured_AnyThread(ReadyFrame->CaptureBaseData, ReadyFrame->UserData, ReadyFrame->GetTextureResource())
329     Иначе
331       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UMediaCapture::RHIResourceCaptured)
332       Вызывает MediaCapture->OnRHIResourceCaptured_AnyThread(ReadyFrame->CaptureBaseData, ReadyFrame->UserData, ReadyFrame->GetBufferResource())
335   Иначе
338     Объявляет — void* ColorDataBuffer = nullptr;
339     Объявляет — int32 RowStride = 0;
342     Вызывает SCOPE_CYCLE_COUNTER(STAT_MediaCaptureHelper_RenderThread_LockResource)
343     Записывает в ColorDataBuffer значение ReadyFrame->Lock_Unsafe(RowStride)
345     Если (ensure(ColorDataBuffer))
348       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*FString::Printf(TEXT("MediaCapture Output Frame %d"), ReadyFrame->GetId() % 10))
349       Вызывает SCOPE_CYCLE_COUNTER(STAT_MediaCaptureHelper_AnyThread_LockResource)
351       Объявляет — UMediaCapture::FMediaCaptureResourceData ResourceData;
352       Записывает в ResourceData.Buffer значение ColorDataBuffer
353       Записывает в ResourceData.Width значение MediaCapture->DesiredOutputSize.X
354       Записывает в ResourceData.Height значение MediaCapture->DesiredOutputSize.Y
355       Записывает в ResourceData.BytesPerRow значение RowStride
356       Вызывает MediaCapture->OnFrameCaptured_AnyThread(ReadyFrame->CaptureBaseData, ReadyFrame->UserData, MoveTemp(ResourceData))
359       Вызывает ReadyFrame->Unlock_Unsafe()
364 Записывает в ReadyFrame->bDoingGPUCopy значение false
365 Записывает в ReadyFrame->bReadbackRequested значение false
367 Вызывает UE_LOGF(LogMediaIOCore, Verbose, "[%ls - %ls] - Completed pending frame %d.", *MediaCapture->GetMediaOutputName(), *FThreadManager::GetThreadName(FPlatformTLS::GetCurrentThreadId()), ReadyFrame->GetId())
368 Вызывает MediaCapture->FrameManager->CompleteNextPending(*ReadyFrame)
369 Операция — --MediaCapture->PendingFrameCount
370 Операция — ;
```

<a id="sym-456178"></a>

## UE::MediaCaptureData::FMediaCaptureHelper::AreInputsValid

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureHelper.h, строка 25 · prototype

```
bool UE::MediaCaptureData::FMediaCaptureHelper::AreInputsValid(const UE::MediaCaptureData::FCaptureFrameArgs & Args)
```

[Разбор связанной реализации](symbols-0457.md#sym-456174)

Комментарий исходника

```
Validates the input and output size and format compatibility.
```

<a id="sym-456179"></a>

## UE::MediaCaptureData::FMediaCaptureHelper::CaptureFrame

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureHelper.h, строка 28 · prototype

```
bool UE::MediaCaptureData::FMediaCaptureHelper::CaptureFrame(const UE::MediaCaptureData::FCaptureFrameArgs & Args,TSharedPtr<UE::MediaCaptureData::FCaptureFrame> CapturingFrame)
```

[Разбор связанной реализации](symbols-0457.md#sym-456175)

Комментарий исходника

```
Kickstart the capture process for a frame.
```

<a id="sym-456180"></a>

## UE::MediaCaptureData::FMediaCaptureHelper::AddSyncPointPass

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureHelper.h, строка 32 · function

```
void UE::MediaCaptureData::FMediaCaptureHelper::AddSyncPointPass(FRDGBuilder & GraphBuilder,UMediaCapture * MediaCapture,TSharedPtr<UE::MediaCaptureData::FCaptureFrame> CapturingFrame,FRDGViewableResource * OutputResource)
```

AST · строки 32–55

```
34 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MediaCaptureSyncPoint)
35 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*FString::Printf(TEXT("MediaCaptureSyncPoint_%lld"), CapturingFrame->CaptureBaseData.SourceFrameNumberRenderThread % 10))
38 Если (MediaCapture->bSyncHandlersInitialized == false)
40   Вызывает MediaCapture->InitializeSyncHandlers_RenderThread()
44 Объявляет — typename CaptureType::PassParametersType* PassParameters = GraphBuilder.AllocParameters<typename CaptureType::PassParametersType>();
45 Записывает в PassParameters->Resource значение static_cast<typename CaptureType::FOutputResourceType>(OutputResource)
47 Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("MediaCaptureCopySyncPass"), PassParameters, ERDGPassFlags::Copy | ERDGPassFlags::NeverCull, [MediaCapture, CapturingFrame](FRHICommandListImmediate& RHICmdList) { FMediaCaptureHelper::ExecuteSyncPointPass(RHICmdList, MediaCapture, CapturingFrame); })
```

<a id="sym-456181"></a>

## UE::MediaCaptureData::FMediaCaptureHelper::AddSyncPointPass::__anoned09885e0102

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureHelper.h, строка 52 · function

```
UE::MediaCaptureData::FMediaCaptureHelper::AddSyncPointPass::__anoned09885e0102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 52–54

```
51 Захват лямбды — [MediaCapture, CapturingFrame]
53 Вызывает FMediaCaptureHelper::ExecuteSyncPointPass(RHICmdList, MediaCapture, CapturingFrame)
```

<a id="sym-456182"></a>

## UE::MediaCaptureData::FMediaCaptureHelper::ExecuteSyncPointPass

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureHelper.h, строка 59 · prototype

```
void UE::MediaCaptureData::FMediaCaptureHelper::ExecuteSyncPointPass(FRHICommandListImmediate & RHICmdList,UMediaCapture * MediaCapture,TSharedPtr<UE::MediaCaptureData::FCaptureFrame> CapturingFrame)
```

[Разбор связанной реализации](symbols-0457.md#sym-456176)

Комментарий исходника

```
Implementation of the sync point pass that will poll a gpu fence until it's cleared.
```

<a id="sym-456183"></a>

## UE::MediaCaptureData::FMediaCaptureHelper::OnReadbackComplete

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureHelper.h, строка 64 · prototype

```
void UE::MediaCaptureData::FMediaCaptureHelper::OnReadbackComplete(UMediaCapture * MediaCapture,TSharedPtr<UE::MediaCaptureData::FCaptureFrame> ReadyFrame)
```

[Разбор связанной реализации](symbols-0457.md#sym-456177)

Комментарий исходника

```
Function called when the last copy of the media capture pipeline is completed. 
This will handle calling the right capture callback on the MediaCapture (ie. OnRHIResourceCaptured_RenderingThread)
```

<a id="sym-456184"></a>

## DECLARE_GPU_STAT

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureRenderPass.cpp, строка 20 · prototype

```
DECLARE_GPU_STAT(MediaCapture_Resample)
```

[Одноимённые определения макроса](macros.md#macro-318)

<a id="sym-456185"></a>

## DECLARE_GPU_STAT

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureRenderPass.cpp, строка 21 · prototype

```
DECLARE_GPU_STAT(MediaCapture_ColorConversion)
```

[Одноимённые определения макроса](macros.md#macro-318)

<a id="sym-456186"></a>

## DECLARE_GPU_STAT

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureRenderPass.cpp, строка 22 · prototype

```
DECLARE_GPU_STAT(MediaCapture_Conversion)
```

[Одноимённые определения макроса](macros.md#macro-318)

<a id="sym-456187"></a>

## DECLARE_GPU_STAT

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureRenderPass.cpp, строка 23 · prototype

```
DECLARE_GPU_STAT(MediaCapture_Uncompression)
```

[Одноимённые определения макроса](macros.md#macro-318)

<a id="sym-456188"></a>

## UE::MediaCapture::Resample::FMediaCaptureResamplePS::DECLARE_GLOBAL_SHADER

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureRenderPass.cpp, строка 33 · prototype

```
UE::MediaCapture::Resample::FMediaCaptureResamplePS::DECLARE_GLOBAL_SHADER(FMediaCaptureResamplePS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-456189"></a>

## UE::MediaCapture::Resample::FMediaCaptureResamplePS::SHADER_USE_PARAMETER_STRUCT

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureRenderPass.cpp, строка 34 · prototype

```
UE::MediaCapture::Resample::FMediaCaptureResamplePS::SHADER_USE_PARAMETER_STRUCT(FMediaCaptureResamplePS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-456190"></a>

## UE::MediaCapture::Resample::FMediaCaptureResamplePS::SHADER_PARAMETER_STRUCT

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureRenderPass.cpp, строка 37 · function

```
FParameters, UE::MediaCapture::Resample::FMediaCaptureResamplePS::SHADER_PARAMETER_STRUCT(FScreenPassTextureViewportParameters,Input)
```

Каждый обычный вызов этой реализации возвращает true.

Границы Ctags · строки 37–47

```
46 Возвращает true
```

<a id="sym-456191"></a>

## UE::MediaCapture::Resample::FMediaCaptureResamplePS::AllocateAndSetParameters

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureRenderPass.cpp, строка 50 · function

```
FMediaCaptureResamplePS::FParameters * UE::MediaCapture::Resample::FMediaCaptureResamplePS::AllocateAndSetParameters(FRDGBuilder & GraphBuilder,FRDGTextureRef RGBATexture,FRDGTextureRef OutputTexture)
```

AST · строки 50–61

```
52 Объявляет — FMediaCaptureResamplePS::FParameters* Parameters = GraphBuilder.AllocParameters<FMediaCaptureResamplePS::FParameters>();
54 Записывает в Parameters->Input значение GetScreenPassTextureViewportParameters(FScreenPassTextureViewport(RGBATexture))
55 Записывает в Parameters->Output значение GetScreenPassTextureViewportParameters(FScreenPassTextureViewport(OutputTexture))
56 Записывает в Parameters->InputTexture значение RGBATexture
57 Записывает в Parameters->InputSampler значение TStaticSamplerState<SF_Bilinear, AM_Clamp, AM_Clamp, AM_Clamp>::GetRHI()
58 Записывает в Parameters->RenderTargets[0] значение FRenderTargetBinding{ OutputTexture, ERenderTargetLoadAction::ENoAction }
60 Возвращает Parameters
```

<a id="sym-456192"></a>

## UE::MediaCapture::Resample::AddResamplePass

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureRenderPass.cpp, строка 67 · function

```
void UE::MediaCapture::Resample::AddResamplePass(FRDGBuilder & GraphBuilder,const FScreenPassTexture & InputTexture,FRDGTextureRef OutputTexture)
```

AST · строки 67–98

```
69 Вызывает check(InputTexture.Texture)
70 Объявляет — FScreenPassRenderTarget Input;
71 Объявляет — const FIntVector InputSize = InputTexture.Texture->Desc.GetSize();
72 Записывает в Input.Texture значение InputTexture.Texture
73 Записывает в Input.ViewRect значение FIntRect{ 0, 0, InputSize.X, InputSize.Y }
74 Записывает в Input.LoadAction значение ERenderTargetLoadAction::ENoAction
75 Вызывает Input.UpdateVisualizeTextureExtent()
77 Объявляет — FScreenPassRenderTarget Output;
78 Объявляет — const FIntVector OutputSize = OutputTexture->Desc.GetSize();
79 Записывает в Output.Texture значение OutputTexture
80 Записывает в Output.ViewRect значение FIntRect{ 0, 0, OutputSize.X, OutputSize.Y }
81 Записывает в Output.LoadAction значение ERenderTargetLoadAction::ENoAction
82 Вызывает Output.UpdateVisualizeTextureExtent()
84 Объявляет — FMediaCaptureResamplePS::FParameters* PassParameters = FMediaCaptureResamplePS::AllocateAndSetParameters(GraphBuilder, InputTexture.Texture, OutputTexture);
86 Объявляет — const FGlobalShaderMap* GlobalShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
87 Объявляет — const TShaderMapRef<FMediaCaptureResamplePS> PixelShader(GlobalShaderMap);
88 Вызывает FPixelShaderUtils::AddFullscreenPass( GraphBuilder, GlobalShaderMap, RDG_EVENT_NAME("MediaCapture Resample(%s) %dx%d -> %dx%d", Output.Texture->Name, Input.ViewRect.Width(), Input.ViewRect.Height(), Output.ViewRect.Width(), Output.ViewRect.Height()), PixelShader, PassParameters, Output.ViewRect)
```

<a id="sym-456193"></a>

## UE::MediaCapture::ColorConversion::GetColorConversionResources

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureRenderPass.cpp, строка 105 · function

```
FOpenColorIORenderPassResources UE::MediaCapture::ColorConversion::GetColorConversionResources(const UMediaCapture * MediaCapture)
```

AST · строки 105–115

```
107 Объявляет — FOpenColorIORenderPassResources OCIOResources;
109 Если (MediaCapture && MediaCapture->GetDesiredCaptureOptions().ColorConversionSettings.IsValid())
111   Записывает в OCIOResources значение FOpenColorIORendering::GetRenderPassResources(MediaCapture->GetDesiredCaptureOptions().ColorConversionSettings, GMaxRHIFeatureLevel)
114 Возвращает OCIOResources
```

<a id="sym-456194"></a>

## UE::MediaCapture::GetCopyInfo

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureRenderPass.cpp, строка 121 · function

```
void UE::MediaCapture::GetCopyInfo(const UE::MediaCaptureData::FCaptureFrameArgs & Args,FRHICopyTextureInfo & OutCopyInfo,FVector2D & OutSizeU,FVector2D & OutSizeV)
```

AST · строки 121–148

```
124 Записывает в OutSizeU значение { 0.0f, 1.0f }
125 Записывает в OutSizeV значение { 0.0f, 1.0f }
126 Записывает в OutCopyInfo.Size значение FIntVector(Args.DesiredSize.X, Args.DesiredSize.Y, 1)
127 Если (Args.MediaCapture->GetDesiredCaptureOptions().Crop != EMediaCaptureCroppingType::None)
129   Выбор ветви — switch (Args.MediaCapture->GetDesiredCaptureOptions().Crop)
131     Ветка EMediaCaptureCroppingType::Center
132       Записывает в OutCopyInfo.SourcePosition значение FIntVector((Args.GetSizeX() - Args.DesiredSize.X) / 2, (Args.GetSizeY() - Args.DesiredSize.Y) / 2, 0)
133       Выходит из ближайшего цикла или switch — break;
134     Ветка EMediaCaptureCroppingType::TopLeft
135       Выходит из ближайшего цикла или switch — break;
136     Ветка EMediaCaptureCroppingType::Custom
137       Записывает в OutCopyInfo.SourcePosition значение FIntVector(Args.MediaCapture->GetDesiredCaptureOptions().CustomCapturePoint.X, Args.MediaCapture->GetDesiredCaptureOptions().CustomCapturePoint.Y, 0)
138       Выходит из ближайшего цикла или switch — break;
139     Ветка default
140       Выходит из ближайшего цикла или switch — break;
143   Записывает в OutSizeU.X значение (float)(OutCopyInfo.SourcePosition.X) / (float)Args.GetSizeX()
144   Записывает в OutSizeU.Y значение (float)(OutCopyInfo.SourcePosition.X + OutCopyInfo.Size.X) / (float)Args.GetSizeX()
145   Записывает в OutSizeV.X значение (float)(OutCopyInfo.SourcePosition.Y) / (float)Args.GetSizeY()
146   Записывает в OutSizeV.Y значение (float)(OutCopyInfo.SourcePosition.Y + OutCopyInfo.Size.Y) / (float)Args.GetSizeY()
```

<a id="sym-456195"></a>

## UE::MediaCapture::InitializeColorConversionPassOutputTexture

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureRenderPass.cpp, строка 151 · function

```
FRenderPass::TRDGResource UE::MediaCapture::InitializeColorConversionPassOutputTexture(const FInitializePassOutputArgs & Args,uint32 FrameId)
```

AST · строки 151–163

```
154 Вызывает check(Args.InputResource && Args.InputResource->Type == ERDGViewableResourceType::Texture)
157 Объявляет — FRDGTextureDesc ColorConversionOutputTextureDesc = static_cast<FRDGTextureRef>(Args.InputResource)->Desc;
158 Записывает в ColorConversionOutputTextureDesc.ClearValue значение FClearValueBinding(FLinearColor::White)
159 Вызывает ColorConversionOutputTextureDesc.Reset()
161 Объявляет — TRefCountPtr<IPooledRenderTarget> RenderTarget = AllocatePooledTexture(ColorConversionOutputTextureDesc, TEXT("MediaCapture ColorConversion RenderTarget"));
162 Возвращает RenderTargetResource(MoveTemp(RenderTarget))
```

<a id="sym-456196"></a>

## UE::MediaCapture::InitializeResamplePassOutputTexture

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureRenderPass.cpp, строка 166 · function

```
FRenderPass::TRDGResource UE::MediaCapture::InitializeResamplePassOutputTexture(const FInitializePassOutputArgs & Args,uint32 FrameId)
```

AST · строки 166–181

```
169 Вызывает check(Args.InputResource && Args.InputResource->Type == ERDGViewableResourceType::Texture)
171 Объявляет — FRDGTextureDesc ResampleOutputTextureDesc = static_cast<FRDGTextureRef>(Args.InputResource)->Desc;
172 Вызывает ResampleOutputTextureDesc.Reset()
173 Записывает в ResampleOutputTextureDesc.Extent.X значение Args.MediaCapture->GetDesiredSize().X
174 Записывает в ResampleOutputTextureDesc.Extent.Y значение Args.MediaCapture->GetDesiredSize().Y
175 Записывает в ResampleOutputTextureDesc.Flags значение TexCreate_None
176 Обновляет ResampleOutputTextureDesc.Flags операцией |= с TexCreate_RenderTargetable | TexCreate_UAV | TexCreate_NoFastClear
177 Записывает в ResampleOutputTextureDesc.ClearValue значение FClearValueBinding(FLinearColor(0, 0, 0, 0))
179 Объявляет — TRefCountPtr<IPooledRenderTarget> RenderTarget = AllocatePooledTexture(ResampleOutputTextureDesc, TEXT("MediaCapture Resample RenderTarget"));
180 Возвращает RenderTargetResource(MoveTemp(RenderTarget))
```

<a id="sym-456197"></a>

## UE::MediaCapture::FRenderPass::AddColorConversionPass

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureRenderPass.cpp, строка 183 · function

```
void UE::MediaCapture::FRenderPass::AddColorConversionPass(const UE::MediaCaptureData::FCaptureFrameArgs & Args,const TSharedPtr<UE::MediaCaptureData::FCaptureFrame> CapturingFrame,const FColorConversionPassArgs & ConversionPassArgs,FRDGViewableResource * OutputResource)
```

AST с фрагментами · строки 183–242

```
185 Вызывает ensure(Args.MediaCapture->GetDesiredCaptureOptions().ColorConversionSettings.IsValid())
188 Вызывает check(OutputResource->Type == FRDGTexture::StaticType)
191 Объявляет — const FIntRect ViewRect(ConversionPassArgs.CopyInfo.GetSourceRect());
194 Объявляет — FSceneViewFamily ViewFamily(FSceneViewFamily::ConstructionValues(nullptr, nullptr, FEngineShowFlags(ESFIM_Game)) .SetTime(FGameTime()));
197 Объявляет — FSceneViewInitOptions ViewInitOptions;
198 Записывает в ViewInitOptions.ViewFamily значение &ViewFamily
199 Вызывает ViewInitOptions.SetViewRectangle(ViewRect)
200 Записывает в ViewInitOptions.ViewOrigin значение FVector::ZeroVector
201 Записывает в ViewInitOptions.ViewRotationMatrix значение FMatrix::Identity
202 Записывает в ViewInitOptions.ProjectionMatrix значение FMatrix::Identity
204 Объявляет — constexpr float DefaultDisplayGamma = 2.2f;
206 Вызывает check(GEngine->DisplayGamma != 0.f)
207 Объявляет — const float InverseGamma = DefaultDisplayGamma / GEngine->DisplayGamma;
208 Объявляет — float AppliedGamma = DefaultDisplayGamma;
213 Выбор ветви — switch (Args.MediaCapture->GetDesiredCaptureOptions().CapturePhase)
215   Ветка EMediaCapturePhase::BeforePostProcessing
216     Записывает в AppliedGamma значение DefaultDisplayGamma
217     Выходит из ближайшего цикла или switch — break;
218   Ветка EMediaCapturePhase::AfterMotionBlur
219     Записывает в AppliedGamma значение DefaultDisplayGamma
220     Выходит из ближайшего цикла или switch — break;
221   Ветка EMediaCapturePhase::AfterToneMap
222   Ветка EMediaCapturePhase::AfterFXAA
223   Ветка EMediaCapturePhase::EndFrame
224     Записывает в AppliedGamma значение InverseGamma
225     Выходит из ближайшего цикла или switch — break;
226   Ветка default
227     Вызывает checkNoEntry()
228     Выходит из ближайшего цикла или switch — break;
231 Вызывает RDG_EVENT_SCOPE_STAT(Args.GraphBuilder, MediaCapture_ColorConversion, "MediaCapture_ColorConversion")
233 Вызывает FOpenColorIORendering::AddPass_RenderThread( Args.GraphBuilder, FScreenPassViewInfo(), GMaxRHIFeatureLevel, FScreenPassTexture(ConversionPassArgs.SourceRGBTexture), FScreenPassRenderTarget((FRDGTextureRef)OutputResource, ERenderTargetLoadAction::EClear), ConversionPassArgs.OCIOResources, AppliedGamma )
```

<a id="sym-456198"></a>

## UE::MediaCapture::FRenderPass::CreateResamplePass

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureRenderPass.cpp, строка 244 · function

```
FRenderPass UE::MediaCapture::FRenderPass::CreateResamplePass()
```

AST · строки 244–271

```
246 Объявляет — FRenderPass ResamplePass;
247 Записывает в ResamplePass.Name значение "Resample"
248 Записывает в ResamplePass.OutputType значение ERDGViewableResourceType::Texture
249 Записывает в ResamplePass.InitializePassOutputDelegate значение FRenderPass::FInitializePassOutput::CreateStatic(&InitializeResamplePassOutputTexture)
250 Записывает в ResamplePass.ShouldExecutePassDelegate значение FRenderPass::FShouldExecutePass::CreateLambda([](const UE::MediaCaptureData::FCaptureFrameArgs& Args, FRDGViewableResource* InputResource) { check(InputResource->Type == ERDGViewableResourceType::Texture); FRDGTextureRef SourceRGBTexture = static_cast<FRDGTextureRef>(InputResource); return SourceRGBTexture->Desc.Extent != Args.DesiredSize; })
257 Записывает в ResamplePass.ExecutePassDelegate значение FRenderPass::FExecutePass::CreateLambda([](const UE::MediaCaptureData::FCaptureFrameArgs& Args, const TSharedPtr<UE::MediaCaptureData::FCaptureFrame>& CapturingFrame, FRDGViewableResource* InputResource, FRDGViewableResource* OutputTexture) { check(InputResource->Type == ERDGViewableResourceType::Texture); FRHICopyTextureInfo CopyInfo; FVector2D SizeU; FVector2D SizeV; GetCopyInfo(Args, CopyInfo, SizeU, SizeV); const FBaseRenderPassArgs ColorArgs { static_cast<FRDGTextureRef>(InputResource), CopyInfo }; AddTextureResamplePass(Args, ColorArgs, OutputTexture); })
270 Возвращает ResamplePass
```

<a id="sym-456199"></a>

## UE::MediaCapture::FRenderPass::CreateResamplePass::__anond0661f300102

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureRenderPass.cpp, строка 251 · function

```
UE::MediaCapture::FRenderPass::CreateResamplePass::__anond0661f300102(const UE::MediaCaptureData::FCaptureFrameArgs& Args, FRDGViewableResource* InputResource)
```

Лямбда AST · строки 251–255

```
250 Захват лямбды — []
252 Вызывает check(InputResource->Type == ERDGViewableResourceType::Texture)
253 Объявляет — FRDGTextureRef SourceRGBTexture = static_cast<FRDGTextureRef>(InputResource);
254 Возвращает SourceRGBTexture->Desc.Extent != Args.DesiredSize
```

<a id="sym-456200"></a>

## UE::MediaCapture::FRenderPass::CreateResamplePass::__anond0661f300202

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureRenderPass.cpp, строка 258 · function

```
UE::MediaCapture::FRenderPass::CreateResamplePass::__anond0661f300202(const UE::MediaCaptureData::FCaptureFrameArgs& Args, const TSharedPtr<UE::MediaCaptureData::FCaptureFrame>& CapturingFrame, FRDGViewableResource* InputResource, FRDGViewableResource* OutputTexture)
```

Лямбда AST · строки 258–268

```
257 Захват лямбды — []
259 Вызывает check(InputResource->Type == ERDGViewableResourceType::Texture)
261 Объявляет — FRHICopyTextureInfo CopyInfo;
262 Объявляет — FVector2D SizeU;
263 Объявляет — FVector2D SizeV;
264 Вызывает GetCopyInfo(Args, CopyInfo, SizeU, SizeV)
266 Объявляет — const FBaseRenderPassArgs ColorArgs { static_cast<FRDGTextureRef>(InputResource), CopyInfo };
267 Вызывает AddTextureResamplePass(Args, ColorArgs, OutputTexture)
```

<a id="sym-456201"></a>

## UE::MediaCapture::FRenderPass::CreateColorConversionPass

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureRenderPass.cpp, строка 274 · function

```
FRenderPass UE::MediaCapture::FRenderPass::CreateColorConversionPass(const UMediaCapture * MediaCapture)
```

AST · строки 274–297

```
276 Объявляет — FRenderPass ColorConversionPass;
277 Записывает в ColorConversionPass.Name значение "ColorConversion"
278 Записывает в ColorConversionPass.OutputType значение ERDGViewableResourceType::Texture
279 Записывает в ColorConversionPass.InitializePassOutputDelegate значение FRenderPass::FInitializePassOutput::CreateStatic(&InitializeColorConversionPassOutputTexture)
280 Записывает в ColorConversionPass.ExecutePassDelegate значение FRenderPass::FExecutePass::CreateLambda([CachedOCIOResources = UE::MediaCapture::ColorConversion::GetColorConversionResources(MediaCapture)](const UE::MediaCaptureData::FCaptureFrameArgs& Args, const TSharedPtr<UE::MediaCaptureData::FCaptureFrame>& CapturingFrame, FRDGViewableResource* InputResource, FRDGViewableResource* OutputTexture) { check(InputResource->Type == ERDGViewableResourceType::Texture); FRHICopyTextureInfo CopyInfo; FVector2D SizeU; FVector2D SizeV; GetCopyInfo(Args, CopyInfo, SizeU, SizeV); FColorConversionPassArgs ColorArgs; ColorArgs.SourceRGBTexture = static_cast<FRDGTextureRef>(InputResource); ColorArgs.CopyInfo = CopyInfo; ColorArgs.OCIOResources = FOpenColorIORenderPassResources{CachedOCIOResources}; AddColorConversionPass(Args, CapturingFrame, ColorArgs, OutputTexture); })
296 Возвращает ColorConversionPass
```

<a id="sym-456202"></a>

## UE::MediaCapture::FRenderPass::CreateColorConversionPass::__anond0661f300302

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureRenderPass.cpp, строка 281 · function

```
UE::MediaCapture::FRenderPass::CreateColorConversionPass::__anond0661f300302(const UE::MediaCaptureData::FCaptureFrameArgs& Args, const TSharedPtr<UE::MediaCaptureData::FCaptureFrame>& CapturingFrame, FRDGViewableResource* InputResource, FRDGViewableResource* OutputTexture)
```

Лямбда AST · строки 281–294

```
280 Захват лямбды — [CachedOCIOResources = UE::MediaCapture::ColorConversion::GetColorConversionResources(MediaCapture)]
282 Вызывает check(InputResource->Type == ERDGViewableResourceType::Texture)
284 Объявляет — FRHICopyTextureInfo CopyInfo;
285 Объявляет — FVector2D SizeU;
286 Объявляет — FVector2D SizeV;
287 Вызывает GetCopyInfo(Args, CopyInfo, SizeU, SizeV)
289 Объявляет — FColorConversionPassArgs ColorArgs;
290 Записывает в ColorArgs.SourceRGBTexture значение static_cast<FRDGTextureRef>(InputResource)
291 Записывает в ColorArgs.CopyInfo значение CopyInfo
292 Записывает в ColorArgs.OCIOResources значение FOpenColorIORenderPassResources{CachedOCIOResources}
293 Вызывает AddColorConversionPass(Args, CapturingFrame, ColorArgs, OutputTexture)
```

<a id="sym-456203"></a>

## UE::MediaCapture::FRenderPass::CreateFormatConversionPass

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureRenderPass.cpp, строка 299 · function

```
FRenderPass UE::MediaCapture::FRenderPass::CreateFormatConversionPass(const UMediaCapture * MediaCapture)
```

AST · строки 299–378

```
301 Объявляет — FRenderPass ConversionPass;
302 Записывает в ConversionPass.OutputType значение MediaCapture->DesiredOutputResourceType == EMediaCaptureResourceType::Texture ? ERDGViewableResourceType::Texture : ERDGViewableResourceType::Buffer
303 Если (ConversionPass.OutputType == ERDGViewableResourceType::Texture)
305   Записывает в ConversionPass.InitializePassOutputDelegate значение FRenderPass::FInitializePassOutput::CreateLambda([](const UE::MediaCapture::FInitializePassOutputArgs& Args, uint32 FrameId) { TRefCountPtr<IPooledRenderTarget> RenderTarget = AllocatePooledTexture(Args.MediaCapture->DesiredOutputTextureDescription, TEXT("MediaCapture Output RenderTarget")); return RenderTargetResource(MoveTemp(RenderTarget)); })
311 Иначе
313   Записывает в ConversionPass.InitializePassOutputDelegate значение FRenderPass::FInitializePassOutput::CreateLambda([](const UE::MediaCapture::FInitializePassOutputArgs& Args, uint32 FrameId) { TRefCountPtr<FRDGPooledBuffer> Buffer = AllocatePooledBuffer(Args.MediaCapture->DesiredOutputBufferDescription, TEXT("MediaCapture Output Buffer")); return BufferResource(MoveTemp(Buffer)); })
320 Если (MediaCapture->GetConversionOperation() == EMediaCaptureConversionOperation::CUSTOM)
322   Записывает в ConversionPass.Name значение "CustomConversion"
323   Записывает в ConversionPass.ExecutePassDelegate значение FRenderPass::FExecutePass::CreateLambda([](const UE::MediaCaptureData::FCaptureFrameArgs& Args, const TSharedPtr<UE::MediaCaptureData::FCaptureFrame>& CapturingFrame, FRDGViewableResource* InputResource, FRDGViewableResource* OutputResource) { // We only support Texture inputs check(InputResource->Type == ERDGViewableResourceType::Texture); FRHICopyTextureInfo CopyInfo; FVector2D SizeU; FVector2D SizeV; GetCopyInfo(Args, CopyInfo, SizeU, SizeV); if (CapturingFrame->IsTextureResource()) { Args.MediaCapture->OnCustomCapture_RenderingThread(Args.GraphBuilder, CapturingFrame->CaptureBaseData, CapturingFrame->UserData , static_cast<FRDGTextureRef>(InputResource), static_cast<FRDGTextureRef>(OutputResource), CopyInfo, SizeU, SizeV); } else { Args.MediaCapture->OnCustomCapture_RenderingThread(Args.GraphBuilder, CapturingFrame->CaptureBaseData, CapturingFrame->UserData , static_cast<FRDGTextureRef>(InputResource), static_cast<FRDGBufferRef>(OutputResource), CopyInfo, SizeU, SizeV); } })
346 Иначе
348   Записывает в ConversionPass.Name значение "Conversion"
349   Записывает в ConversionPass.ExecutePassDelegate значение FRenderPass::FExecutePass::CreateLambda([](const UE::MediaCaptureData::FCaptureFrameArgs& Args, const TSharedPtr<UE::MediaCaptureData::FCaptureFrame>& CapturingFrame, FRDGViewableResource* InputResource, FRDGViewableResource* OutputResource) { // At the moment we only support Texture inputs check(InputResource->Type == ERDGViewableResourceType::Texture); FRDGTextureRef InputTexture = static_cast<FRDGTextureRef>(InputResource); FRHICopyTextureInfo CopyInfo; FVector2D SizeU; FVector2D SizeV; GetCopyInfo(Args, CopyInfo, SizeU, SizeV); // If true, we will need to go through our different shader to convert from source format to out format (i.e RGB to YUV) const bool bRequiresFormatConversion = Args.MediaCapture->DesiredPixelFormat != Args.GetFormat() || Args.MediaCapture->DesiredPixelFormat != InputTexture->Desc.Format; RDG_EVENT_SCOPE_STAT(Args.GraphBuilder, MediaCapture_Conversion, "MediaCapture_Conversion"); TRACE_CPUPROFILER_EVENT_SCOPE(UMediaCapture::FormatConversion); FConversionPassArgs ConversionPassArgs; ConversionPassArgs.SourceRGBTexture = InputTexture; ConversionPassArgs.CopyInfo = CopyInfo; ConversionPassArgs.bRequiresFormatConversion = bRequiresFormatConversion; ConversionPassArgs.SizeU = SizeU; ConversionPassArgs.SizeV = SizeV; AddConversionPass(Args, ConversionPassArgs, OutputResource); })
377 Возвращает ConversionPass
```

<a id="sym-456204"></a>

## UE::MediaCapture::FRenderPass::CreateFormatConversionPass::__anond0661f300402

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureRenderPass.cpp, строка 306 · function

```
UE::MediaCapture::FRenderPass::CreateFormatConversionPass::__anond0661f300402(const UE::MediaCapture::FInitializePassOutputArgs& Args, uint32 FrameId)
```

Лямбда AST · строки 306–309

```
305 Захват лямбды — []
307 Объявляет — TRefCountPtr<IPooledRenderTarget> RenderTarget = AllocatePooledTexture(Args.MediaCapture->DesiredOutputTextureDescription, TEXT("MediaCapture Output RenderTarget"));
308 Возвращает RenderTargetResource(MoveTemp(RenderTarget))
```

<a id="sym-456205"></a>

## UE::MediaCapture::FRenderPass::CreateFormatConversionPass::__anond0661f300502

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureRenderPass.cpp, строка 314 · function

```
UE::MediaCapture::FRenderPass::CreateFormatConversionPass::__anond0661f300502(const UE::MediaCapture::FInitializePassOutputArgs& Args, uint32 FrameId)
```

Лямбда AST · строки 314–317

```
313 Захват лямбды — []
315 Объявляет — TRefCountPtr<FRDGPooledBuffer> Buffer = AllocatePooledBuffer(Args.MediaCapture->DesiredOutputBufferDescription, TEXT("MediaCapture Output Buffer"));
316 Возвращает BufferResource(MoveTemp(Buffer))
```

<a id="sym-456206"></a>

## UE::MediaCapture::FRenderPass::CreateFormatConversionPass::__anond0661f300602

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureRenderPass.cpp, строка 324 · function

```
UE::MediaCapture::FRenderPass::CreateFormatConversionPass::__anond0661f300602(const UE::MediaCaptureData::FCaptureFrameArgs& Args, const TSharedPtr<UE::MediaCaptureData::FCaptureFrame>& CapturingFrame, FRDGViewableResource* InputResource, FRDGViewableResource* OutputResource)
```

Лямбда AST · строки 324–343

```
323 Захват лямбды — []
326 Вызывает check(InputResource->Type == ERDGViewableResourceType::Texture)
328 Объявляет — FRHICopyTextureInfo CopyInfo;
329 Объявляет — FVector2D SizeU;
330 Объявляет — FVector2D SizeV;
331 Вызывает GetCopyInfo(Args, CopyInfo, SizeU, SizeV)
333 Если (CapturingFrame->IsTextureResource())
335   Вызывает Args.MediaCapture->OnCustomCapture_RenderingThread(Args.GraphBuilder, CapturingFrame->CaptureBaseData, CapturingFrame->UserData , static_cast<FRDGTextureRef>(InputResource), static_cast<FRDGTextureRef>(OutputResource), CopyInfo, SizeU, SizeV)
338 Иначе
340   Вызывает Args.MediaCapture->OnCustomCapture_RenderingThread(Args.GraphBuilder, CapturingFrame->CaptureBaseData, CapturingFrame->UserData , static_cast<FRDGTextureRef>(InputResource), static_cast<FRDGBufferRef>(OutputResource), CopyInfo, SizeU, SizeV)
```

<a id="sym-456207"></a>

## UE::MediaCapture::FRenderPass::CreateFormatConversionPass::__anond0661f300702

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureRenderPass.cpp, строка 350 · function

```
UE::MediaCapture::FRenderPass::CreateFormatConversionPass::__anond0661f300702(const UE::MediaCaptureData::FCaptureFrameArgs& Args, const TSharedPtr<UE::MediaCaptureData::FCaptureFrame>& CapturingFrame, FRDGViewableResource* InputResource, FRDGViewableResource* OutputResource)
```

Лямбда AST · строки 350–374

```
349 Захват лямбды — []
352 Вызывает check(InputResource->Type == ERDGViewableResourceType::Texture)
353 Объявляет — FRDGTextureRef InputTexture = static_cast<FRDGTextureRef>(InputResource);
355 Объявляет — FRHICopyTextureInfo CopyInfo;
356 Объявляет — FVector2D SizeU;
357 Объявляет — FVector2D SizeV;
358 Вызывает GetCopyInfo(Args, CopyInfo, SizeU, SizeV)
361 Объявляет — const bool bRequiresFormatConversion = Args.MediaCapture->DesiredPixelFormat != Args.GetFormat() || Args.MediaCapture->DesiredPixelFormat != InputTexture->Desc.Format;
363 Вызывает RDG_EVENT_SCOPE_STAT(Args.GraphBuilder, MediaCapture_Conversion, "MediaCapture_Conversion")
364 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UMediaCapture::FormatConversion)
366 Объявляет — FConversionPassArgs ConversionPassArgs;
367 Записывает в ConversionPassArgs.SourceRGBTexture значение InputTexture
368 Записывает в ConversionPassArgs.CopyInfo значение CopyInfo
369 Записывает в ConversionPassArgs.bRequiresFormatConversion значение bRequiresFormatConversion
370 Записывает в ConversionPassArgs.SizeU значение SizeU
371 Записывает в ConversionPassArgs.SizeV значение SizeV
373 Вызывает AddConversionPass(Args, ConversionPassArgs, OutputResource)
```

<a id="sym-456208"></a>

## UE::MediaCapture::FRenderPass::CreateUncompressionPass

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureRenderPass.cpp, строка 380 · function

```
FRenderPass UE::MediaCapture::FRenderPass::CreateUncompressionPass(const UMediaCapture * MediaCapture)
```

AST · строки 380–433

```
382 Объявляет — FRenderPass UncompressionPass;
383 Записывает в UncompressionPass.Name значение "Uncompression"
384 Записывает в UncompressionPass.OutputType значение ERDGViewableResourceType::Texture
385 Записывает в UncompressionPass.ShouldExecutePassDelegate значение FRenderPass::FShouldExecutePass::CreateLambda([](const UE::MediaCaptureData::FCaptureFrameArgs& Args, FRDGViewableResource* InputResource) { check(InputResource->Type == ERDGViewableResourceType::Texture); FRDGTextureRef SourceRGBTexture = static_cast<FRDGTextureRef>(InputResource); return IsBlockCompressedFormat(SourceRGBTexture->Desc.Format); })
391 Записывает в UncompressionPass.InitializePassOutputDelegate значение FRenderPass::FInitializePassOutput::CreateLambda([](const UE::MediaCapture::FInitializePassOutputArgs& Args, uint32 FrameId) { check(Args.InputResource && Args.InputResource->Type == ERDGViewableResourceType::Texture); FRDGTextureDesc InputResourceDesc = static_cast<FRDGTextureRef>(Args.InputResource)->Desc; // Capture render pipeline still creates the pass resources even if it doesn't execute, and the format of the render target created here // is used to determine the format of passes down the line, so if the format does not need uncompression, simply pass it through. EPixelFormat OutputFormat = IsBlockCompressedFormat(InputResourceDesc.Format) ? PF_FloatRGBA : InputResourceDesc.Format; FRDGTextureDesc UncompressedOutputTextureDesc = InputResourceDesc; UncompressedOutputTextureDesc.Reset(); UncompressedOutputTextureDesc.NumMips = 1; UncompressedOutputTextureDesc.Flags = TexCreate_None; UncompressedOutputTextureDesc.Flags |= TexCreate_RenderTargetable | TexCreate_ShaderResource | TexCreate_UAV | TexCreate_NoFastClear; UncompressedOutputTextureDesc.ClearValue = FClearValueBinding(FLinearColor(0, 0, 0, 0)); UncompressedOutputTextureDesc.Format = OutputFormat; TRefCountPtr<IPooledRenderTarget> RenderTarget = AllocatePooledTexture(UncompressedOutputTextureDesc, TEXT("MediaCapture Uncompressed Output")); return RenderTargetResource(MoveTemp(RenderTarget)); })
412 Записывает в UncompressionPass.ExecutePassDelegate значение FRenderPass::FExecutePass::CreateLambda([](const UE::MediaCaptureData::FCaptureFrameArgs& Args, const TSharedPtr<UE::MediaCaptureData::FCaptureFrame>& CapturingFrame, FRDGViewableResource* InputResource, FRDGViewableResource* OutputResource) { // At the moment we only support Texture inputs check(InputResource->Type == ERDGViewableResourceType::Texture); FRHICopyTextureInfo CopyInfo; FVector2D SizeU; FVector2D SizeV; GetCopyInfo(Args, CopyInfo, SizeU, SizeV); RDG_EVENT_SCOPE_STAT(Args.GraphBuilder, MediaCapture_Uncompression, "MediaCapture_Uncompression"); TRACE_CPUPROFILER_EVENT_SCOPE(UMediaCapture::Uncompression); FBaseRenderPassArgs UncompressionPassArgs; UncompressionPassArgs.SourceRGBTexture = static_cast<FRDGTextureRef>(InputResource); UncompressionPassArgs.CopyInfo = CopyInfo; AddUncompressionPass(Args, UncompressionPassArgs, OutputResource); })
432 Возвращает UncompressionPass
```

<a id="sym-456209"></a>

## UE::MediaCapture::FRenderPass::CreateUncompressionPass::__anond0661f300802

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureRenderPass.cpp, строка 386 · function

```
UE::MediaCapture::FRenderPass::CreateUncompressionPass::__anond0661f300802(const UE::MediaCaptureData::FCaptureFrameArgs& Args, FRDGViewableResource* InputResource)
```

Лямбда AST · строки 386–390

```
385 Захват лямбды — []
387 Вызывает check(InputResource->Type == ERDGViewableResourceType::Texture)
388 Объявляет — FRDGTextureRef SourceRGBTexture = static_cast<FRDGTextureRef>(InputResource);
389 Возвращает IsBlockCompressedFormat(SourceRGBTexture->Desc.Format)
```

<a id="sym-456210"></a>

## UE::MediaCapture::FRenderPass::CreateUncompressionPass::__anond0661f300902

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureRenderPass.cpp, строка 392 · function

```
UE::MediaCapture::FRenderPass::CreateUncompressionPass::__anond0661f300902(const UE::MediaCapture::FInitializePassOutputArgs& Args, uint32 FrameId)
```

Лямбда AST · строки 392–410

```
391 Захват лямбды — []
393 Вызывает check(Args.InputResource && Args.InputResource->Type == ERDGViewableResourceType::Texture)
394 Объявляет — FRDGTextureDesc InputResourceDesc = static_cast<FRDGTextureRef>(Args.InputResource)->Desc;
398 Объявляет — EPixelFormat OutputFormat = IsBlockCompressedFormat(InputResourceDesc.Format) ? PF_FloatRGBA : InputResourceDesc.Format;
400 Объявляет — FRDGTextureDesc UncompressedOutputTextureDesc = InputResourceDesc;
401 Вызывает UncompressedOutputTextureDesc.Reset()
402 Записывает в UncompressedOutputTextureDesc.NumMips значение 1
403 Записывает в UncompressedOutputTextureDesc.Flags значение TexCreate_None
404 Обновляет UncompressedOutputTextureDesc.Flags операцией |= с TexCreate_RenderTargetable | TexCreate_ShaderResource | TexCreate_UAV | TexCreate_NoFastClear
405 Записывает в UncompressedOutputTextureDesc.ClearValue значение FClearValueBinding(FLinearColor(0, 0, 0, 0))
406 Записывает в UncompressedOutputTextureDesc.Format значение OutputFormat
408 Объявляет — TRefCountPtr<IPooledRenderTarget> RenderTarget = AllocatePooledTexture(UncompressedOutputTextureDesc, TEXT("MediaCapture Uncompressed Output"));
409 Возвращает RenderTargetResource(MoveTemp(RenderTarget))
```

<a id="sym-456211"></a>

## UE::MediaCapture::FRenderPass::CreateUncompressionPass::__anond0661f300a02

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureRenderPass.cpp, строка 413 · function

```
UE::MediaCapture::FRenderPass::CreateUncompressionPass::__anond0661f300a02(const UE::MediaCaptureData::FCaptureFrameArgs& Args, const TSharedPtr<UE::MediaCaptureData::FCaptureFrame>& CapturingFrame, FRDGViewableResource* InputResource, FRDGViewableResource* OutputResource)
```

Лямбда AST · строки 413–430

```
412 Захват лямбды — []
415 Вызывает check(InputResource->Type == ERDGViewableResourceType::Texture)
417 Объявляет — FRHICopyTextureInfo CopyInfo;
418 Объявляет — FVector2D SizeU;
419 Объявляет — FVector2D SizeV;
420 Вызывает GetCopyInfo(Args, CopyInfo, SizeU, SizeV)
422 Вызывает RDG_EVENT_SCOPE_STAT(Args.GraphBuilder, MediaCapture_Uncompression, "MediaCapture_Uncompression")
423 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UMediaCapture::Uncompression)
425 Объявляет — FBaseRenderPassArgs UncompressionPassArgs;
426 Записывает в UncompressionPassArgs.SourceRGBTexture значение static_cast<FRDGTextureRef>(InputResource)
427 Записывает в UncompressionPassArgs.CopyInfo значение CopyInfo
429 Вызывает AddUncompressionPass(Args, UncompressionPassArgs, OutputResource)
```

<a id="sym-456212"></a>

## UE::MediaCapture::FRenderPass::CreateRenderPasses

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureRenderPass.cpp, строка 436 · function

```
TArray<FRenderPass> UE::MediaCapture::FRenderPass::CreateRenderPasses(const UMediaCapture * MediaCapture)
```

AST · строки 436–463

```
438 Объявляет — TArray<FRenderPass> RenderPasses;
440 Вызывает RenderPasses.Add(CreateUncompressionPass(MediaCapture))
442 Если (MediaCapture->GetDesiredCaptureOptions().ResizeMethod == EMediaCaptureResizeMethod::ResizeInRenderPass)
444   Если (MediaCapture->GetDesiredCaptureOptions().Crop != EMediaCaptureCroppingType::None)
446     Вызывает UE_LOGF(LogMediaIOCore, Warning, "The capture for %ls will not be cropped because ResizeMethod was already set to \'Resize in Render Pass\' and these options are mutually exclusive.", *MediaCapture->GetMediaOutputName())
448   Иначе
450     Вызывает RenderPasses.Add(CreateResamplePass())
454 Если (MediaCapture->GetDesiredCaptureOptions().ColorConversionSettings.IsValid())
456   Вызывает RenderPasses.Add(CreateColorConversionPass(MediaCapture))
460 Вызывает RenderPasses.Add(CreateFormatConversionPass(MediaCapture))
462 Возвращает RenderPasses
```

<a id="sym-456213"></a>

## UE::MediaCapture::FRenderPass::AddConversionPass

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureRenderPass.cpp, строка 465 · function

```
void UE::MediaCapture::FRenderPass::AddConversionPass(const UE::MediaCaptureData::FCaptureFrameArgs & Args,const FConversionPassArgs & ConversionPassArgs,FRDGViewableResource * OutputResource)
```

AST · строки 465–544

```
467 Если (OutputResource->Type == FRDGBuffer::StaticType)
469   Завершает вызов без значения
472 Вызывает check(OutputResource->Type == FRDGTexture::StaticType)
473 Объявляет — FRDGTexture* OutputTexture = static_cast<FRDGTexture*>(OutputResource);
476 Объявляет — bool bRequiresFormatConversion = ConversionPassArgs.bRequiresFormatConversion;
479 Объявляет — const FIntRect ViewRect(ConversionPassArgs.CopyInfo.GetSourceRect());
482 Если (Args.MediaCapture->GetConversionOperation() == EMediaCaptureConversionOperation::NONE && !bRequiresFormatConversion)
484   Вызывает AddCopyTexturePass(Args.GraphBuilder, ConversionPassArgs.SourceRGBTexture, OutputTexture, ConversionPassArgs.CopyInfo)
486 Иначе
489   Объявляет — const bool bDoLinearToSRGB = Args.MediaCapture->GetDesiredCaptureOptions().bApplyLinearToSRGBConversion;
491   Объявляет — FGlobalShaderMap* GlobalShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
492   Объявляет — TShaderMapRef<FScreenPassVS> VertexShader(GlobalShaderMap);
494   Объявляет — const FMatrix& ConversionMatrix = Args.MediaCapture->GetRGBToYUVConversionMatrix();
496   Выбор ветви — switch (Args.MediaCapture->GetConversionOperation())
498     Ветка EMediaCaptureConversionOperation::RGBA8_TO_YUV_8BIT
501       Объявляет — FScreenPassTextureViewport InputViewport(ConversionPassArgs.SourceRGBTexture, ViewRect);
502       Объявляет — FScreenPassTextureViewport OutputViewport(OutputTexture);
503       Объявляет — TShaderMapRef<FRGB8toUYVY8ConvertPS> PixelShader(GlobalShaderMap);
504       Объявляет — FRGB8toUYVY8ConvertPS::FParameters* Parameters = PixelShader->AllocateAndSetParameters(Args.GraphBuilder, ConversionPassArgs.SourceRGBTexture, ConversionMatrix, MediaShaders::YUVOffset8bits, bDoLinearToSRGB, OutputTexture);
505       Вызывает AddDrawScreenPass(Args.GraphBuilder, RDG_EVENT_NAME("RGBToUYVY 8 bit"), FScreenPassViewInfo(), OutputViewport, InputViewport, VertexShader, PixelShader, Parameters)
507       Выходит из ближайшего цикла или switch — break;
508     Ветка EMediaCaptureConversionOperation::RGB10_TO_YUVv210_10BIT
511       Объявляет — const FIntPoint InExtent = FIntPoint((((ConversionPassArgs.SourceRGBTexture->Desc.Extent.X + 47) / 48) * 48), ConversionPassArgs.SourceRGBTexture->Desc.Extent.Y);
511       Операция — ;
512       Объявляет — FScreenPassTextureViewport InputViewport(ConversionPassArgs.SourceRGBTexture, ViewRect);
513       Объявляет — FScreenPassTextureViewport OutputViewport(OutputTexture);
514       Объявляет — TShaderMapRef<FRGB10toYUVv210ConvertPS> PixelShader(GlobalShaderMap);
515       Объявляет — FRGB10toYUVv210ConvertPS::FParameters* Parameters = PixelShader->AllocateAndSetParameters(Args.GraphBuilder, ConversionPassArgs.SourceRGBTexture, ConversionMatrix, MediaShaders::YUVOffset10bits, bDoLinearToSRGB, OutputTexture);
516       Вызывает AddDrawScreenPass(Args.GraphBuilder, RDG_EVENT_NAME("RGBToYUVv210"), FScreenPassViewInfo(), OutputViewport, InputViewport, VertexShader, PixelShader, Parameters)
518       Выходит из ближайшего цикла или switch — break;
519     Ветка EMediaCaptureConversionOperation::INVERT_ALPHA
521     Ветка EMediaCaptureConversionOperation::SET_ALPHA_ONE
523     Ветка EMediaCaptureConversionOperation::NONE
524       Записывает в bRequiresFormatConversion значение true
525     Ветка default
526       Если (bRequiresFormatConversion)
529         Объявляет — FScreenPassTextureViewport InputViewport(ConversionPassArgs.SourceRGBTexture, ViewRect);
530         Объявляет — FScreenPassTextureViewport OutputViewport(OutputTexture);
533         Объявляет — EMediaCaptureConversionOperation MediaConversionOperation = Args.MediaCapture->GetDesiredCaptureOptions().bForceAlphaToOneOnConversion ? EMediaCaptureConversionOperation::SET_ALPHA_ONE : Args.MediaCapture->GetConversionOperation();
534         Объявляет — FModifyAlphaSwizzleRgbaPS::FPermutationDomain PermutationVector;
535         Вызывает PermutationVector.Set<FModifyAlphaSwizzleRgbaPS::FConversionOp>(static_cast<int32>(MediaConversionOperation))
537         Объявляет — TShaderMapRef<FModifyAlphaSwizzleRgbaPS> PixelShader(GlobalShaderMap, PermutationVector);
538         Объявляет — FModifyAlphaSwizzleRgbaPS::FParameters* Parameters = PixelShader->AllocateAndSetParameters(Args.GraphBuilder, ConversionPassArgs.SourceRGBTexture, OutputTexture);
539         Вызывает AddDrawScreenPass(Args.GraphBuilder, RDG_EVENT_NAME("MediaCaptureSwizzle"), FScreenPassViewInfo(), OutputViewport, InputViewport, VertexShader, PixelShader, Parameters)
541       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-456214"></a>

## UE::MediaCapture::FRenderPass::AddUncompressionPass

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureRenderPass.cpp, строка 546 · function

```
void UE::MediaCapture::FRenderPass::AddUncompressionPass(const UE::MediaCaptureData::FCaptureFrameArgs & Args,const FBaseRenderPassArgs & UncompressionPassArgs,FRDGViewableResource * OutputResource)
```

AST · строки 546–558

```
548 Если (OutputResource->Type == FRDGBuffer::StaticType)
550   Завершает вызов без значения
553 Вызывает check(OutputResource->Type == FRDGTexture::StaticType)
554 Объявляет — FRDGTexture* OutputTexture = static_cast<FRDGTexture*>(OutputResource);
557 Вызывает AddDrawTexturePass(Args.GraphBuilder, GetGlobalShaderMap(GMaxRHIFeatureLevel), UncompressionPassArgs.SourceRGBTexture, OutputTexture, FRDGDrawTextureInfo())
```

<a id="sym-456215"></a>

## UE::MediaCapture::FRenderPass::AddTextureResamplePass

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureRenderPass.cpp, строка 560 · function

```
void UE::MediaCapture::FRenderPass::AddTextureResamplePass(const UE::MediaCaptureData::FCaptureFrameArgs & Args,const FBaseRenderPassArgs & ConversionPassArgs,FRDGViewableResource * OutputTexture)
```

AST · строки 560–570

```
563 Вызывает check(OutputTexture->Type == ERDGViewableResourceType::Texture)
565 Объявляет — const FIntRect ViewRect(ConversionPassArgs.CopyInfo.GetSourceRect());
567 Вызывает RDG_EVENT_SCOPE_STAT(Args.GraphBuilder, MediaCapture_Resample, "MediaCapture_Resample")
569 Вызывает MediaCapture::Resample::AddResamplePass(Args.GraphBuilder, FScreenPassTexture(ConversionPassArgs.SourceRGBTexture), (FRDGTextureRef)OutputTexture)
```

<a id="sym-456216"></a>

## UE::MediaCapture::FRenderPipeline::FRenderPipeline

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureRenderPass.cpp, строка 572 · function

```
UE::MediaCapture::FRenderPipeline::FRenderPipeline(UMediaCapture * InMediaCapture)
```

AST · строки 572–576

```
573 Инициализирует — : MediaCapture(InMediaCapture)
575 Записывает в RenderPasses значение FRenderPass::CreateRenderPasses(InMediaCapture)
```

<a id="sym-456217"></a>

## UE::MediaCapture::FRenderPipeline::AddPass

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureRenderPass.cpp, строка 578 · function

```
void UE::MediaCapture::FRenderPipeline::AddPass(const FRenderPass & InPass,const FName & AfterPass)
```

AST · строки 578–586

```
580 Объявляет — int32 Index = RenderPasses.IndexOfByPredicate([&AfterPass](const FRenderPass& RenderPass) { return RenderPass.Name == AfterPass; });
585 Вызывает RenderPasses.Insert(InPass, Index + 1)
```

<a id="sym-456218"></a>

## UE::MediaCapture::FRenderPipeline::AddPass::__anond0661f300b02

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureRenderPass.cpp, строка 581 · function

```
UE::MediaCapture::FRenderPipeline::AddPass::__anond0661f300b02(const FRenderPass& RenderPass)
```

Лямбда AST · строки 581–583

```
580 Захват лямбды — [&AfterPass]
582 Возвращает RenderPass.Name == AfterPass
```

<a id="sym-456219"></a>

## UE::MediaCapture::FRenderPipeline::InitializeResources_RenderThread

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureRenderPass.cpp, строка 588 · function

```
void UE::MediaCapture::FRenderPipeline::InitializeResources_RenderThread(const TSharedPtr<MediaCaptureData::FCaptureFrame> & CapturingFrame,FRDGBuilder & GraphBuilder,FRDGTextureRef InputResource) const
```

AST · строки 588–613

```
590 Если (CapturingFrame->bMediaCaptureActive)
592   Объявляет — FInitializePassOutputArgs InitializePassOutputArgs;
593   Записывает в InitializePassOutputArgs.MediaCapture значение MediaCapture
594   Записывает в InitializePassOutputArgs.InputResource значение InputResource
596   Объявляет — UE::MediaCapture::FRenderPassFrameResources RenderPassResources;
598   Перебор — for (const FRenderPass& RenderPass : RenderPasses)
601     Вызывает InitializePassOutputResource(RenderPassResources, CapturingFrame->FrameId, InitializePassOutputArgs, RenderPass)
602     Объявляет — FRDGViewableResource* OutputResource = RegisterPassOutputResource(RenderPassResources, GraphBuilder, RenderPass);
604     Вызывает check(OutputResource)
607     Записывает в InitializePassOutputArgs.InputResource значение OutputResource
610   Записывает в RenderPassResources.LastRenderPassName значение RenderPasses.Last().Name
611   Записывает в CapturingFrame->RenderPassResources значение MoveTemp(RenderPassResources)
```

<a id="sym-456220"></a>

## UE::MediaCapture::FRenderPipeline::ExecutePasses_RenderThread

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureRenderPass.cpp, строка 615 · function

```
FRDGViewableResource * UE::MediaCapture::FRenderPipeline::ExecutePasses_RenderThread(const UE::MediaCaptureData::FCaptureFrameArgs & Args,const TSharedPtr<MediaCaptureData::FCaptureFrame> & CapturingFrame,FRDGBuilder & GraphBuilder,FRDGTextureRef InputRGBTexture) const
```

AST · строки 615–648

```
617 Объявляет — FRDGViewableResource* PreviousOutput = InputRGBTexture;
619 Если (CapturingFrame->bMediaCaptureActive)
621   Перебор — for (const UE::MediaCapture::FRenderPass& RenderPass : RenderPasses)
624     Если (!CapturingFrame->HasValidResource())
626       Вызывает UE_LOGF(LogMediaIOCore, Error, "The capture will stop for '%ls'. A capture frame had an invalid render resource.", *MediaCapture->GetMediaOutputName())
627       Возвращает PreviousOutput
632     Объявляет — bool bExecutePass = true;
633     Если (RenderPass.ShouldExecutePassDelegate.IsBound())
635       Записывает в bExecutePass значение RenderPass.ShouldExecutePassDelegate.Execute(Args, PreviousOutput)
638     Если (bExecutePass)
640       Объявляет — FRDGViewableResource* PassOutput = RegisterPassOutputResource(CapturingFrame->RenderPassResources, GraphBuilder, RenderPass);
641       Вызывает RenderPass.ExecutePassDelegate.Execute(Args, CapturingFrame, PreviousOutput, PassOutput)
642       Записывает в PreviousOutput значение PassOutput
647 Возвращает PreviousOutput
```

<a id="sym-456221"></a>

## UE::MediaCapture::UE::MediaCapture::FRenderPipeline::InitializePassOutputResource

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureRenderPass.cpp, строка 650 · function

```
void UE::MediaCapture::UE::MediaCapture::FRenderPipeline::InitializePassOutputResource(UE::MediaCapture::FRenderPassFrameResources & InOutFrameResources,int32 InFrameId,FInitializePassOutputArgs InArgs,const FRenderPass & InRenderPass)
```

Границы Ctags · строки 650–665

```
652 Если (InRenderPass.InitializePassOutputDelegate.IsBound())
654   Если (InRenderPass.OutputType == ERDGViewableResourceType::Texture && !InOutFrameResources.PassTextureOutputs.Contains(InRenderPass.Name))
656     Объявляет — TRefCountPtr<IPooledRenderTarget> RenderTarget = InRenderPass.InitializePassOutputDelegate.Execute(InArgs, InFrameId).Get<TRefCountPtr<IPooledRenderTarget>>();
657     Вызывает InOutFrameResources.PassTextureOutputs.Add(InRenderPass.Name, MoveTemp(RenderTarget))
659   Иначе
659     Если (InRenderPass.OutputType == ERDGViewableResourceType::Buffer && !InOutFrameResources.PassBufferOutputs.Contains(InRenderPass.Name))
661       Объявляет — TRefCountPtr<FRDGPooledBuffer> PooledBuffer = InRenderPass.InitializePassOutputDelegate.Execute(InArgs, InFrameId).Get<TRefCountPtr<FRDGPooledBuffer>>();
662       Вызывает InOutFrameResources.PassBufferOutputs.Add(InRenderPass.Name, MoveTemp(PooledBuffer))
```

<a id="sym-456222"></a>

## UE::MediaCapture::UE::MediaCapture::FRenderPipeline::RegisterPassOutputResource

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureRenderPass.cpp, строка 667 · function

```
FRDGViewableResource * UE::MediaCapture::UE::MediaCapture::FRenderPipeline::RegisterPassOutputResource(const UE::MediaCapture::FRenderPassFrameResources & InFrameResources,FRDGBuilder & InRDGBuilder,const UE::MediaCapture::FRenderPass & InRenderPass)
```

Границы Ctags · строки 667–679

```
669 Если (InRenderPass.OutputType == ERDGViewableResourceType::Texture)
671   Объявляет — const TRefCountPtr<IPooledRenderTarget>& RT = InFrameResources.PassTextureOutputs[InRenderPass.Name];
672   Возвращает InRDGBuilder.RegisterExternalTexture(RT, RT->GetDesc().DebugName)
674 Иначе
676   Объявляет — const TRefCountPtr<FRDGPooledBuffer>& Buffer = InFrameResources.PassBufferOutputs[InRenderPass.Name];
677   Возвращает InRDGBuilder.RegisterExternalBuffer(Buffer, Buffer->GetName())
```

<a id="sym-456223"></a>

## UE::MediaCapture::FRenderPass::CreateRenderPasses

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureRenderPass.h, строка 64 · prototype

```
TArray<FRenderPass> UE::MediaCapture::FRenderPass::CreateRenderPasses(const UMediaCapture * MediaCapture)
```

[Разбор связанной реализации](symbols-0457.md#sym-456212)

Комментарий исходника

```
Create media capture render passes based on media capture settings.
```

<a id="sym-456224"></a>

## UE::MediaCapture::FRenderPass::AddTextureResamplePass

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureRenderPass.h, строка 66 · prototype

```
void UE::MediaCapture::FRenderPass::AddTextureResamplePass(const UE::MediaCaptureData::FCaptureFrameArgs & Args,const FBaseRenderPassArgs & ConversionPassArgs,FRDGViewableResource * OutputTexture)
```

[Разбор связанной реализации](symbols-0457.md#sym-456215)

Комментарий исходника

```
Add a texture Resample/upsample pass to the graph builder.
```

<a id="sym-456225"></a>

## UE::MediaCapture::FRenderPass::AddColorConversionPass

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureRenderPass.h, строка 68 · prototype

```
void UE::MediaCapture::FRenderPass::AddColorConversionPass(const UE::MediaCaptureData::FCaptureFrameArgs & Args,const TSharedPtr<UE::MediaCaptureData::FCaptureFrame> CapturingFrame,const FColorConversionPassArgs & ConversionPassArgs,FRDGViewableResource * OutputResource)
```

[Разбор связанной реализации](symbols-0457.md#sym-456197)

Комментарий исходника

```
Add a color conversion pass to the graph builder.
```

<a id="sym-456226"></a>

## UE::MediaCapture::FRenderPass::AddConversionPass

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureRenderPass.h, строка 70 · prototype

```
void UE::MediaCapture::FRenderPass::AddConversionPass(const UE::MediaCaptureData::FCaptureFrameArgs & Args,const FConversionPassArgs & ConversionPassArgs,FRDGViewableResource * OutputResource)
```

[Разбор связанной реализации](symbols-0457.md#sym-456213)

Комментарий исходника

```
Add a format conversion pass to the graph builder.
```

<a id="sym-456227"></a>

## UE::MediaCapture::FRenderPass::AddUncompressionPass

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureRenderPass.h, строка 72 · prototype

```
void UE::MediaCapture::FRenderPass::AddUncompressionPass(const UE::MediaCaptureData::FCaptureFrameArgs & Args,const FBaseRenderPassArgs & UncompressionPassArgs,FRDGViewableResource * OutputResource)
```

[Разбор связанной реализации](symbols-0457.md#sym-456214)

Комментарий исходника

```
Add a pass to uncompress a compressed texture into a proper uncompressed format (currently PF_FloatRGBA)
```

<a id="sym-456228"></a>

## UE::MediaCapture::FRenderPass::DECLARE_DELEGATE_RetVal_TwoParams

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureRenderPass.h, строка 75 · prototype

```
UE::MediaCapture::FRenderPass::DECLARE_DELEGATE_RetVal_TwoParams(TRDGResource,FInitializePassOutput,const UE::MediaCapture::FInitializePassOutputArgs &,uint32)
```

Явное объявление · строки 75–75

```
Объявляет одноадресный делегат. Аргументы объявления — (TRDGResource,FInitializePassOutput,const UE::MediaCapture::FInitializePassOutputArgs &,uint32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-456229"></a>

## UE::MediaCapture::FRenderPass::DECLARE_DELEGATE_FourParams

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureRenderPass.h, строка 82 · prototype

```
UE::MediaCapture::FRenderPass::DECLARE_DELEGATE_FourParams(FExecutePass,const UE::MediaCaptureData::FCaptureFrameArgs &,const TSharedPtr<UE::MediaCaptureData::FCaptureFrame>,FRDGViewableResource *,FRDGViewableResource *)
```

Явное объявление · строки 82–82

```
Объявляет одноадресный делегат. Аргументы объявления — (FExecutePass,const UE::MediaCaptureData::FCaptureFrameArgs &,const TSharedPtr<UE::MediaCaptureData::FCaptureFrame>,FRDGViewableResource *,FRDGViewableResource *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:75  UE_PRIVATE_DECLARE_DELEGATE( DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-456230"></a>

## UE::MediaCapture::FRenderPass::DECLARE_DELEGATE_RetVal_TwoParams

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureRenderPass.h, строка 92 · prototype

```
UE::MediaCapture::FRenderPass::DECLARE_DELEGATE_RetVal_TwoParams(bool,FShouldExecutePass,const UE::MediaCaptureData::FCaptureFrameArgs &,FRDGViewableResource *)
```

Явное объявление · строки 92–92

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FShouldExecutePass,const UE::MediaCaptureData::FCaptureFrameArgs &,FRDGViewableResource *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-456231"></a>

## UE::MediaCapture::FRenderPass::CreateColorConversionPass

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureRenderPass.h, строка 103 · prototype

```
FRenderPass UE::MediaCapture::FRenderPass::CreateColorConversionPass(const UMediaCapture * MediaCapture)
```

[Разбор связанной реализации](symbols-0457.md#sym-456201)

Комментарий исходника

```
Creates a color conversion pass.
```

<a id="sym-456232"></a>

## UE::MediaCapture::FRenderPass::CreateResamplePass

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureRenderPass.h, строка 105 · prototype

```
FRenderPass UE::MediaCapture::FRenderPass::CreateResamplePass()
```

[Разбор связанной реализации](symbols-0457.md#sym-456198)

Комментарий исходника

```
Creates a resampling pass.
```

<a id="sym-456233"></a>

## UE::MediaCapture::FRenderPass::CreateFormatConversionPass

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureRenderPass.h, строка 107 · prototype

```
FRenderPass UE::MediaCapture::FRenderPass::CreateFormatConversionPass(const UMediaCapture * MediaCapture)
```

[Разбор связанной реализации](symbols-0457.md#sym-456203)

Комментарий исходника

```
Creates a format conversion pass according to the capture settings.
```

<a id="sym-456234"></a>

## UE::MediaCapture::FRenderPass::CreateUncompressionPass

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureRenderPass.h, строка 109 · prototype

```
FRenderPass UE::MediaCapture::FRenderPass::CreateUncompressionPass(const UMediaCapture * MediaCapture)
```

[Разбор связанной реализации](symbols-0457.md#sym-456208)

Комментарий исходника

```
Creates an uncompression pass according to the capture settings.
```

<a id="sym-456235"></a>

## UE::MediaCapture::RenderTargetResource

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureRenderPass.h, строка 113 · function

```
FRenderPass::TRDGResource UE::MediaCapture::RenderTargetResource(TRefCountPtr<IPooledRenderTarget> && RenderTarget)
```

AST · строки 113–116

```
115 Возвращает FRenderPass::TRDGResource(TInPlaceType<TRefCountPtr<IPooledRenderTarget>>(), MoveTemp(RenderTarget))
```

<a id="sym-456236"></a>

## UE::MediaCapture::BufferResource

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureRenderPass.h, строка 119 · function

```
FRenderPass::TRDGResource UE::MediaCapture::BufferResource(TRefCountPtr<FRDGPooledBuffer> && Buffer)
```

AST · строки 119–122

```
121 Возвращает FRenderPass::TRDGResource(TInPlaceType<TRefCountPtr<FRDGPooledBuffer>>(), MoveTemp(Buffer))
```

<a id="sym-456237"></a>

## UE::MediaCapture::InitializeColorConversionPassOutputTexture

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureRenderPass.h, строка 125 · prototype

```
FRenderPass::TRDGResource UE::MediaCapture::InitializeColorConversionPassOutputTexture(const FInitializePassOutputArgs & Args,uint32 FrameId)
```

[Разбор связанной реализации](symbols-0457.md#sym-456195)

Комментарий исходника

```
Creates the necessary render target for the color conversion pass.
```

<a id="sym-456238"></a>

## UE::MediaCapture::InitializeResamplePassOutputTexture

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureRenderPass.h, строка 128 · prototype

```
FRenderPass::TRDGResource UE::MediaCapture::InitializeResamplePassOutputTexture(const FInitializePassOutputArgs & Args,uint32 FrameId)
```

[Разбор связанной реализации](symbols-0457.md#sym-456196)

Комментарий исходника

```
Creates the necessary render target for the Resample pass.
```

<a id="sym-456239"></a>

## UE::MediaCapture::FRenderPassFrameResources::GetLastRenderTarget

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureRenderPass.h, строка 134 · function

```
TRefCountPtr<IPooledRenderTarget> UE::MediaCapture::FRenderPassFrameResources::GetLastRenderTarget() const
```

Возвращает результат PassTextureOutputs.FindRef с аргументами LastRenderPassName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–137

```
136 Возвращает PassTextureOutputs.FindRef(LastRenderPassName)
```

<a id="sym-456240"></a>

## UE::MediaCapture::FRenderPassFrameResources::GetLastBuffer

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureRenderPass.h, строка 140 · function

```
TRefCountPtr<FRDGPooledBuffer> UE::MediaCapture::FRenderPassFrameResources::GetLastBuffer() const
```

Возвращает результат PassBufferOutputs.FindRef с аргументами LastRenderPassName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 140–143

```
142 Возвращает PassBufferOutputs.FindRef(LastRenderPassName)
```

<a id="sym-456241"></a>

## UE::MediaCapture::FRenderPassFrameResources::GetFinalRDGResource

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureRenderPass.h, строка 146 · function

```
FRDGViewableResource * UE::MediaCapture::FRenderPassFrameResources::GetFinalRDGResource(FRDGBuilder & GraphBuilder) const
```

AST · строки 146–157

```
148 Если (const TRefCountPtr<IPooledRenderTarget> FinalRT = GetLastRenderTarget())
150   Возвращает GraphBuilder.RegisterExternalTexture(FinalRT, FinalRT->GetDesc().DebugName)
152 Иначе
152   Если (const TRefCountPtr<FRDGPooledBuffer> FinalBuffer = GetLastBuffer())
154     Возвращает GraphBuilder.RegisterExternalBuffer(FinalBuffer, FinalBuffer->GetName())
156 Возвращает nullptr
```

<a id="sym-456242"></a>

## UE::MediaCapture::FRenderPipeline::FRenderPipeline

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureRenderPass.h, строка 174 · prototype

```
UE::MediaCapture::FRenderPipeline::FRenderPipeline(UMediaCapture * InMediaCapture)
```

[Разбор связанной реализации](symbols-0457.md#sym-456216)

<a id="sym-456243"></a>

## UE::MediaCapture::FRenderPipeline::AddPass

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureRenderPass.h, строка 177 · prototype

```
void UE::MediaCapture::FRenderPipeline::AddPass(const FRenderPass & InPass,const FName & AfterPass=NAME_None)
```

[Разбор связанной реализации](symbols-0457.md#sym-456217)

Комментарий исходника

```
Adds a render pass to the media capture render pipeline, optionally positioning it after the pass with the specified name
```

<a id="sym-456244"></a>

## UE::MediaCapture::FRenderPipeline::InitializeResources_RenderThread

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureRenderPass.h, строка 180 · prototype

```
void UE::MediaCapture::FRenderPipeline::InitializeResources_RenderThread(const TSharedPtr<MediaCaptureData::FCaptureFrame> & CapturingFrame,FRDGBuilder & GraphBuilder,FRDGTextureRef InputResource) const
```

[Разбор связанной реализации](symbols-0457.md#sym-456219)

Комментарий исходника

```
Initialize and register render pass resources for a given capture frame.
```

<a id="sym-456245"></a>

## UE::MediaCapture::FRenderPipeline::ExecutePasses_RenderThread

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureRenderPass.h, строка 186 · prototype

```
FRDGViewableResource * UE::MediaCapture::FRenderPipeline::ExecutePasses_RenderThread(const UE::MediaCaptureData::FCaptureFrameArgs & Args,const TSharedPtr<MediaCaptureData::FCaptureFrame> & CapturingFrame,FRDGBuilder & GraphBuilder,FRDGTextureRef InputRGBTexture) const
```

[Разбор связанной реализации](symbols-0457.md#sym-456220)

Комментарий исходника

```
Execute passes in the pipeline.
@return The final output generated by the render pipeline.
```

<a id="sym-456246"></a>

## UE::MediaCapture::FRenderPipeline::GetLastPassName

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureRenderPass.h, строка 189 · function

```
FName UE::MediaCapture::FRenderPipeline::GetLastPassName() const
```

AST · строки 189–196

```
191 Если (RenderPasses.Num())
193   Возвращает RenderPasses.Last().Name
195 Возвращает NAME_None
```

<a id="sym-456247"></a>

## UE::MediaCapture::FRenderPipeline::InitializePassOutputResource

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureRenderPass.h, строка 200 · prototype

```
void UE::MediaCapture::FRenderPipeline::InitializePassOutputResource(UE::MediaCapture::FRenderPassFrameResources & InOutFrameResources,int32 InFrameId,FInitializePassOutputArgs InArgs,const FRenderPass & InRenderPass)
```

Комментарий исходника

```
Initialize render pass resources for a given capture frame.
```

<a id="sym-456248"></a>

## UE::MediaCapture::FRenderPipeline::RegisterPassOutputResource

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureRenderPass.h, строка 202 · prototype

```
FRDGViewableResource * UE::MediaCapture::FRenderPipeline::RegisterPassOutputResource(const UE::MediaCapture::FRenderPassFrameResources & InFrameResources,FRDGBuilder & InRDGBuilder,const UE::MediaCapture::FRenderPass & InRenderPass)
```

Комментарий исходника

```
Register a render pass' resources with the render graph builder. Calling this multiple times will simply return the (already) registered resource.
```

<a id="sym-456249"></a>

## FMediaCaptureSceneViewExtension::FMediaCaptureSceneViewExtension

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureSceneViewExtension.h, строка 28 · function

```
FMediaCaptureSceneViewExtension::FMediaCaptureSceneViewExtension(const FAutoRegister & InAutoRegister,UMediaCapture * InMediaCapture,EMediaCapturePhase InCapturePhase,int32 InPriority,FRenderTarget * InRenderTarget)
```

AST · строки 28–35

```
29 Инициализирует — : FSceneViewExtensionBase(InAutoRegister) , WeakCapture(InMediaCapture) , CapturePhase(InCapturePhase) , Priority(InPriority) , CurrentRenderTarget(InRenderTarget)
34 Пустое тело функции.
```

<a id="sym-456250"></a>

## FMediaCaptureSceneViewExtension::GetPriority

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureSceneViewExtension.h, строка 38 · function

```
int32 FMediaCaptureSceneViewExtension::GetPriority() const
```

AST · строки 38–41

```
40 Возвращает Priority
```

<a id="sym-456251"></a>

## FMediaCaptureSceneViewExtension::SetupView

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureSceneViewExtension.h, строка 43 · function

```
void FMediaCaptureSceneViewExtension::SetupView(FSceneViewFamily & InViewFamily,FSceneView & InView)
```

AST · строки 43–73

```
45 Если (bValidPhase && CurrentRenderTarget == InView.Family->RenderTarget)
48   Если (InView.GetFeatureLevel() >= ERHIFeatureLevel::SM5)
50     Записывает в bPostProcessingEnabled значение InView.Family->EngineShowFlags.PostProcessing && !InView.Family->EngineShowFlags.VisualizeDistanceFieldAO && !InView.Family->EngineShowFlags.VisualizeShadingModels && !InView.Family->EngineShowFlags.VisualizeVolumetricCloudConservativeDensity && !InView.Family->EngineShowFlags.VisualizeVolumetricCloudEmptySpaceSkipping && !InView.Family->EngineShowFlags.ShaderComplexity
58   Иначе
60     Записывает в bPostProcessingEnabled значение InView.Family->EngineShowFlags.PostProcessing && !InView.Family->EngineShowFlags.ShaderComplexity && IsMobileHDR()
63   Если (CapturePhase != EMediaCapturePhase::BeforePostProcessing && CapturePhase != EMediaCapturePhase::EndFrame && CapturePhase != EMediaCapturePhase::PostRender)
65     Если (!bPostProcessingEnabled)
67       Записывает в LastErrorMessage значение TEXT("Media Capture will not work since it is scheduled in a post processing phase and post processing is not enabled.")
68       Вызывает UE_LOGF(LogMediaIOCore, Warning, "%ls", *LastErrorMessage)
69       Записывает в bValidPhase значение false
```

<a id="sym-456252"></a>

## FMediaCaptureSceneViewExtension::SubscribeToPostProcessingPass

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureSceneViewExtension.h, строка 75 · function

```
void FMediaCaptureSceneViewExtension::SubscribeToPostProcessingPass(EPostProcessingPass PassId,const FSceneView & InView,FAfterPassCallbackDelegateArray & InOutPassCallbacks,bool bIsPassEnabled)
```

AST · строки 75–87

```
77 Если (CurrentRenderTarget == InView.Family->RenderTarget)
79   Если ((CapturePhase == EMediaCapturePhase::AfterMotionBlur && PassId == EPostProcessingPass::MotionBlur) || (CapturePhase == EMediaCapturePhase::AfterToneMap && PassId == EPostProcessingPass::Tonemap) || (CapturePhase == EMediaCapturePhase::AfterFXAA && PassId == EPostProcessingPass::FXAA) || (CapturePhase == EMediaCapturePhase::BeforePostProcessing && PassId == EPostProcessingPass::SSRInput))
84     Вызывает InOutPassCallbacks.Add(FAfterPassCallbackDelegate::CreateSP(this, &FMediaCaptureSceneViewExtension::PostProcessCallback_RenderThread))
```

<a id="sym-456253"></a>

## FMediaCaptureSceneViewExtension::IsActiveThisFrame_Internal

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureSceneViewExtension.h, строка 89 · function

```
bool FMediaCaptureSceneViewExtension::IsActiveThisFrame_Internal(const FSceneViewExtensionContext & Context) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 89–92

```
91 Возвращает true
```

<a id="sym-456254"></a>

## FMediaCaptureSceneViewExtension::PostRenderView_RenderThread

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureSceneViewExtension.h, строка 94 · function

```
void FMediaCaptureSceneViewExtension::PostRenderView_RenderThread(FRDGBuilder & GraphBuilder,FSceneView & InView)
```

AST · строки 94–108

```
96 Если (CapturePhase == EMediaCapturePhase::PostRender && CurrentRenderTarget == InView.Family->RenderTarget)
98   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MediaCaptureExtensionCallback)
100   Объявляет — FTextureRHIRef RenderTarget = InView.Family->RenderTarget->GetRenderTargetTexture();
102   Вызывает RDG_EVENT_SCOPE(GraphBuilder, "MediaCaptureSceneExtension")
103   Если (WeakCapture.IsValid())
105     Вызывает WeakCapture->TryCaptureImmediate_RenderThread(GraphBuilder, RenderTarget, InView.UnscaledViewRect)
```

<a id="sym-456255"></a>

## FMediaCaptureSceneViewExtension::PostProcessCallback_RenderThread

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureSceneViewExtension.h, строка 111 · function

```
FScreenPassTexture FMediaCaptureSceneViewExtension::PostProcessCallback_RenderThread(FRDGBuilder & GraphBuilder,const FSceneView & View,const FPostProcessMaterialInputs & InOutInputs)
```

AST · строки 111–133

```
113 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MediaCaptureExtensionCallback)
115 Объявляет — FScreenPassTexture SceneColor = FScreenPassTexture::CopyFromSlice(GraphBuilder, InOutInputs.GetInput(EPostProcessMaterialInput::SceneColor));
116 Вызывает check(SceneColor.IsValid())
118 Если (FRDGTextureRef TextureRef = SceneColor.Texture)
120   Вызывает RDG_EVENT_SCOPE(GraphBuilder, "MediaCaptureSceneExtension")
121   Если (WeakCapture.IsValid())
123     Объявляет — bool bCaptureSucceeded = WeakCapture->TryCaptureImmediate_RenderThread(GraphBuilder, TextureRef, SceneColor.ViewRect);
124     Если (!bCaptureSucceeded)
126       Записывает в LastErrorMessage значение TEXT("Failed to capture resource.")
127       Вызывает UE_LOGF(LogMediaIOCore, VeryVerbose, "%ls", *LastErrorMessage)
132 Возвращает InOutInputs.ReturnUntouchedSceneColorForPostProcessing(GraphBuilder)
```

<a id="sym-456256"></a>

## FMediaCaptureSceneViewExtension::IsValid

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureSceneViewExtension.h, строка 135 · function

```
bool FMediaCaptureSceneViewExtension::IsValid() const
```

AST · строки 135–138

```
137 Возвращает bValidPhase
```

<a id="sym-456257"></a>

## UE::MediaCapture::Private::ValidateSize

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureSources.inl, строка 23 · function

```
bool UE::MediaCapture::Private::ValidateSize(const FIntPoint TargetSize,const FIntPoint & DesiredSize,const FMediaCaptureOptions & CaptureOptions,const bool bCurrentlyCapturing)
```

AST · строки 23–63

```
25 Если (CaptureOptions.Crop == EMediaCaptureCroppingType::None)
27   Если (DesiredSize.X != TargetSize.X || DesiredSize.Y != TargetSize.Y)
29     Вызывает UE_LOGF(LogMediaIOCore, Error, "Can not %ls the capture. The Render Target size doesn't match with the requested size. SceneViewport: %d,%d  MediaOutput: %d,%d" , bCurrentlyCapturing ? TEXT("continue") : TEXT("start") , TargetSize.X, TargetSize.Y , DesiredSize.X, DesiredSize.Y)
33     Возвращает false
36 Иначе
38   Объявляет — FIntPoint StartCapturePoint = FIntPoint::ZeroValue;
39   Если (CaptureOptions.Crop == EMediaCaptureCroppingType::Custom)
41     Если (CaptureOptions.CustomCapturePoint.X < 0 || CaptureOptions.CustomCapturePoint.Y < 0)
43       Вызывает UE_LOGF(LogMediaIOCore, Error, "Can not %ls the capture. The start capture point is negatif. Start Point: %d,%d" , bCurrentlyCapturing ? TEXT("continue") : TEXT("start") , StartCapturePoint.X, StartCapturePoint.Y)
46       Возвращает false
48     Записывает в StartCapturePoint значение CaptureOptions.CustomCapturePoint
51   Если (DesiredSize.X + StartCapturePoint.X > TargetSize.X || DesiredSize.Y + StartCapturePoint.Y > TargetSize.Y)
53     Вызывает UE_LOGF(LogMediaIOCore, Error, "Can not %ls the capture. The Render Target size is too small for the requested cropping options. SceneViewport: %d,%d  MediaOutput: %d,%d Start Point: %d,%d" , bCurrentlyCapturing ? TEXT("continue") : TEXT("start") , TargetSize.X, TargetSize.Y , DesiredSize.X, DesiredSize.Y , StartCapturePoint.X, StartCapturePoint.Y)
58     Возвращает false
62 Возвращает true
```

<a id="sym-456258"></a>

## UE::MediaCapture::Private::ValidateSceneViewport

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureSources.inl, строка 65 · function

```
bool UE::MediaCapture::Private::ValidateSceneViewport(const TSharedPtr<FSceneViewport> & SceneViewport,const FMediaCaptureOptions & CaptureOptions,const FIntPoint & DesiredSize,const EPixelFormat DesiredPixelFormat,const bool bCurrentlyCapturing)
```

AST · строки 65–102

```
67 Если (!SceneViewport.IsValid())
69   Вызывает UE_LOGF(LogMediaIOCore, Error, "Can not %ls the capture. The Scene Viewport is invalid." , bCurrentlyCapturing ? TEXT("continue") : TEXT("start"))
71   Возвращает false
74 Объявляет — const FIntPoint SceneViewportSize = SceneViewport->GetRenderTargetTextureSizeXY();
75 Если (CaptureOptions.ResizeMethod != EMediaCaptureResizeMethod::ResizeInRenderPass && !ValidateSize(SceneViewportSize, DesiredSize, CaptureOptions, bCurrentlyCapturing))
77   Возвращает false
80 Объявляет — static const auto CVarDefaultBackBufferPixelFormat = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.DefaultBackBufferPixelFormat"));
81 Объявляет — EPixelFormat SceneTargetFormat = EDefaultBackBufferPixelFormat::Convert2PixelFormat(EDefaultBackBufferPixelFormat::FromInt(CVarDefaultBackBufferPixelFormat->GetValueOnGameThread()));
82 Если (DesiredPixelFormat != SceneTargetFormat)
84   Если (!UMediaCapture::GetSupportedRgbaSwizzleFormats().Contains(SceneTargetFormat) || !CaptureOptions.bConvertToDesiredPixelFormat)
86     Вызывает UE_LOGF(LogMediaIOCore, Error, "Can not %ls the capture. The Render Target pixel format doesn't match with the requested pixel format. %lsRenderTarget: %ls MediaOutput: %ls" , bCurrentlyCapturing ? TEXT("continue") : TEXT("start") , (UMediaCapture::GetSupportedRgbaSwizzleFormats().Contains(SceneTargetFormat) && !CaptureOptions.bConvertToDesiredPixelFormat) ? TEXT("Please enable \"Convert To Desired Pixel Format\" option in Media Capture settings") : TEXT("") , GetPixelFormatString(SceneTargetFormat) , GetPixelFormatString(DesiredPixelFormat))
91     Возвращает false
93   Иначе
95     Вызывает UE_LOGF(LogMediaIOCore, Warning, "The Render Target pixel format doesn't match with the requested pixel format. Render target will be automatically converted. This could have a slight performance impact. RenderTarget: %ls MediaOutput: %ls" , GetPixelFormatString(SceneTargetFormat) , GetPixelFormatString(DesiredPixelFormat))
101 Возвращает true
```

<a id="sym-456259"></a>

## UE::MediaCapture::Private::ValidateTextureRenderTarget2D

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureSources.inl, строка 104 · function

```
bool UE::MediaCapture::Private::ValidateTextureRenderTarget2D(const UTextureRenderTarget2D * InRenderTarget2D,const FMediaCaptureOptions & CaptureOptions,const FIntPoint & DesiredSize,const EPixelFormat DesiredPixelFormat,const bool bCurrentlyCapturing)
```

AST · строки 104–138

```
106 Если (InRenderTarget2D == nullptr)
108   Вызывает UE_LOGF(LogMediaIOCore, Error, "Couldn't %ls the capture. The Render Target is invalid." , bCurrentlyCapturing ? TEXT("continue") : TEXT("start"))
110   Возвращает false
113 Если (CaptureOptions.ResizeMethod != EMediaCaptureResizeMethod::ResizeInRenderPass && !ValidateSize(FIntPoint(InRenderTarget2D->SizeX, InRenderTarget2D->SizeY), DesiredSize, CaptureOptions, bCurrentlyCapturing))
115   Возвращает false
118 Если (DesiredPixelFormat != InRenderTarget2D->GetFormat())
120   Если (!UMediaCapture::GetSupportedRgbaSwizzleFormats().Contains(InRenderTarget2D->GetFormat()) || !CaptureOptions.bConvertToDesiredPixelFormat)
122     Вызывает UE_LOGF(LogMediaIOCore, Error, "Can not %ls the capture. The Render Target pixel format doesn't match with the requested pixel format. %lsRenderTarget: %ls MediaOutput: %ls" , bCurrentlyCapturing ? TEXT("continue") : TEXT("start") , (UMediaCapture::GetSupportedRgbaSwizzleFormats().Contains(InRenderTarget2D->GetFormat()) && !CaptureOptions.bConvertToDesiredPixelFormat) ? TEXT("Please enable \"Convert To Desired Pixel Format\" option in Media Capture settings. ") : TEXT("") , GetPixelFormatString(InRenderTarget2D->GetFormat()) , GetPixelFormatString(DesiredPixelFormat))
127     Возвращает false
129   Иначе
131     Вызывает UE_LOGF(LogMediaIOCore, Warning, "The Render Target pixel format doesn't match with the requested pixel format. Render target will be automatically converted. This could have a slight performance impact. RenderTarget: %ls MediaOutput: %ls" , GetPixelFormatString(InRenderTarget2D->GetFormat()) , GetPixelFormatString(DesiredPixelFormat))
137 Возвращает true
```

<a id="sym-456260"></a>

## UE::MediaCapture::Private::ValidateMediaTexture

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureSources.inl, строка 140 · function

```
bool UE::MediaCapture::Private::ValidateMediaTexture(const UMediaTexture * InMediaTexture,const FMediaCaptureOptions & CaptureOptions,const FIntPoint & TransformedMediaTextureSize,const FIntPoint & DesiredSize,const EPixelFormat DesiredPixelFormat,const bool bCurrentlyCapturing)
```

AST · строки 140–155

```
142 Если (InMediaTexture == nullptr)
144   Вызывает UE_LOGF(LogMediaIOCore, Error, "Couldn't %ls the capture. The Media Texture is invalid." , bCurrentlyCapturing ? TEXT("continue") : TEXT("start"))
146   Возвращает false
149 Если (CaptureOptions.ResizeMethod != EMediaCaptureResizeMethod::ResizeInRenderPass && !ValidateSize(TransformedMediaTextureSize, DesiredSize, CaptureOptions, bCurrentlyCapturing))
151   Возвращает false
154 Возвращает true
```

<a id="sym-456261"></a>

## UE::MediaCapture::Private::FCaptureSource::FCaptureSource

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureSources.inl, строка 166 · function

```
UE::MediaCapture::Private::FCaptureSource::FCaptureSource(UMediaCapture * InMediaCapture,FMediaCaptureOptions InCaptureOptions)
```

AST · строки 166–170

```
167 Инициализирует — : MediaCapture(InMediaCapture) , CaptureOptions(MoveTemp(InCaptureOptions))
169 Пустое тело функции.
```

<a id="sym-456262"></a>

## UE::MediaCapture::Private::FCaptureSource::~FCaptureSource

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureSources.inl, строка 172 · prototype

```
UE::MediaCapture::Private::FCaptureSource::~FCaptureSource()
```

Явное объявление · строки 172–172

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-456263"></a>

## UE::MediaCapture::Private::FCaptureSource::ResizeSourceBuffer

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureSources.inl, строка 174 · function

```
void UE::MediaCapture::Private::FCaptureSource::ResizeSourceBuffer(FIntPoint Size)
```

AST · строки 174–174

```
174 Пустое тело функции.
```

<a id="sym-456264"></a>

## UE::MediaCapture::Private::FCaptureSource::ResetSourceBufferSize

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureSources.inl, строка 175 · function

```
void UE::MediaCapture::Private::FCaptureSource::ResetSourceBufferSize(bool bFlushRenderingCommands)
```

AST · строки 175–175

```
175 Пустое тело функции.
```

<a id="sym-456265"></a>

## UE::MediaCapture::Private::FCaptureSource::ApplyShowFlagChanges

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureSources.inl, строка 176 · function

```
void UE::MediaCapture::Private::FCaptureSource::ApplyShowFlagChanges()
```

AST · строки 176–176

```
176 Пустое тело функции.
```

<a id="sym-456266"></a>

## UE::MediaCapture::Private::FCaptureSource::RestoreShowFlags

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureSources.inl, строка 177 · function

```
void UE::MediaCapture::Private::FCaptureSource::RestoreShowFlags()
```

AST · строки 177–177

```
177 Пустое тело функции.
```

<a id="sym-456267"></a>

## UE::MediaCapture::Private::FCaptureSource::ValidateSource

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureSources.inl, строка 178 · prototype

```
bool UE::MediaCapture::Private::FCaptureSource::ValidateSource(const FIntPoint & DesiredSize,const EPixelFormat DesiredPixelFormat,const bool bCurrentlyCapturing)
```

Явное объявление · строки 178–178

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-456268"></a>

## UE::MediaCapture::Private::FCaptureSource::PostInitialize

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureSources.inl, строка 179 · prototype

```
bool UE::MediaCapture::Private::FCaptureSource::PostInitialize()
```

Явное объявление · строки 179–179

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-456269"></a>

## UE::MediaCapture::Private::FCaptureSource::GetSourceType

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureSources.inl, строка 180 · prototype

```
EMediaCaptureSourceType UE::MediaCapture::Private::FCaptureSource::GetSourceType()
```

Явное объявление · строки 180–180

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-456270"></a>

## UE::MediaCapture::Private::FCaptureSource::GetSize

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureSources.inl, строка 181 · prototype

```
FIntPoint UE::MediaCapture::Private::FCaptureSource::GetSize()
```

Явное объявление · строки 181–181

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-456271"></a>

## UE::MediaCapture::Private::FCaptureSource::IsValid

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureSources.inl, строка 183 · prototype

```
bool UE::MediaCapture::Private::FCaptureSource::IsValid() const
```

Явное объявление · строки 183–183

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-456272"></a>

## UE::MediaCapture::Private::FCaptureSource::GetCaptureType

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureSources.inl, строка 185 · function

```
ECaptureType UE::MediaCapture::Private::FCaptureSource::GetCaptureType() const
```

AST · строки 185–188

```
187 Возвращает ECaptureType::OnTick
```

<a id="sym-456273"></a>

## UE::MediaCapture::Private::FCaptureSource::UpdateSourceImpl

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureSources.inl, строка 190 · function

```
bool UE::MediaCapture::Private::FCaptureSource::UpdateSourceImpl()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 190–193

```
192 Возвращает true
```

<a id="sym-456274"></a>

## UE::MediaCapture::Private::FCaptureSource::GetSourceTextureForInput_RenderThread

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureSources.inl, строка 196 · function

```
FTextureRHIRef UE::MediaCapture::Private::FCaptureSource::GetSourceTextureForInput_RenderThread()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 196–199

```
198 Возвращает nullptr
```

<a id="sym-456275"></a>

## UE::MediaCapture::Private::FCaptureSource::GetRenderTarget

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureSources.inl, строка 201 · function

```
UTextureRenderTarget2D * UE::MediaCapture::Private::FCaptureSource::GetRenderTarget() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 201–204

```
203 Возвращает nullptr
```

<a id="sym-456276"></a>

## UE::MediaCapture::Private::FCaptureSource::GetSceneViewport

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureSources.inl, строка 206 · function

```
TSharedPtr<FSceneViewport> UE::MediaCapture::Private::FCaptureSource::GetSceneViewport() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 206–209

```
208 Возвращает nullptr
```

<a id="sym-456277"></a>

## UE::MediaCapture::Private::FCaptureSource::AddPasses

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureSources.inl, строка 212 · function

```
void UE::MediaCapture::Private::FCaptureSource::AddPasses(FRenderPipeline & Pipeline)
```

AST · строки 212–212

```
212 Пустое тело функции.
```

<a id="sym-456278"></a>

## UE::MediaCapture::Private::FCaptureSource::GetTargetWindow

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureSources.inl, строка 214 · function

```
TSharedPtr<SWindow> UE::MediaCapture::Private::FCaptureSource::GetTargetWindow() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 214–217

```
216 Возвращает nullptr
```

<a id="sym-456279"></a>

## UE::MediaCapture::Private::FSceneViewportCaptureSource::FSceneViewportCaptureSource

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureSources.inl, строка 227 · function

```
UE::MediaCapture::Private::FSceneViewportCaptureSource::FSceneViewportCaptureSource(UMediaCapture * InMediaCapture,FMediaCaptureOptions InCaptureOptions,TSharedPtr<FSceneViewport> InSceneViewport)
```

AST · строки 227–235

```
228 Инициализирует — : FCaptureSource(InMediaCapture, MoveTemp(InCaptureOptions)) , WeakViewport(InSceneViewport)
231 Если (TSharedPtr<SViewport> ViewportWidget = InSceneViewport->GetViewportWidget().Pin())
233   Записывает в TargetWindow значение FSlateApplication::Get().FindWidgetWindow(ViewportWidget.ToSharedRef())
```

<a id="sym-456280"></a>

## UE::MediaCapture::Private::FSceneViewportCaptureSource::GetCaptureType

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureSources.inl, строка 237 · function

```
ECaptureType UE::MediaCapture::Private::FSceneViewportCaptureSource::GetCaptureType() const
```

AST · строки 237–244

```
239 Если (CaptureOptions.CapturePhase != EMediaCapturePhase::EndFrame)
241   Возвращает ECaptureType::Immediate
243 Возвращает ECaptureType::OnTick
```

<a id="sym-456281"></a>

## UE::MediaCapture::Private::FSceneViewportCaptureSource::GetSourceType

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureSources.inl, строка 246 · function

```
EMediaCaptureSourceType UE::MediaCapture::Private::FSceneViewportCaptureSource::GetSourceType()
```

AST · строки 246–249

```
248 Возвращает EMediaCaptureSourceType::SCENE_VIEWPORT
```

<a id="sym-456282"></a>

## UE::MediaCapture::Private::FSceneViewportCaptureSource::ResetSourceBufferSize

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureSources.inl, строка 251 · function

```
void UE::MediaCapture::Private::FSceneViewportCaptureSource::ResetSourceBufferSize(bool bFlushRenderingCommands)
```

AST · строки 251–260

```
253 Если (TSharedPtr<FSceneViewport> SceneViewport = WeakViewport.Pin())
255   Если (MediaCapture.IsValid())
257     Вызывает MediaCapture->ResetFixedViewportSize(SceneViewport, bFlushRenderingCommands)
```

<a id="sym-456283"></a>

## UE::MediaCapture::Private::FSceneViewportCaptureSource::ApplyShowFlagChanges

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureSources.inl, строка 263 · function

```
void UE::MediaCapture::Private::FSceneViewportCaptureSource::ApplyShowFlagChanges()
```

AST · строки 263–282

```
265 Если (!CaptureOptions.bDisableEditorSpritesDuringCapture)
267   Завершает вызов без значения
270 Если (TSharedPtr<FSceneViewport> SceneViewport = WeakViewport.Pin())
272   Если (const TStrongPtrVariant<FViewportClient> ViewportClient = SceneViewport->GetClientPtr(); ViewportClient.IsValid())
274     Если (FEngineShowFlags* ShowFlags = ViewportClient.Get()->GetEngineShowFlags())
276       Записывает в bOriginalBillboardSprites значение ShowFlags->BillboardSprites != 0
277       Записывает в bShowFlagsApplied значение true
278       Вызывает ShowFlags->SetBillboardSprites(false)
```

<a id="sym-456284"></a>

## UE::MediaCapture::Private::FSceneViewportCaptureSource::RestoreShowFlags

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureSources.inl, строка 284 · function

```
void UE::MediaCapture::Private::FSceneViewportCaptureSource::RestoreShowFlags()
```

AST · строки 284–303

```
286 Если (!bShowFlagsApplied)
288   Завершает вызов без значения
291 Если (TSharedPtr<FSceneViewport> SceneViewport = WeakViewport.Pin())
293   Если (const TStrongPtrVariant<FViewportClient> ViewportClient = SceneViewport->GetClientPtr(); ViewportClient.IsValid())
295     Если (FEngineShowFlags* ShowFlags = ViewportClient.Get()->GetEngineShowFlags())
297       Вызывает ShowFlags->SetBillboardSprites(bOriginalBillboardSprites)
302 Записывает в bShowFlagsApplied значение false
```

<a id="sym-456285"></a>

## UE::MediaCapture::Private::FSceneViewportCaptureSource::ResizeSourceBuffer

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureSources.inl, строка 306 · function

```
void UE::MediaCapture::Private::FSceneViewportCaptureSource::ResizeSourceBuffer(FIntPoint Size)
```

AST · строки 306–315

```
308 Если (TSharedPtr<FSceneViewport> SceneViewport = WeakViewport.Pin())
310   Если (MediaCapture.IsValid())
312     Вызывает MediaCapture->SetFixedViewportSize(SceneViewport, Size)
```

<a id="sym-456286"></a>

## UE::MediaCapture::Private::FSceneViewportCaptureSource::ValidateSource

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureSources.inl, строка 317 · function

```
bool UE::MediaCapture::Private::FSceneViewportCaptureSource::ValidateSource(const FIntPoint & InDesiredSize,const EPixelFormat InDesiredPixelFormat,const bool bInCurrentlyCapturing)
```

AST · строки 317–330

```
319 Объявляет — bool bResult = false;
320 Если (TSharedPtr<FSceneViewport> SceneViewport = WeakViewport.Pin())
322   Записывает в bResult значение ValidateSceneViewport(SceneViewport, CaptureOptions, InDesiredSize, InDesiredPixelFormat, bInCurrentlyCapturing)
323   Если (!bResult)
325     Вызывает MediaCapture->ResetFixedViewportSize(SceneViewport, false)
329 Возвращает bResult
```

<a id="sym-456287"></a>

## UE::MediaCapture::Private::FSceneViewportCaptureSource::PostInitialize

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureSources.inl, строка 332 · function

```
bool UE::MediaCapture::Private::FSceneViewportCaptureSource::PostInitialize()
```

AST · строки 332–339

```
334 Если (TSharedPtr<FSceneViewport> SceneViewport = WeakViewport.Pin())
336   Возвращает MediaCapture->PostInitializeCaptureViewport(SceneViewport)
338 Возвращает false
```

<a id="sym-456288"></a>

## UE::MediaCapture::Private::FSceneViewportCaptureSource::GetSize

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureSources.inl, строка 341 · function

```
FIntPoint UE::MediaCapture::Private::FSceneViewportCaptureSource::GetSize()
```

AST · строки 341–348

```
343 Если (TSharedPtr<FSceneViewport> SceneViewport = WeakViewport.Pin())
345   Возвращает SceneViewport->GetSize()
347 Возвращает FIntPoint()
```

<a id="sym-456289"></a>

## UE::MediaCapture::Private::FSceneViewportCaptureSource::UpdateSourceImpl

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureSources.inl, строка 350 · function

```
bool UE::MediaCapture::Private::FSceneViewportCaptureSource::UpdateSourceImpl()
```

AST · строки 350–361

```
352 Если (MediaCapture.IsValid())
354   Если (TSharedPtr<FSceneViewport> SceneViewport = WeakViewport.Pin())
356     Возвращает MediaCapture->UpdateSceneViewportImpl(SceneViewport)
360 Возвращает false
```

<a id="sym-456290"></a>

## UE::MediaCapture::Private::FSceneViewportCaptureSource::GetSourceTextureForInput_RenderThread

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureSources.inl, строка 363 · function

```
FTextureRHIRef UE::MediaCapture::Private::FSceneViewportCaptureSource::GetSourceTextureForInput_RenderThread()
```

AST · строки 363–372

```
365 Объявляет — FTextureRHIRef SourceTexture;
366 Если (TSharedPtr<FSceneViewport> Viewport = WeakViewport.Pin())
368   Записывает в SourceTexture значение Viewport->GetRenderTargetTexture()
371 Возвращает SourceTexture
```

<a id="sym-456291"></a>

## UE::MediaCapture::Private::FSceneViewportCaptureSource::GetSceneViewport

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureSources.inl, строка 374 · function

```
TSharedPtr<FSceneViewport> UE::MediaCapture::Private::FSceneViewportCaptureSource::GetSceneViewport() const
```

Возвращает результат WeakViewport.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 374–377

```
376 Возвращает WeakViewport.Pin()
```

<a id="sym-456292"></a>

## UE::MediaCapture::Private::FSceneViewportCaptureSource::IsValid

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureSources.inl, строка 379 · function

```
bool UE::MediaCapture::Private::FSceneViewportCaptureSource::IsValid() const
```

Возвращает результат WeakViewport.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 379–382

```
381 Возвращает WeakViewport.IsValid()
```

<a id="sym-456293"></a>

## UE::MediaCapture::Private::FSceneViewportCaptureSource::GetTargetWindow

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureSources.inl, строка 384 · function

```
TSharedPtr<SWindow> UE::MediaCapture::Private::FSceneViewportCaptureSource::GetTargetWindow() const
```

Возвращает результат TargetWindow.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 384–387

```
386 Возвращает TargetWindow.Pin()
```

<a id="sym-456294"></a>

## UE::MediaCapture::Private::FRHIResourceCaptureSource::FRHIResourceCaptureSource

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureSources.inl, строка 401 · function

```
UE::MediaCapture::Private::FRHIResourceCaptureSource::FRHIResourceCaptureSource(UMediaCapture * InMediaCapture,FMediaCaptureOptions InCaptureOptions,const FRHICaptureResourceDescription & InResourceDescription)
```

AST · строки 401–405

```
402 Инициализирует — : FCaptureSource(InMediaCapture, MoveTemp(InCaptureOptions)) , ResourceDescription(InResourceDescription)
404 Пустое тело функции.
```

<a id="sym-456295"></a>

## UE::MediaCapture::Private::FRHIResourceCaptureSource::GetCaptureType

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureSources.inl, строка 407 · function

```
ECaptureType UE::MediaCapture::Private::FRHIResourceCaptureSource::GetCaptureType() const
```

AST · строки 407–410

```
409 Возвращает ECaptureType::Immediate
```

<a id="sym-456296"></a>

## UE::MediaCapture::Private::FRHIResourceCaptureSource::GetSourceType

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureSources.inl, строка 412 · function

```
EMediaCaptureSourceType UE::MediaCapture::Private::FRHIResourceCaptureSource::GetSourceType()
```

AST · строки 412–415

```
414 Возвращает EMediaCaptureSourceType::RHI_RESOURCE
```

<a id="sym-456297"></a>

## UE::MediaCapture::Private::FRHIResourceCaptureSource::PostInitialize

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureSources.inl, строка 417 · function

```
bool UE::MediaCapture::Private::FRHIResourceCaptureSource::PostInitialize()
```

Возвращает результат MediaCapture->PostInitializeCaptureRHIResource с аргументами ResourceDescription. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 417–420

```
419 Возвращает MediaCapture->PostInitializeCaptureRHIResource(ResourceDescription)
```

<a id="sym-456298"></a>

## UE::MediaCapture::Private::FRHIResourceCaptureSource::GetSize

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureSources.inl, строка 422 · function

```
FIntPoint UE::MediaCapture::Private::FRHIResourceCaptureSource::GetSize()
```

AST · строки 422–425

```
424 Возвращает ResourceDescription.ResourceSize
```

<a id="sym-456299"></a>

## UE::MediaCapture::Private::FRHIResourceCaptureSource::ValidateSource

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureSources.inl, строка 427 · function

```
bool UE::MediaCapture::Private::FRHIResourceCaptureSource::ValidateSource(const FIntPoint & DesiredSize,const EPixelFormat DesiredPixelFormat,const bool bCurrentlyCapturing)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 427–430

```
429 Возвращает true
```

<a id="sym-456300"></a>

## UE::MediaCapture::Private::FRHIResourceCaptureSource::IsValid

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureSources.inl, строка 432 · function

```
bool UE::MediaCapture::Private::FRHIResourceCaptureSource::IsValid() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 432–436

```
435 Возвращает true
```

<a id="sym-456301"></a>

## UE::MediaCapture::Private::FRenderTargetCaptureSource::FRenderTargetCaptureSource

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureSources.inl, строка 445 · function

```
UE::MediaCapture::Private::FRenderTargetCaptureSource::FRenderTargetCaptureSource(UMediaCapture * InMediaCapture,FMediaCaptureOptions InCaptureOptions,UTextureRenderTarget2D * InRenderTarget)
```

AST · строки 445–449

```
446 Инициализирует — : FCaptureSource(InMediaCapture, MoveTemp(InCaptureOptions)) , RenderTarget(InRenderTarget)
448 Пустое тело функции.
```

<a id="sym-456302"></a>

## UE::MediaCapture::Private::FRenderTargetCaptureSource::GetSourceType

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureSources.inl, строка 451 · function

```
EMediaCaptureSourceType UE::MediaCapture::Private::FRenderTargetCaptureSource::GetSourceType()
```

AST · строки 451–454

```
453 Возвращает EMediaCaptureSourceType::RENDER_TARGET
```

<a id="sym-456303"></a>

## UE::MediaCapture::Private::FRenderTargetCaptureSource::ResizeSourceBuffer

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureSources.inl, строка 456 · function

```
void UE::MediaCapture::Private::FRenderTargetCaptureSource::ResizeSourceBuffer(FIntPoint Size)
```

AST · строки 456–462

```
458 Если (RenderTarget.IsValid())
460   Вызывает RenderTarget->ResizeTarget(Size.X, Size.Y)
```

<a id="sym-456304"></a>

## UE::MediaCapture::Private::FRenderTargetCaptureSource::ValidateSource

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureSources.inl, строка 464 · function

```
bool UE::MediaCapture::Private::FRenderTargetCaptureSource::ValidateSource(const FIntPoint & InDesiredSize,const EPixelFormat InDesiredPixelFormat,const bool bInCurrentlyCapturing)
```

AST · строки 464–467

```
466 Возвращает ValidateTextureRenderTarget2D(RenderTarget.Get(), CaptureOptions, InDesiredSize, InDesiredPixelFormat, bInCurrentlyCapturing)
```

<a id="sym-456305"></a>

## UE::MediaCapture::Private::FRenderTargetCaptureSource::PostInitialize

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureSources.inl, строка 469 · function

```
bool UE::MediaCapture::Private::FRenderTargetCaptureSource::PostInitialize()
```

AST · строки 469–472

```
471 Возвращает MediaCapture->PostInitializeCaptureRenderTarget(RenderTarget.Get())
```

<a id="sym-456306"></a>

## UE::MediaCapture::Private::FRenderTargetCaptureSource::GetSize

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureSources.inl, строка 474 · function

```
FIntPoint UE::MediaCapture::Private::FRenderTargetCaptureSource::GetSize()
```

AST · строки 474–482

```
476 Если (RenderTarget.IsValid())
478   Возвращает FIntPoint(RenderTarget->SizeX, RenderTarget->SizeY)
481 Возвращает FIntPoint()
```

<a id="sym-456307"></a>

## UE::MediaCapture::Private::FRenderTargetCaptureSource::UpdateSourceImpl

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureSources.inl, строка 484 · function

```
bool UE::MediaCapture::Private::FRenderTargetCaptureSource::UpdateSourceImpl()
```

AST · строки 484–491

```
486 Если (MediaCapture.IsValid())
488   Возвращает MediaCapture->UpdateRenderTargetImpl(RenderTarget.Get())
490 Возвращает false
```

<a id="sym-456308"></a>

## UE::MediaCapture::Private::FRenderTargetCaptureSource::GetSourceTextureForInput_RenderThread

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureSources.inl, строка 493 · function

```
FTextureRHIRef UE::MediaCapture::Private::FRenderTargetCaptureSource::GetSourceTextureForInput_RenderThread()
```

AST · строки 493–502

```
495 Объявляет — constexpr bool bEvenIfPendingKill = false;
496 Объявляет — constexpr bool bThreadSafeTest = true;
497 Если (RenderTarget.IsValid(bEvenIfPendingKill, bThreadSafeTest) && RenderTarget.GetEvenIfUnreachable()->GetRenderTargetResource())
499   Возвращает RenderTarget.GetEvenIfUnreachable()->GetRenderTargetResource()->GetTextureRenderTarget2DResource()->GetTextureRHI()
501 Возвращает nullptr
```

<a id="sym-456309"></a>

## UE::MediaCapture::Private::FRenderTargetCaptureSource::GetRenderTarget

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureSources.inl, строка 504 · function

```
UTextureRenderTarget2D * UE::MediaCapture::Private::FRenderTargetCaptureSource::GetRenderTarget() const
```

Возвращает результат RenderTarget.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 504–507

```
506 Возвращает RenderTarget.Get()
```

<a id="sym-456310"></a>

## UE::MediaCapture::Private::FRenderTargetCaptureSource::IsValid

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureSources.inl, строка 509 · function

```
bool UE::MediaCapture::Private::FRenderTargetCaptureSource::IsValid() const
```

Возвращает результат RenderTarget.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 509–512

```
511 Возвращает RenderTarget.IsValid()
```

<a id="sym-456311"></a>

## UE::MediaCapture::Private::MediaTextureCapture::FMediaTextureTransformPS::DECLARE_GLOBAL_SHADER

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureSources.inl, строка 522 · prototype

```
UE::MediaCapture::Private::MediaTextureCapture::FMediaTextureTransformPS::DECLARE_GLOBAL_SHADER(FMediaTextureTransformPS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-456312"></a>

## UE::MediaCapture::Private::MediaTextureCapture::FMediaTextureTransformPS::SHADER_USE_PARAMETER_STRUCT

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureSources.inl, строка 523 · prototype

```
UE::MediaCapture::Private::MediaTextureCapture::FMediaTextureTransformPS::SHADER_USE_PARAMETER_STRUCT(FMediaTextureTransformPS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-456313"></a>

## UE::MediaCapture::Private::MediaTextureCapture::FMediaTextureTransformPS::SHADER_PARAMETER_STRUCT

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureSources.inl, строка 526 · function

```
FParameters, UE::MediaCapture::Private::MediaTextureCapture::FMediaTextureTransformPS::SHADER_PARAMETER_STRUCT(FScreenPassTextureViewportParameters,Input)
```

Каждый обычный вызов этой реализации возвращает true.

Границы Ctags · строки 526–537

```
536 Возвращает true
```

<a id="sym-456314"></a>

## UE::MediaCapture::Private::MediaTextureCapture::FMediaTextureTransformPS::AllocateAndSetParameters

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureSources.inl, строка 540 · function

```
FParameters * UE::MediaCapture::Private::MediaTextureCapture::FMediaTextureTransformPS::AllocateAndSetParameters(FRDGBuilder & GraphBuilder,const FScreenPassTexture & InputTexture,const FScreenPassTexture & OutputTexture,const FMatrix2x2f & RotationScale)
```

AST · строки 540–555

```
542 Объявляет — FParameters* Parameters = GraphBuilder.AllocParameters<FParameters>();
544 Объявляет — FVector4f RotScaleVector;
545 Вызывает RotationScale.GetMatrix(RotScaleVector.X, RotScaleVector.Y, RotScaleVector.Z, RotScaleVector.W)
547 Записывает в Parameters->Input значение GetScreenPassTextureViewportParameters(FScreenPassTextureViewport(InputTexture))
548 Записывает в Parameters->Output значение GetScreenPassTextureViewportParameters(FScreenPassTextureViewport(OutputTexture))
549 Записывает в Parameters->InputTexture значение InputTexture.Texture
550 Записывает в Parameters->InputSampler значение TStaticSamplerState<SF_Bilinear, AM_Border, AM_Border, AM_Border>::GetRHI()
551 Записывает в Parameters->RotationScale значение RotScaleVector
552 Записывает в Parameters->RenderTargets[0] значение FRenderTargetBinding { OutputTexture.Texture, ERenderTargetLoadAction::ENoAction }
554 Возвращает Parameters
```

<a id="sym-456315"></a>

## UE::MediaCapture::Private::FMediaTextureCaptureSource::FMediaTextureCaptureSource

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureSources.inl, строка 564 · function

```
UE::MediaCapture::Private::FMediaTextureCaptureSource::FMediaTextureCaptureSource(UMediaCapture * InMediaCapture,const FMediaCaptureOptions & InCaptureOptions,UMediaTexture * InMediaTexture,float InRotation,const FVector2f & InScale)
```

AST · строки 564–574

```
565 Инициализирует — : FCaptureSource(InMediaCapture, InCaptureOptions) , MediaTexture(InMediaTexture)
568 Объявляет — float SinAngle, CosAngle;
569 Вызывает FMath::SinCos(&SinAngle, &CosAngle, FMath::DegreesToRadians(InRotation))
571 Записывает в RotationScale значение FMatrix2x2f( InScale.X * CosAngle, -InScale.X * SinAngle, InScale.Y * SinAngle, InScale.Y * CosAngle)
```

<a id="sym-456316"></a>

## UE::MediaCapture::Private::FMediaTextureCaptureSource::ValidateSource

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureSources.inl, строка 576 · function

```
bool UE::MediaCapture::Private::FMediaTextureCaptureSource::ValidateSource(const FIntPoint & DesiredSize,const EPixelFormat DesiredPixelFormat,const bool bCurrentlyCapturing)
```

AST · строки 576–579

```
578 Возвращает ValidateMediaTexture(MediaTexture.Get(), CaptureOptions, GetSize(), DesiredSize, DesiredPixelFormat, bCurrentlyCapturing)
```

<a id="sym-456317"></a>

## UE::MediaCapture::Private::FMediaTextureCaptureSource::PostInitialize

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureSources.inl, строка 581 · function

```
bool UE::MediaCapture::Private::FMediaTextureCaptureSource::PostInitialize()
```

AST · строки 581–588

```
583 Если (TStrongObjectPtr<UMediaCapture> PinnedMediaCapture = MediaCapture.Pin())
585   Возвращает PinnedMediaCapture->PostInitializeCaptureMediaTexture(MediaTexture.Get())
587 Возвращает false
```

<a id="sym-456318"></a>

## UE::MediaCapture::Private::FMediaTextureCaptureSource::GetSourceType

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureSources.inl, строка 590 · function

```
EMediaCaptureSourceType UE::MediaCapture::Private::FMediaTextureCaptureSource::GetSourceType()
```

AST · строки 590–593

```
592 Возвращает EMediaCaptureSourceType::MEDIA_TEXTURE
```

<a id="sym-456319"></a>

## UE::MediaCapture::Private::FMediaTextureCaptureSource::GetSize

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureSources.inl, строка 595 · function

```
FIntPoint UE::MediaCapture::Private::FMediaTextureCaptureSource::GetSize()
```

AST · строки 595–605

```
597 Если (TStrongObjectPtr<UMediaTexture> PinnedMediaTexture = MediaTexture.Pin())
599   Объявляет — const FVector2f InitialSize = FVector2f(PinnedMediaTexture->GetWidth(), PinnedMediaTexture->GetHeight());
600   Объявляет — const FVector2f TransformedSize = RotationScale.TransformVector(InitialSize).GetAbs();
601   Возвращает FIntPoint(FMath::CeilToInt(TransformedSize.X), FMath::CeilToInt(TransformedSize.Y))
604 Возвращает FIntPoint()
```

<a id="sym-456320"></a>

## UE::MediaCapture::Private::FMediaTextureCaptureSource::IsValid

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureSources.inl, строка 607 · function

```
bool UE::MediaCapture::Private::FMediaTextureCaptureSource::IsValid() const
```

Возвращает результат MediaTexture.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 607–610

```
609 Возвращает MediaTexture.IsValid()
```

<a id="sym-456321"></a>

## UE::MediaCapture::Private::FMediaTextureCaptureSource::UpdateSourceImpl

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureSources.inl, строка 612 · function

```
bool UE::MediaCapture::Private::FMediaTextureCaptureSource::UpdateSourceImpl()
```

AST · строки 612–619

```
614 Если (TStrongObjectPtr<UMediaCapture> PinnedMediaCapture = MediaCapture.Pin())
616   Возвращает PinnedMediaCapture->UpdateMediaTextureImpl(MediaTexture.Get())
618 Возвращает false
```

<a id="sym-456322"></a>

## UE::MediaCapture::Private::FMediaTextureCaptureSource::GetSourceTextureForInput_RenderThread

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureSources.inl, строка 621 · function

```
FTextureRHIRef UE::MediaCapture::Private::FMediaTextureCaptureSource::GetSourceTextureForInput_RenderThread()
```

AST · строки 621–631

```
623 Объявляет — constexpr bool bEvenIfPendingKill = false;
624 Объявляет — constexpr bool bThreadSafeTest = true;
625 Если (MediaTexture.IsValid(bEvenIfPendingKill, bThreadSafeTest) && MediaTexture.GetEvenIfUnreachable()->GetResource())
627   Возвращает MediaTexture.GetEvenIfUnreachable()->GetResource()->GetTextureRHI()
630 Возвращает nullptr
```

<a id="sym-456323"></a>

## UE::MediaCapture::Private::FMediaTextureCaptureSource::AddPasses

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureSources.inl, строка 633 · function

```
void UE::MediaCapture::Private::FMediaTextureCaptureSource::AddPasses(FRenderPipeline & Pipeline)
```

AST · строки 633–694

```
638 Объявляет — FRenderPass TransformRenderPass;
639 Записывает в TransformRenderPass.Name значение "TransformMediaTexture"
640 Записывает в TransformRenderPass.OutputType значение ERDGViewableResourceType::Texture
641 Записывает в TransformRenderPass.InitializePassOutputDelegate значение FRenderPass::FInitializePassOutput::CreateLambda([](const UE::MediaCapture::FInitializePassOutputArgs& Args, uint32 FrameId) { check(Args.InputResource && Args.InputResource->Type == ERDGViewableResourceType::Texture); FRDGTextureDesc InputResourceDesc = static_cast<FRDGTextureRef>(Args.InputResource)->Desc; FRDGTextureDesc TransformOutputTextureDesc = InputResourceDesc; TransformOutputTextureDesc.Reset(); TransformOutputTextureDesc.Flags = TexCreate_None; TransformOutputTextureDesc.Flags |= TexCreate_RenderTargetable | TexCreate_ShaderResource | TexCreate_UAV; TransformOutputTextureDesc.ClearValue = FClearValueBinding(FLinearColor(0, 0, 0, 0)); TransformOutputTextureDesc.Extent = Args.MediaCapture->GetDesiredSize(); TRefCountPtr<IPooledRenderTarget> RenderTarget = AllocatePooledTexture(TransformOutputTextureDesc, TEXT("MediaCapture Transformed Output")); return RenderTargetResource(MoveTemp(RenderTarget)); })
656 Записывает в TransformRenderPass.ExecutePassDelegate значение FRenderPass::FExecutePass::CreateLambda([RotScale = RotationScale, Size = GetSize()](const UE::MediaCaptureData::FCaptureFrameArgs& Args, const TSharedPtr<UE::MediaCaptureData::FCaptureFrame>& CapturingFrame, FRDGViewableResource* InputResource, FRDGViewableResource* OutputResource) { check(InputResource->Type == ERDGViewableResourceType::Texture); const float FitScale = FMath::Min(FMath::Min(Args.DesiredSize.X / (float)Size.X, Args.DesiredSize.Y / (float)Size.Y), 1.0f); const FMatrix2x2f FitRotScale = RotScale.Concatenate(FMatrix2x2f(1.0f / FitScale)); const FIntPoint FitSize = FIntPoint(FMath::CeilToInt(Size.X * FitScale), FMath::CeilToInt(Size.Y * FitScale)); FScreenPassTexture InputTexture(static_cast<FRDGTextureRef>(InputResource)); FScreenPassRenderTarget Input; const FIntVector InputSize = InputTexture.Texture->Desc.GetSize(); Input.Texture = InputTexture.Texture; Input.ViewRect = FIntRect{ 0, 0, InputSize.X, InputSize.Y }; Input.LoadAction = ERenderTargetLoadAction::ENoAction; Input.UpdateVisualizeTextureExtent(); FScreenPassRenderTarget OutputTexture(static_cast<FRDGTextureRef>(OutputResource), ERenderTargetLoadAction::ENoAction); const FIntVector OutputSize = OutputTexture.Texture->Desc.GetSize(); OutputTexture.ViewRect = FIntRect { FMath::CeilToInt(0.5f * (OutputSize.X - FitSize.X)), FMath::CeilToInt(0.5f * (OutputSize.Y - FitSize.Y)), FMath::FloorToInt(0.5f * (OutputSize.X + FitSize.X)), FMath::FloorToInt(0.5f * (OutputSize.Y + FitSize.Y))}; OutputTexture.UpdateVisualizeTextureExtent(); MediaTextureCapture::FMediaTextureTransformPS::FParameters* PassParameters = MediaTextureCapture::FMediaTextureTransformPS::AllocateAndSetParameters(Args.GraphBuilder, InputTexture, OutputTexture, FitRotScale); const FGlobalShaderMap* GlobalShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel); const TShaderMapRef<MediaTextureCapture::FMediaTextureTransformPS> PixelShader(GlobalShaderMap); FPixelShaderUtils::AddFullscreenPass( Args.GraphBuilder, GlobalShaderMap, RDG_EVENT_NAME("MediaCapture Texture Transform"), PixelShader, PassParameters, OutputTexture.ViewRect); })
693 Вызывает Pipeline.AddPass(TransformRenderPass, TEXT("Uncompression"))
```

<a id="sym-456324"></a>

## UE::MediaCapture::Private::FMediaTextureCaptureSource::AddPasses::__anon27f43bdd0102

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureSources.inl, строка 642 · function

```
UE::MediaCapture::Private::FMediaTextureCaptureSource::AddPasses::__anon27f43bdd0102(const UE::MediaCapture::FInitializePassOutputArgs& Args, uint32 FrameId)
```

Лямбда AST · строки 642–655

```
641 Захват лямбды — []
643 Вызывает check(Args.InputResource && Args.InputResource->Type == ERDGViewableResourceType::Texture)
644 Объявляет — FRDGTextureDesc InputResourceDesc = static_cast<FRDGTextureRef>(Args.InputResource)->Desc;
646 Объявляет — FRDGTextureDesc TransformOutputTextureDesc = InputResourceDesc;
647 Вызывает TransformOutputTextureDesc.Reset()
648 Записывает в TransformOutputTextureDesc.Flags значение TexCreate_None
649 Обновляет TransformOutputTextureDesc.Flags операцией |= с TexCreate_RenderTargetable | TexCreate_ShaderResource | TexCreate_UAV
650 Записывает в TransformOutputTextureDesc.ClearValue значение FClearValueBinding(FLinearColor(0, 0, 0, 0))
651 Записывает в TransformOutputTextureDesc.Extent значение Args.MediaCapture->GetDesiredSize()
653 Объявляет — TRefCountPtr<IPooledRenderTarget> RenderTarget = AllocatePooledTexture(TransformOutputTextureDesc, TEXT("MediaCapture Transformed Output"));
654 Возвращает RenderTargetResource(MoveTemp(RenderTarget))
```

<a id="sym-456325"></a>

## UE::MediaCapture::Private::FMediaTextureCaptureSource::AddPasses::__anon27f43bdd0202

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureSources.inl, строка 657 · function

```
UE::MediaCapture::Private::FMediaTextureCaptureSource::AddPasses::__anon27f43bdd0202(const UE::MediaCaptureData::FCaptureFrameArgs& Args, const TSharedPtr<UE::MediaCaptureData::FCaptureFrame>& CapturingFrame, FRDGViewableResource* InputResource, FRDGViewableResource* OutputResource)
```

Лямбда AST · строки 657–691

```
656 Захват лямбды — [RotScale = RotationScale, Size = GetSize()]
658 Вызывает check(InputResource->Type == ERDGViewableResourceType::Texture)
660 Объявляет — const float FitScale = FMath::Min(FMath::Min(Args.DesiredSize.X / (float)Size.X, Args.DesiredSize.Y / (float)Size.Y), 1.0f);
661 Объявляет — const FMatrix2x2f FitRotScale = RotScale.Concatenate(FMatrix2x2f(1.0f / FitScale));
662 Объявляет — const FIntPoint FitSize = FIntPoint(FMath::CeilToInt(Size.X * FitScale), FMath::CeilToInt(Size.Y * FitScale));
664 Объявляет — FScreenPassTexture InputTexture(static_cast<FRDGTextureRef>(InputResource));
665 Объявляет — FScreenPassRenderTarget Input;
666 Объявляет — const FIntVector InputSize = InputTexture.Texture->Desc.GetSize();
667 Записывает в Input.Texture значение InputTexture.Texture
668 Записывает в Input.ViewRect значение FIntRect{ 0, 0, InputSize.X, InputSize.Y }
669 Записывает в Input.LoadAction значение ERenderTargetLoadAction::ENoAction
670 Вызывает Input.UpdateVisualizeTextureExtent()
672 Объявляет — FScreenPassRenderTarget OutputTexture(static_cast<FRDGTextureRef>(OutputResource), ERenderTargetLoadAction::ENoAction);
673 Объявляет — const FIntVector OutputSize = OutputTexture.Texture->Desc.GetSize();
674 Записывает в OutputTexture.ViewRect значение FIntRect { FMath::CeilToInt(0.5f * (OutputSize.X - FitSize.X)), FMath::CeilToInt(0.5f * (OutputSize.Y - FitSize.Y)), FMath::FloorToInt(0.5f * (OutputSize.X + FitSize.X)), FMath::FloorToInt(0.5f * (OutputSize.Y + FitSize.Y))}
677 Вызывает OutputTexture.UpdateVisualizeTextureExtent()
679 Объявляет — MediaTextureCapture::FMediaTextureTransformPS::FParameters* PassParameters = MediaTextureCapture::FMediaTextureTransformPS::AllocateAndSetParameters(Args.GraphBuilder, InputTexture, OutputTexture, FitRotScale);
682 Объявляет — const FGlobalShaderMap* GlobalShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
683 Объявляет — const TShaderMapRef<MediaTextureCapture::FMediaTextureTransformPS> PixelShader(GlobalShaderMap);
684 Вызывает FPixelShaderUtils::AddFullscreenPass( Args.GraphBuilder, GlobalShaderMap, RDG_EVENT_NAME("MediaCapture Texture Transform"), PixelShader, PassParameters, OutputTexture.ViewRect)
```

<a id="sym-456326"></a>

## UE::MediaCaptureData::FSyncPointWatcher::FSyncPointWatcher

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureSyncPointWatcher.cpp, строка 12 · function

```
UE::MediaCaptureData::FSyncPointWatcher::FSyncPointWatcher(UMediaCapture * InMediaCapture)
```

AST · строки 12–19

```
13 Инициализирует — : MediaCapture(InMediaCapture)
15 Записывает в bIsEnabled значение true
17 Объявляет — const FString ThreadName = FString::Printf(TEXT("%s_SyncThread"), *MediaCapture->GetName());
18 Вызывает WorkingThread.Reset(FRunnableThread::Create(this, *ThreadName, 256 * 1024, TPri_Highest))
```

<a id="sym-456327"></a>

## UE::MediaCaptureData::FSyncPointWatcher::Run

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureSyncPointWatcher.cpp, строка 21 · function

```
uint32 UE::MediaCaptureData::FSyncPointWatcher::Run()
```

AST · строки 21–46

```
23 Цикл с условием — while (bIsEnabled)
25   Если (PendingCaptureFrames.IsEmpty())
27     Вызывает PendingTaskSignal->Wait()
28     Если (!bIsEnabled)
30       Выходит из ближайшего цикла или switch — break;
34   Объявляет — FPendingCaptureData NextCaptureData;
36   Если (!PendingCaptureFrames.Dequeue(NextCaptureData))
38     Переходит к следующей итерации — continue;
42   Вызывает ProcessPendingCapture(NextCaptureData)
45 Возвращает 0
```

<a id="sym-456328"></a>

## UE::MediaCaptureData::FSyncPointWatcher::ProcessPendingCapture

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureSyncPointWatcher.cpp, строка 48 · function

```
void UE::MediaCaptureData::FSyncPointWatcher::ProcessPendingCapture(const FPendingCaptureData & Data)
```

AST с фрагментами · строки 48–118

```
50 Операция — ON_SCOPE_EXIT { --PendingCaptureFramesCount; }
55 Объявляет — double WaitTime = 0.0;
56 Объявляет — bool bWaitedForCompletion = false;
58 Объявляет — FScopedDurationTimer Timer(WaitTime);
60 Если (Data.SyncHandler)
63   Цикл с условием — while (true)
65     Если (Data.SyncHandler->RHIFence->Poll())
67       Записывает в bWaitedForCompletion значение true
68       Выходит из ближайшего цикла или switch — break;
71     Если (!Data.CapturingFrame->bMediaCaptureActive)
73       Записывает в bWaitedForCompletion значение false
74       Выходит из ближайшего цикла или switch — break;
77     Объявляет — constexpr float SleepTimeSeconds = 50 * 1E-6f;
78     Вызывает FPlatformProcess::SleepNoStats(SleepTimeSeconds)
81   Вызывает Data.SyncHandler->RHIFence->Clear()
82   Записывает в Data.SyncHandler->bIsBusy значение false
84 Иначе
87   Если (!Data.CapturingFrame->bMediaCaptureActive)
89     Записывает в bWaitedForCompletion значение false
91   Иначе
91     Если (MediaCapture)
93       Вызывает MediaCapture->WaitForGPU(Data.CapturingFrame->GetTextureResource())
94       Записывает в bWaitedForCompletion значение true
99 Если (Data.CapturingFrame->bMediaCaptureActive && bWaitedForCompletion && MediaCapture)
104   Если (MediaCapture->UseAnyThreadCapture())
106     Вызывает FMediaCaptureHelper::OnReadbackComplete(MediaCapture, Data.CapturingFrame)
108   Иначе
110     Операция — ++MediaCapture->WaitingForRenderCommandExecutionCounter
112     Вызывает ENQUEUE_RENDER_COMMAND(MediaOutputCaptureReadbackComplete)([OwnerCapture = MediaCapture, CapturingFrame = Data.CapturingFrame](FRHICommandListImmediate&) { FMediaCaptureHelper::OnReadbackComplete(OwnerCapture, CapturingFrame); })
```

<a id="sym-456329"></a>

## UE::MediaCaptureData::FSyncPointWatcher::ProcessPendingCapture::__anon6437e20e0102

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureSyncPointWatcher.cpp, строка 113 · function

```
UE::MediaCaptureData::FSyncPointWatcher::ProcessPendingCapture::__anon6437e20e0102(FRHICommandListImmediate&)
```

Лямбда AST · строки 113–115

```
112 Захват лямбды — [OwnerCapture = MediaCapture, CapturingFrame = Data.CapturingFrame]
114 Вызывает FMediaCaptureHelper::OnReadbackComplete(OwnerCapture, CapturingFrame)
```

<a id="sym-456330"></a>

## UE::MediaCaptureData::FSyncPointWatcher::QueuePendingCapture

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureSyncPointWatcher.cpp, строка 120 · function

```
void UE::MediaCaptureData::FSyncPointWatcher::QueuePendingCapture(FPendingCaptureData NewData)
```

AST · строки 120–125

```
122 Операция — ++PendingCaptureFramesCount
123 Вызывает PendingCaptureFrames.Enqueue(MoveTemp(NewData))
124 Вызывает PendingTaskSignal->Trigger()
```

<a id="sym-456331"></a>

## UE::MediaCaptureData::FSyncPointWatcher::Stop

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureSyncPointWatcher.cpp, строка 127 · function

```
void UE::MediaCaptureData::FSyncPointWatcher::Stop()
```

AST · строки 127–131

```
129 Записывает в bIsEnabled значение false
130 Вызывает PendingTaskSignal->Trigger()
```

<a id="sym-456332"></a>

## UE::MediaCaptureData::FSyncPointWatcher::WaitForAllPendingTasksToComplete

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureSyncPointWatcher.cpp, строка 133 · function

```
void UE::MediaCaptureData::FSyncPointWatcher::WaitForAllPendingTasksToComplete()
```

AST · строки 133–140

```
136 Цикл с условием — while (PendingCaptureFramesCount > 0)
138   Вызывает FPlatformProcess::SleepNoStats(50e-6f)
```

<a id="sym-456333"></a>

## UE::MediaCaptureData::FSyncPointWatcher::WaitForSinglePendingTaskToComplete

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureSyncPointWatcher.cpp, строка 142 · function

```
void UE::MediaCaptureData::FSyncPointWatcher::WaitForSinglePendingTaskToComplete()
```

AST · строки 142–153

```
144 Объявляет — const uint32 PendingSnapshot = PendingCaptureFramesCount;
145 Если (PendingSnapshot > 0)
148   Цикл с условием — while (PendingCaptureFramesCount.load() >= PendingSnapshot)
150     Вызывает FPlatformProcess::SleepNoStats(50e-6f)
```

<a id="sym-456334"></a>

## UE::MediaCaptureData::FSyncPointWatcher::~FSyncPointWatcher

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureSyncPointWatcher.cpp, строка 155 · function

```
UE::MediaCaptureData::FSyncPointWatcher::~FSyncPointWatcher()
```

AST · строки 155–160

```
157 Объявляет — constexpr bool bWaitForThread = true;
158 Вызывает WorkingThread->Kill(bWaitForThread)
159 Вызывает WorkingThread.Reset()
```

<a id="sym-456335"></a>

## UE::MediaCaptureData::FSyncPointWatcher::FSyncPointWatcher

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureSyncPointWatcher.h, строка 31 · prototype

```
UE::MediaCaptureData::FSyncPointWatcher::FSyncPointWatcher(UMediaCapture * InMediaCapture)
```

[Разбор связанной реализации](symbols-0457.md#sym-456326)

<a id="sym-456336"></a>

## UE::MediaCaptureData::FSyncPointWatcher::~FSyncPointWatcher

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureSyncPointWatcher.h, строка 32 · prototype

```
UE::MediaCaptureData::FSyncPointWatcher::~FSyncPointWatcher()
```

[Разбор связанной реализации](symbols-0457.md#sym-456334)

<a id="sym-456337"></a>

## UE::MediaCaptureData::FSyncPointWatcher::Run

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureSyncPointWatcher.h, строка 35 · prototype

```
uint32 UE::MediaCaptureData::FSyncPointWatcher::Run()
```

[Разбор связанной реализации](symbols-0457.md#sym-456327)

Комментарий исходника

```
~ Begin FRunnable interface
```

<a id="sym-456338"></a>

## UE::MediaCaptureData::FSyncPointWatcher::Stop

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureSyncPointWatcher.h, строка 36 · prototype

```
void UE::MediaCaptureData::FSyncPointWatcher::Stop()
```

[Разбор связанной реализации](symbols-0457.md#sym-456331)

<a id="sym-456339"></a>

## UE::MediaCaptureData::FSyncPointWatcher::WaitForAllPendingTasksToComplete

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureSyncPointWatcher.h, строка 40 · prototype

```
void UE::MediaCaptureData::FSyncPointWatcher::WaitForAllPendingTasksToComplete()
```

[Разбор связанной реализации](symbols-0457.md#sym-456332)

Комментарий исходника

```
Wait for all pending tasks to be completed
```

<a id="sym-456340"></a>

## UE::MediaCaptureData::FSyncPointWatcher::WaitForSinglePendingTaskToComplete

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureSyncPointWatcher.h, строка 43 · prototype

```
void UE::MediaCaptureData::FSyncPointWatcher::WaitForSinglePendingTaskToComplete()
```

[Разбор связанной реализации](symbols-0457.md#sym-456333)

Комментарий исходника

```
Waits for one pending task to be completed in order to have one free capture frame
```

<a id="sym-456341"></a>

## UE::MediaCaptureData::FSyncPointWatcher::QueuePendingCapture

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureSyncPointWatcher.h, строка 46 · prototype

```
void UE::MediaCaptureData::FSyncPointWatcher::QueuePendingCapture(FPendingCaptureData NewData)
```

[Разбор связанной реализации](symbols-0457.md#sym-456330)

Комментарий исходника

```
Queue work to be processed by our thread
```

<a id="sym-456342"></a>

## UE::MediaCaptureData::FSyncPointWatcher::ProcessPendingCapture

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaCaptureSyncPointWatcher.h, строка 51 · prototype

```
void UE::MediaCaptureData::FSyncPointWatcher::ProcessPendingCapture(const FPendingCaptureData & Data)
```

[Разбор связанной реализации](symbols-0457.md#sym-456328)

Комментарий исходника

```
Process pending frame being captured
```

<a id="sym-456343"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOCoreAudioOutput.cpp, строка 17 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogMediaIOAudioOutput,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-456344"></a>

## MediaIOCoreAudioOutputUtils::GetCurrentWorld

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOCoreAudioOutput.cpp, строка 21 · function

```
UWorld * MediaIOCoreAudioOutputUtils::GetCurrentWorld()
```

AST · строки 21–46

```
23 Ветка препроцессора — #if WITH_EDITOR
24   Если (GEditor)
26     Объявляет — FWorldContext* PIEWorldContext = GEditor->GetPIEWorldContext();
27     Если (PIEWorldContext)
29       Возвращает PIEWorldContext->World()
31     Возвращает GEditor->GetEditorWorldContext(false).World()
33   Если (GWorld)
35     Возвращает GWorld->GetWorld()
38 Перебор — for (const FWorldContext& WorldContext : GEngine->GetWorldContexts())
40   Если (WorldContext.WorldType == EWorldType::Game)
42     Возвращает WorldContext.World()
45 Возвращает nullptr
```

<a id="sym-456345"></a>

## FMediaIOAudioOutput::FMediaIOAudioOutput

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOCoreAudioOutput.cpp, строка 51 · function

```
FMediaIOAudioOutput::FMediaIOAudioOutput(Audio::FPatchOutputStrongPtr InPatchOutput,const FAudioOptions & InAudioOptions)
```

AST · строки 51–60

```
52 Инициализирует — : NumInputChannels(InAudioOptions.InNumInputChannels) , NumOutputChannels(InAudioOptions.InNumOutputChannels) , TargetFrameRate(InAudioOptions.InTargetFrameRate) , MaxSampleLatency(InAudioOptions.InMaxSampleLatency) , OutputSampleRate(InAudioOptions.InOutputSampleRate) , PatchOutput(MoveTemp(InPatchOutput))
59 Записывает в NumSamplesPerFrame значение FMath::CeilToInt(NumInputChannels * OutputSampleRate / TargetFrameRate.AsDecimal())
```

<a id="sym-456346"></a>

## FMediaIOAudioOutput::GetAudioBuffer

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOCoreAudioOutput.cpp, строка 62 · function

```
int32 FMediaIOAudioOutput::GetAudioBuffer(int32 InNumSamplesToPop,float * OutBuffer) const
```

AST · строки 62–72

```
64 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAudioOutput::GetAudioBuffer)
66 Если (PatchOutput)
68   Объявляет — constexpr bool bUseLatestAudio = false;
69   Возвращает PatchOutput->MixInAudio(OutBuffer, InNumSamplesToPop, bUseLatestAudio)
71 Возвращает 0
```

<a id="sym-456347"></a>

## FMediaIOAudioOutput::GetFloatBuffer

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOCoreAudioOutput.cpp, строка 74 · function

```
Audio::FAlignedFloatBuffer FMediaIOAudioOutput::GetFloatBuffer(uint32 NumSamplesToGet) const
```

AST · строки 74–86

```
77 Объявляет — const int32 NumSamplesToPop = Align(NumSamplesToGet, 4);
79 Объявляет — Audio::FAlignedFloatBuffer FloatBuffer;
80 Вызывает FloatBuffer.SetNumZeroed(NumSamplesToPop)
82 Объявляет — const int32 NumPopped = GetAudioBuffer(NumSamplesToPop, FloatBuffer.GetData());
83 Вызывает FloatBuffer.SetNum(NumPopped)
85 Возвращает FloatBuffer
```

<a id="sym-456348"></a>

## FMediaIOAudioCapture::FSubmixBufferListenerProxy::FSubmixBufferListenerProxy

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOCoreAudioOutput.cpp, строка 98 · function

```
FMediaIOAudioCapture::FSubmixBufferListenerProxy::FSubmixBufferListenerProxy(const TSharedRef<ISubmixBufferListener> & InSubmixBufferListener)
```

AST · строки 98–101

```
99 Инициализирует — : SubmixBufferListenerWeak(InSubmixBufferListener)
100 Пустое тело функции.
```

<a id="sym-456349"></a>

## FMediaIOAudioCapture::FSubmixBufferListenerProxy::OnNewSubmixBuffer

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOCoreAudioOutput.cpp, строка 104 · function

```
void FMediaIOAudioCapture::FSubmixBufferListenerProxy::OnNewSubmixBuffer(const USoundSubmix * InOwningSubmix,float * InAudioData,int32 InNumSamples,int32 InNumChannels,const int32 InSampleRate,double InAudioClock)
```

AST · строки 104–110

```
106 Если (const TSharedPtr<ISubmixBufferListener> SubmixBufferListener = SubmixBufferListenerWeak.Pin())
108   Вызывает SubmixBufferListener->OnNewSubmixBuffer(InOwningSubmix, InAudioData, InNumSamples, InNumChannels, InSampleRate, InAudioClock)
```

<a id="sym-456350"></a>

## FMediaIOAudioCapture::FSubmixBufferListenerProxy::GetListenerName

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOCoreAudioOutput.cpp, строка 112 · function

```
const FString & FMediaIOAudioCapture::FSubmixBufferListenerProxy::GetListenerName() const
```

Границы Ctags · строки 112–121

```
114 Если (const TSharedPtr<ISubmixBufferListener> SubmixBufferListener = SubmixBufferListenerWeak.Pin())
116   Возвращает SubmixBufferListener->GetListenerName()
119 Объявляет — static const FString ListenerName = TEXT("MediaIO AudioCapture Listener Bridge");
120 Возвращает ListenerName
```

<a id="sym-456351"></a>

## FMediaIOAudioCapture::~FMediaIOAudioCapture

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOCoreAudioOutput.cpp, строка 128 · function

```
FMediaIOAudioCapture::~FMediaIOAudioCapture()
```

Передаёт управление UnregisterAudioDevice без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 128–131

```
130 Вызывает UnregisterAudioDevice()
```

<a id="sym-456352"></a>

## FMediaIOAudioCapture::Initialize

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOCoreAudioOutput.cpp, строка 133 · function

```
void FMediaIOAudioCapture::Initialize(const FAudioDeviceHandle & InAudioDeviceHandle)
```

Передаёт управление RegisterAudioDevice с аргументами InAudioDeviceHandle. Сам вызов записан как отдельная инструкция.

AST · строки 133–136

```
135 Вызывает RegisterAudioDevice(InAudioDeviceHandle)
```

<a id="sym-456353"></a>

## FMediaIOAudioCapture::Initialize

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOCoreAudioOutput.cpp, строка 138 · function

```
void FMediaIOAudioCapture::Initialize(const FAudioDeviceHandle & InAudioDeviceHandle,const FOnAudioCaptured & InAudioCapturedDelegate)
```

AST · строки 138–144

```
141 Записывает в AudioCapturedDelegate значение InAudioCapturedDelegate
143 Вызывает RegisterAudioDevice(InAudioDeviceHandle)
```

<a id="sym-456354"></a>

## FMediaIOAudioCapture::OnNewSubmixBuffer

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOCoreAudioOutput.cpp, строка 146 · function

```
void FMediaIOAudioCapture::OnNewSubmixBuffer(const USoundSubmix * InOwningSubmix,float * InAudioData,int32 InNumSamples,int32 InNumChannels,const int32 InSampleRate,double InAudioClock)
```

AST · строки 146–164

```
148 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FMediaIOAudioCapture::OnNewSubmixBuffer)
150 Вызывает check(InOwningSubmix)
151 Если (InOwningSubmix->GetFName() == PrimarySubmixName)
153   Если (ensureMsgf(NumChannels == InNumChannels, TEXT("Expected %d channels from submix buffer but got %d instead."), NumChannels, InNumChannels))
155     Вызывает AudioCapturedDelegate.ExecuteIfBound(InAudioData, InNumSamples)
156     Объявляет — const int32 NumPushed = AudioSplitter.PushAudio(InAudioData, InNumSamples);
157     Если (InNumSamples != NumPushed && NumPushed != -1)
159       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FMediaIOAudioCapture::OnNewSubmixBuffer::BufferOverrun)
160       Вызывает UE_LOGF(LogMediaIOAudioOutput, Verbose, "Pushed samples mismatch, Incoming samples: %d, Pushed samples: %d", InNumSamples, NumPushed)
```

<a id="sym-456355"></a>

## FMediaIOAudioCapture::CreateAudioOutput

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOCoreAudioOutput.cpp, строка 166 · function

```
TSharedPtr<FMediaIOAudioOutput> FMediaIOAudioCapture::CreateAudioOutput(int32 InNumOutputChannels,FFrameRate InTargetFrameRate,uint32 InMaxSampleLatency,uint32 InOutputSampleRate)
```

AST · строки 166–203

```
168 Если (NumChannels > InNumOutputChannels)
170   Вызывает UE_LOGF(LogMediaIOAudioOutput, Error, "Audio capture initialization error, please change the audio output channel count to a number greater or equal to %d.", NumChannels)
172   Ветка препроцессора — #if WITH_EDITOR
173     Объявляет — const FText WarningText = FText::Format(LOCTEXT("AudioCaptureError", "Audio capture initialization error, please change the audio output channel count to a number greather or equal to %d."), NumChannels);
174     Объявляет — FNotificationInfo WarningNotification(WarningText);
175     Записывает в WarningNotification.bFireAndForget значение true
176     Записывает в WarningNotification.ExpireDuration значение 6.0f
177     Записывает в WarningNotification.bUseThrobber значение false
180     Вызывает FSlateNotificationManager::Get().AddNotification(WarningNotification)
182   Возвращает nullptr
185 Если (ensureMsgf(InOutputSampleRate == SampleRate, TEXT("The engine's sample rate is different from the output sample rate and resampling is not yet supported in Media Captutre.")))
187   Объявляет — constexpr float Gain = 1.0f;
188   Вызывает check(InNumOutputChannels > 0)
190   Объявляет — Audio::FPatchOutputStrongPtr PatchOutput = AudioSplitter.AddNewPatch(InMaxSampleLatency, Gain);
191   Объявляет — FMediaIOAudioOutput::FAudioOptions Options;
193   Записывает в Options.InNumInputChannels значение NumChannels
194   Записывает в Options.InNumOutputChannels значение InNumOutputChannels
195   Записывает в Options.InTargetFrameRate значение InTargetFrameRate
196   Записывает в Options.InMaxSampleLatency значение InMaxSampleLatency
197   Записывает в Options.InOutputSampleRate значение InOutputSampleRate
199   Возвращает MakeShared<FMediaIOAudioOutput>(MoveTemp(PatchOutput), Options)
202 Возвращает nullptr
```

<a id="sym-456356"></a>

## FMediaIOAudioCapture::RegisterBufferListener

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOCoreAudioOutput.cpp, строка 205 · function

```
void FMediaIOAudioCapture::RegisterBufferListener(FAudioDevice * AudioDevice)
```

AST · строки 205–220

```
207 Если (AudioDevice)
209   Объявляет — const Audio::FMixerDevice* MixerDevice = static_cast<Audio::FMixerDevice*>(AudioDevice);
210   Записывает в NumChannels значение MixerDevice->GetDeviceOutputChannels()
211   Записывает в SampleRate значение MixerDevice->GetSampleRate()
212   Записывает в PrimarySubmixName значение *GetDefault<UAudioSettings>()->MasterSubmix.GetAssetName()
214   Если (!SubmixBufferListenerProxy)
216     Записывает в SubmixBufferListenerProxy значение MakeShared<FSubmixBufferListenerProxy>(AsShared())
218   Вызывает AudioDevice->RegisterSubmixBufferListener(SubmixBufferListenerProxy.ToSharedRef(), AudioDevice->GetMainSubmixObject())
```

<a id="sym-456357"></a>

## FMediaIOAudioCapture::GetListenerName

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOCoreAudioOutput.cpp, строка 222 · function

```
const FString & FMediaIOAudioCapture::GetListenerName() const
```

Границы Ctags · строки 222–226

```
224 Объявляет — static const FString ListenerName = TEXT("MediaIO AudioCapture Listener");
225 Возвращает ListenerName
```

<a id="sym-456358"></a>

## FMediaIOAudioCapture::UnregisterBufferListener

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOCoreAudioOutput.cpp, строка 228 · function

```
void FMediaIOAudioCapture::UnregisterBufferListener(FAudioDevice * AudioDevice)
```

AST · строки 228–234

```
230 Если (AudioDevice && SubmixBufferListenerProxy)
232   Вызывает AudioDevice->UnregisterSubmixBufferListener(SubmixBufferListenerProxy.ToSharedRef(), AudioDevice->GetMainSubmixObject())
```

<a id="sym-456359"></a>

## FMediaIOAudioCapture::RegisterAudioDevice

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOCoreAudioOutput.cpp, строка 236 · function

```
void FMediaIOAudioCapture::RegisterAudioDevice(const FAudioDeviceHandle & InAudioDeviceHandle)
```

AST · строки 236–246

```
239 Вызывает UnregisterAudioDevice()
241 Если (InAudioDeviceHandle.IsValid())
243   Вызывает RegisterBufferListener(InAudioDeviceHandle.GetAudioDevice())
244   Записывает в RegisteredDeviceId значение InAudioDeviceHandle.GetDeviceID()
```

<a id="sym-456360"></a>

## FMediaIOAudioCapture::UnregisterAudioDevice

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOCoreAudioOutput.cpp, строка 248 · function

```
void FMediaIOAudioCapture::UnregisterAudioDevice()
```

AST · строки 248–258

```
250 Если (RegisteredDeviceId != INDEX_NONE && GEngine && GEngine->GetAudioDeviceManager())
252   Если (FAudioDevice* RegisteredDevice = GEngine->GetAudioDeviceManager()->GetAudioDeviceRaw(RegisteredDeviceId))
254     Вызывает UnregisterBufferListener(RegisteredDevice)
256   Записывает в RegisteredDeviceId значение INDEX_NONE
```

<a id="sym-456361"></a>

## FMediaIOAudioCapture::SetAudioCapturedDelegate

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOCoreAudioOutput.cpp, строка 260 · function

```
void FMediaIOAudioCapture::SetAudioCapturedDelegate(const FOnAudioCaptured & InAudioCapturedDelegate)
```

AST · строки 260–268

```
264 Если (ensure(!SubmixBufferListenerProxy || SubmixBufferListenerProxy.GetSharedReferenceCount() == 1))
266   Записывает в AudioCapturedDelegate значение InAudioCapturedDelegate
```

<a id="sym-456362"></a>

## FMainMediaIOAudioCapture::FMainMediaIOAudioCapture

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOCoreAudioOutput.cpp, строка 270 · function

```
FMainMediaIOAudioCapture::FMainMediaIOAudioCapture()
```

AST · строки 270–276

```
272 Ветка препроцессора — #if WITH_EDITOR
273   Вызывает FEditorDelegates::PostPIEStarted.AddRaw(this, &FMainMediaIOAudioCapture::OnPIEStarted)
274   Вызывает FEditorDelegates::PrePIEEnded.AddRaw(this, &FMainMediaIOAudioCapture::OnPIEEnded)
```

<a id="sym-456363"></a>

## FMainMediaIOAudioCapture::~FMainMediaIOAudioCapture

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOCoreAudioOutput.cpp, строка 278 · function

```
FMainMediaIOAudioCapture::~FMainMediaIOAudioCapture()
```

AST · строки 278–284

```
280 Ветка препроцессора — #if WITH_EDITOR
281   Вызывает FEditorDelegates::PrePIEEnded.RemoveAll(this)
282   Вызывает FEditorDelegates::PostPIEStarted.RemoveAll(this)
```

<a id="sym-456364"></a>

## FMainMediaIOAudioCapture::Initialize

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOCoreAudioOutput.cpp, строка 286 · function

```
void FMainMediaIOAudioCapture::Initialize()
```

Передаёт управление RegisterCurrentAudioDevice без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 286–290

```
289 Вызывает RegisterCurrentAudioDevice()
```

<a id="sym-456365"></a>

## FMainMediaIOAudioCapture::Initialize

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOCoreAudioOutput.cpp, строка 292 · function

```
void FMainMediaIOAudioCapture::Initialize(const FOnAudioCaptured & InAudioCapturedDelegate)
```

AST · строки 292–299

```
295 Вызывает SetAudioCapturedDelegate(InAudioCapturedDelegate)
298 Вызывает RegisterCurrentAudioDevice()
```

<a id="sym-456366"></a>

## FMainMediaIOAudioCapture::OnPIEStarted

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOCoreAudioOutput.cpp, строка 302 · function

```
void FMainMediaIOAudioCapture::OnPIEStarted(const bool)
```

Передаёт управление RegisterCurrentAudioDevice без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 302–305

```
304 Вызывает RegisterCurrentAudioDevice()
```

<a id="sym-456367"></a>

## FMainMediaIOAudioCapture::OnPIEEnded

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOCoreAudioOutput.cpp, строка 307 · function

```
void FMainMediaIOAudioCapture::OnPIEEnded(const bool)
```

Передаёт управление RegisterMainAudioDevice без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 307–311

```
310 Вызывает RegisterMainAudioDevice()
```

<a id="sym-456368"></a>

## FMainMediaIOAudioCapture::RegisterMainAudioDevice

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOCoreAudioOutput.cpp, строка 314 · function

```
void FMainMediaIOAudioCapture::RegisterMainAudioDevice()
```

AST · строки 314–317

```
316 Вызывает RegisterAudioDevice(GEngine->GetMainAudioDevice())
```

<a id="sym-456369"></a>

## FMainMediaIOAudioCapture::RegisterCurrentAudioDevice

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOCoreAudioOutput.cpp, строка 319 · function

```
void FMainMediaIOAudioCapture::RegisterCurrentAudioDevice()
```

AST · строки 319–329

```
321 Если (const UWorld* World = MediaIOCoreAudioOutputUtils::GetCurrentWorld())
323   Вызывает RegisterAudioDevice(World->GetAudioDevice())
325 Иначе
327   Вызывает RegisterMainAudioDevice()
```

<a id="sym-456370"></a>

## FMediaIOCommonDisplayModes::GetAllModes

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOCoreCommonDisplayMode.cpp, строка 102 · function

```
TArrayView<const FMediaIOCommonDisplayModeInfo> FMediaIOCommonDisplayModes::GetAllModes()
```

AST · строки 102–105

```
104 Возвращает MediaIOCommonDisplayModeInfo::AllCommonDisplayModes
```

<a id="sym-456371"></a>

## FMediaIOCommonDisplayModes::GetAllResolutions

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOCoreCommonDisplayMode.cpp, строка 107 · function

```
TArrayView<const FMediaIOCommonDisplayModeResolutionInfo> FMediaIOCommonDisplayModes::GetAllResolutions()
```

AST · строки 107–110

```
109 Возвращает MediaIOCommonDisplayModeInfo::AllCommonDisplayModeResolutions
```

<a id="sym-456372"></a>

## FMediaIOCommonDisplayModes::Find

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOCoreCommonDisplayMode.cpp, строка 112 · function

```
const FMediaIOCommonDisplayModeResolutionInfo * FMediaIOCommonDisplayModes::Find(int32 InWidth,int32 InHeight)
```

AST · строки 112–124

```
114 Объявляет — const int32 NumModeResolutions = UE_ARRAY_COUNT(MediaIOCommonDisplayModeInfo::AllCommonDisplayModeResolutions);
115 Цикл — for(int32 Index = 0; Index < NumModeResolutions; ++Index)
117   Объявляет — const FMediaIOCommonDisplayModeResolutionInfo* Info = MediaIOCommonDisplayModeInfo::AllCommonDisplayModeResolutions + Index;
118   Если (Info->Width == InWidth && Info->Height == InHeight)
120     Возвращает Info
123 Возвращает nullptr
```

<a id="sym-456373"></a>

## FMediaIOCommonDisplayModes::Find

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOCoreCommonDisplayMode.cpp, строка 126 · function

```
const FMediaIOCommonDisplayModeInfo * FMediaIOCommonDisplayModes::Find(int32 InWidth,int32 InHeight,const FFrameRate & InFrameRate,EMediaIOStandardType InStandard)
```

AST · строки 126–138

```
128 Объявляет — const int32 NumModes = UE_ARRAY_COUNT(MediaIOCommonDisplayModeInfo::AllCommonDisplayModes);
129 Цикл — for (int32 Index = 0; Index < NumModes; ++Index)
131   Объявляет — const FMediaIOCommonDisplayModeInfo* Info = MediaIOCommonDisplayModeInfo::AllCommonDisplayModes + Index;
132   Если (Info->Width == InWidth && Info->Height == InHeight && FMath::IsNearlyEqual(Info->FrameRate.AsDecimal(), InFrameRate.AsDecimal()) && Info->Standard == InStandard)
134     Возвращает Info
137 Возвращает nullptr
```

<a id="sym-456374"></a>

## FMediaIOCommonDisplayModes::GetMediaIOCommonDisplayModeResolutionInfoName

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOCoreCommonDisplayMode.cpp, строка 140 · function

```
FText FMediaIOCommonDisplayModes::GetMediaIOCommonDisplayModeResolutionInfoName(int32 InWidth,int32 InHeight)
```

AST · строки 140–148

```
142 Объявляет — const FMediaIOCommonDisplayModeResolutionInfo* Resolution = Find(InWidth, InHeight);
143 Если (Resolution)
145   Возвращает Resolution->Name
147 Возвращает FText::Format(LOCTEXT("Undefined_Resolution", "{0}x{1}"), FText::AsNumber(InWidth), FText::AsNumber(InHeight))
```

<a id="sym-456375"></a>

## FMediaIOCommonDisplayModes::GetMediaIOCommonDisplayModeInfoName

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOCoreCommonDisplayMode.cpp, строка 150 · function

```
FText FMediaIOCommonDisplayModes::GetMediaIOCommonDisplayModeInfoName(int32 InWidth,int32 InHeight,const FFrameRate & InFrameRate,EMediaIOStandardType InStandard)
```

AST · строки 150–178

```
152 Объявляет — const FMediaIOCommonDisplayModeInfo* Mode = Find(InWidth, InHeight, InFrameRate, InStandard);
153 Если (Mode)
155   Возвращает Mode->Name
158 Объявляет — FNumberFormattingOptions FpsFormattingOptions;
159 Вызывает FpsFormattingOptions.SetAlwaysSign(false) .SetUseGrouping(false) .SetMaximumFractionalDigits(2)
163 Объявляет — FText Standard = FText::GetEmpty();
164 Выбор ветви — switch(InStandard)
166   Ветка EMediaIOStandardType::Interlaced
166     Записывает в Standard значение LOCTEXT("Interlaced_Short", "i")
166     Выходит из ближайшего цикла или switch — break;
167   Ветка EMediaIOStandardType::Progressive
167     Записывает в Standard значение LOCTEXT("Progressive_Short", "p")
167     Выходит из ближайшего цикла или switch — break;
168   Ветка EMediaIOStandardType::ProgressiveSegmentedFrame
168     Записывает в Standard значение LOCTEXT("ProgressiveSegmentedFrame_Short", "psf")
168     Выходит из ближайшего цикла или switch — break;
171 Объявляет — const FMediaIOCommonDisplayModeResolutionInfo* Resolution = Find(InWidth, InHeight);
172 Если (Resolution)
174   Возвращает FText::Format(LOCTEXT("Undefined_Mode", "{0}x{1}{2}"), Resolution->Name, FText::AsNumber(InFrameRate.AsDecimal(), &FpsFormattingOptions), Standard)
177 Возвращает FText::Format(LOCTEXT("Undefined_ModeResolution", "{0}x{1}x{2}{3}"), FText::AsNumber(InWidth), FText::AsNumber(InHeight), FText::AsNumber(InFrameRate.AsDecimal(), &FpsFormattingOptions), Standard)
```

<a id="sym-456376"></a>

## MediaIOCoreDefinitions::GetTransportString

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOCoreDefinitions.cpp, строка 31 · function

```
const TCHAR * MediaIOCoreDefinitions::GetTransportString(EMediaIOTransportType InLinkType,EMediaIOQuadLinkTransportType InQuadLinkType)
```

AST · строки 31–53

```
33 Объявляет — const TCHAR* Result = MediaIOCoreDefinitions::SingleStr;
34 Выбор ветви — switch (InLinkType)
36   Ветка EMediaIOTransportType::DualLink
37     Записывает в Result значение MediaIOCoreDefinitions::DualStr
38     Выходит из ближайшего цикла или switch — break;
39   Ветка EMediaIOTransportType::HDMI
40     Записывает в Result значение MediaIOCoreDefinitions::HDMIStr
41     Выходит из ближайшего цикла или switch — break;
42   Ветка EMediaIOTransportType::QuadLink
44     Записывает в Result значение MediaIOCoreDefinitions::QuadSquareStr
45     Если (InQuadLinkType == EMediaIOQuadLinkTransportType::TwoSampleInterleave)
47       Записывает в Result значение MediaIOCoreDefinitions::QuadTsiStr
49     Выходит из ближайшего цикла или switch — break;
52 Возвращает Result
```

<a id="sym-456377"></a>

## FMediaIODevice::FMediaIODevice

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOCoreDefinitions.cpp, строка 60 · function

```
FMediaIODevice::FMediaIODevice()
```

AST · строки 60–62

```
61 Инициализирует — : DeviceIdentifier(MediaIOCoreDefinitions::InvalidDeviceIdentifier)
62 Пустое тело функции.
```

<a id="sym-456378"></a>

## FMediaIODevice::operator ==

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOCoreDefinitions.cpp, строка 65 · function

```
bool FMediaIODevice::operator ==(const FMediaIODevice & Other) const
```

Результат определяет оператор == для левого операнда Other.DeviceIdentifier и правого операнда DeviceIdentifier.

AST · строки 65–68

```
67 Возвращает Other.DeviceIdentifier == DeviceIdentifier
```

<a id="sym-456379"></a>

## FMediaIODevice::IsValid

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOCoreDefinitions.cpp, строка 71 · function

```
bool FMediaIODevice::IsValid() const
```

Результат определяет оператор != для левого операнда DeviceIdentifier и правого операнда MediaIOCoreDefinitions::InvalidDeviceIdentifier.

AST · строки 71–74

```
73 Возвращает DeviceIdentifier != MediaIOCoreDefinitions::InvalidDeviceIdentifier
```

<a id="sym-456380"></a>

## FMediaIOConnection::FMediaIOConnection

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOCoreDefinitions.cpp, строка 80 · function

```
FMediaIOConnection::FMediaIOConnection()
```

AST · строки 80–85

```
81 Инициализирует — : Protocol(MediaIOCoreDefinitions::NAME_Protocol) , TransportType(EMediaIOTransportType::SingleLink) , QuadTransportType(EMediaIOQuadLinkTransportType::SquareDivision) , PortIdentifier(MediaIOCoreDefinitions::InvalidDevicePortIdentifier)
85 Пустое тело функции.
```

<a id="sym-456381"></a>

## FMediaIOConnection::operator ==

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOCoreDefinitions.cpp, строка 88 · function

```
bool FMediaIOConnection::operator ==(const FMediaIOConnection & Other) const
```

AST · строки 88–94

```
90 Возвращает Other.Device == Device && Other.TransportType == TransportType && Other.PortIdentifier == PortIdentifier && (Other.TransportType != EMediaIOTransportType::QuadLink || Other.QuadTransportType == QuadTransportType)
```

<a id="sym-456382"></a>

## FMediaIOConnection::ToUrl

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOCoreDefinitions.cpp, строка 97 · function

```
FString FMediaIOConnection::ToUrl() const
```

AST · строки 97–110

```
99 Если (IsValid())
101   Возвращает FString::Printf(TEXT("%s://%s%d/%s%d") , *Protocol.ToString() , MediaIOCoreDefinitions::DeviceStr , Device.DeviceIdentifier , MediaIOCoreDefinitions::GetTransportString(TransportType, QuadTransportType) , PortIdentifier )
109 Возвращает Protocol.ToString()
```

<a id="sym-456383"></a>

## FMediaIOConnection::IsValid

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOCoreDefinitions.cpp, строка 113 · function

```
bool FMediaIOConnection::IsValid() const
```

AST · строки 113–116

```
115 Возвращает Device.IsValid() && PortIdentifier != MediaIOCoreDefinitions::InvalidDevicePortIdentifier
```

<a id="sym-456384"></a>

## FMediaIOMode::FMediaIOMode

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOCoreDefinitions.cpp, строка 121 · function

```
FMediaIOMode::FMediaIOMode()
```

AST · строки 121–126

```
122 Инициализирует — : FrameRate(30, 1) , Resolution(1920, 1080) , Standard(EMediaIOStandardType::Progressive) , DeviceModeIdentifier(MediaIOCoreDefinitions::InvalidDeviceModeIdentifier)
126 Пустое тело функции.
```

<a id="sym-456385"></a>

## FMediaIOMode::operator ==

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOCoreDefinitions.cpp, строка 129 · function

```
bool FMediaIOMode::operator ==(const FMediaIOMode & Other) const
```

Результат определяет оператор == для левого операнда Other.DeviceModeIdentifier и правого операнда DeviceModeIdentifier.

AST · строки 129–132

```
131 Возвращает Other.DeviceModeIdentifier == DeviceModeIdentifier
```

<a id="sym-456386"></a>

## FMediaIOMode::GetModeName

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOCoreDefinitions.cpp, строка 135 · function

```
FText FMediaIOMode::GetModeName() const
```

AST · строки 135–147

```
137 Если (IsValid())
139   Объявляет — FFrameRate FieldFrameRate = FrameRate;
140   Если (Standard == EMediaIOStandardType::Interlaced)
142     Обновляет FieldFrameRate.Numerator операцией /= с 2
144   Возвращает FMediaIOCommonDisplayModes::GetMediaIOCommonDisplayModeInfoName(Resolution.X, Resolution.Y, FieldFrameRate, Standard)
146 Возвращает LOCTEXT("InvalidMode", "<Invalid>")
```

<a id="sym-456387"></a>

## FMediaIOMode::IsValid

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOCoreDefinitions.cpp, строка 150 · function

```
bool FMediaIOMode::IsValid() const
```

Результат определяет оператор != для левого операнда DeviceModeIdentifier и правого операнда MediaIOCoreDefinitions::InvalidDeviceModeIdentifier.

AST · строки 150–153

```
152 Возвращает DeviceModeIdentifier != MediaIOCoreDefinitions::InvalidDeviceModeIdentifier
```

<a id="sym-456388"></a>

## FMediaIOConfiguration::FMediaIOConfiguration

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOCoreDefinitions.cpp, строка 159 · function

```
FMediaIOConfiguration::FMediaIOConfiguration()
```

AST · строки 159–161

```
160 Инициализирует — : bIsInput(true)
161 Пустое тело функции.
```

<a id="sym-456389"></a>

## FMediaIOConfiguration::operator ==

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOCoreDefinitions.cpp, строка 164 · function

```
bool FMediaIOConfiguration::operator ==(const FMediaIOConfiguration & Other) const
```

AST · строки 164–169

```
166 Возвращает MediaConnection == Other.MediaConnection && MediaMode == Other.MediaMode && bIsInput == Other.bIsInput
```

<a id="sym-456390"></a>

## FMediaIOConfiguration::IsValid

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOCoreDefinitions.cpp, строка 172 · function

```
bool FMediaIOConfiguration::IsValid() const
```

AST · строки 172–175

```
174 Возвращает MediaConnection.IsValid() && MediaMode.IsValid()
```

<a id="sym-456391"></a>

## FMediaIOInputConfiguration::FMediaIOInputConfiguration

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOCoreDefinitions.cpp, строка 181 · function

```
FMediaIOInputConfiguration::FMediaIOInputConfiguration()
```

AST · строки 181–186

```
182 Инициализирует — : InputType(EMediaIOInputType::Fill) , KeyPortIdentifier(MediaIOCoreDefinitions::InvalidDevicePortIdentifier)
185 Записывает в MediaConfiguration.bIsInput значение true
```

<a id="sym-456392"></a>

## FMediaIOInputConfiguration::operator ==

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOCoreDefinitions.cpp, строка 189 · function

```
bool FMediaIOInputConfiguration::operator ==(const FMediaIOInputConfiguration & Other) const
```

AST · строки 189–203

```
191 Если (InputType == Other.InputType && MediaConfiguration == Other.MediaConfiguration)
193   Если (InputType == EMediaIOInputType::FillAndKey)
195     Если (KeyPortIdentifier != Other.KeyPortIdentifier)
197       Возвращает false
200   Возвращает true
202 Возвращает false
```

<a id="sym-456393"></a>

## FMediaIOInputConfiguration::IsValid

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOCoreDefinitions.cpp, строка 205 · function

```
bool FMediaIOInputConfiguration::IsValid() const
```

AST · строки 205–220

```
207 Объявляет — bool bResult = false;
208 Если (MediaConfiguration.IsValid())
210   Записывает в bResult значение true
211   Если (InputType == EMediaIOInputType::FillAndKey)
213     Если (KeyPortIdentifier == MediaIOCoreDefinitions::InvalidDevicePortIdentifier)
215       Записывает в bResult значение false
219 Возвращает bResult
```

<a id="sym-456394"></a>

## FMediaIOOutputConfiguration::FMediaIOOutputConfiguration

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOCoreDefinitions.cpp, строка 225 · function

```
FMediaIOOutputConfiguration::FMediaIOOutputConfiguration()
```

AST · строки 225–232

```
226 Инициализирует — : OutputType(EMediaIOOutputType::Fill) , KeyPortIdentifier(MediaIOCoreDefinitions::InvalidDevicePortIdentifier) , OutputReference(EMediaIOReferenceType::FreeRun) , ReferencePortIdentifier(MediaIOCoreDefinitions::InvalidDevicePortIdentifier)
231 Записывает в MediaConfiguration.bIsInput значение false
```

<a id="sym-456395"></a>

## FMediaIOOutputConfiguration::operator ==

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOCoreDefinitions.cpp, строка 235 · function

```
bool FMediaIOOutputConfiguration::operator ==(const FMediaIOOutputConfiguration & Other) const
```

AST · строки 235–258

```
237 Если (OutputType == Other.OutputType && MediaConfiguration == Other.MediaConfiguration && OutputReference == Other.OutputReference)
241   Если (OutputType == EMediaIOOutputType::FillAndKey)
243     Если (KeyPortIdentifier != Other.KeyPortIdentifier)
245       Возвращает false
248   Если (OutputReference == EMediaIOReferenceType::Input)
250     Если (ReferencePortIdentifier != Other.ReferencePortIdentifier)
252       Возвращает false
255   Возвращает true
257 Возвращает false
```

<a id="sym-456396"></a>

## FMediaIOOutputConfiguration::IsValid

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOCoreDefinitions.cpp, строка 261 · function

```
bool FMediaIOOutputConfiguration::IsValid() const
```

AST · строки 261–283

```
263 Объявляет — bool bResult = false;
264 Если (MediaConfiguration.IsValid())
266   Записывает в bResult значение true
267   Если (OutputType == EMediaIOOutputType::FillAndKey)
269     Если (KeyPortIdentifier == MediaIOCoreDefinitions::InvalidDevicePortIdentifier)
271       Записывает в bResult значение false
274   Если (OutputReference == EMediaIOReferenceType::Input)
276     Если (ReferencePortIdentifier == MediaIOCoreDefinitions::InvalidDevicePortIdentifier)
278       Записывает в bResult значение false
282 Возвращает bResult
```

<a id="sym-456397"></a>

## FMediaIOVideoTimecodeConfiguration::IsValid

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOCoreDefinitions.cpp, строка 285 · function

```
bool FMediaIOVideoTimecodeConfiguration::IsValid() const
```

AST · строки 285–288

```
287 Возвращает TimecodeFormat != EMediaIOAutoDetectableTimecodeFormat::None && MediaConfiguration.IsValid()
```

<a id="sym-456398"></a>

## FMediaIOVideoTimecodeConfiguration::operator ==

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOCoreDefinitions.cpp, строка 290 · function

```
bool FMediaIOVideoTimecodeConfiguration::operator ==(const FMediaIOVideoTimecodeConfiguration & Other) const
```

AST · строки 290–294

```
292 Возвращает MediaConfiguration == Other.MediaConfiguration && TimecodeFormat == Other.TimecodeFormat
```

<a id="sym-456399"></a>

## FMediaIOVideoTimecodeConfiguration::ToText

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOCoreDefinitions.cpp, строка 296 · function

```
FText FMediaIOVideoTimecodeConfiguration::ToText(bool bAutoDetected) const
```

AST · строки 296–338

```
298 Если (bAutoDetected)
300   Объявляет — const FText ConfigurationText = FText::Format(LOCTEXT("FMediaIOAutoDetectConfigurationToText", "{0} [device{1}/{2}{3}]") , FText::FromName(MediaConfiguration.MediaConnection.Device.DeviceName) , FText::AsNumber(MediaConfiguration.MediaConnection.Device.DeviceIdentifier) , IMediaIOCoreDeviceProvider::GetTransportName(MediaConfiguration.MediaConnection.TransportType, MediaConfiguration.MediaConnection.QuadTransportType) , FText::AsNumber(MediaConfiguration.MediaConnection.PortIdentifier) );
307   Возвращает FText::Format(LOCTEXT("MediaTimecodeAutoDetectConfigurationRefText", "{0} / Auto"), ConfigurationText)
310 Если (IsValid())
312   Объявляет — FText Timecode = LOCTEXT("InvalidTimecode", "<Invalid>");
313   Выбор ветви — switch(TimecodeFormat)
315     Ветка EMediaIOAutoDetectableTimecodeFormat::LTC
316       Записывает в Timecode значение LOCTEXT("LTCLabel", "LTC")
317       Выходит из ближайшего цикла или switch — break;
318     Ветка EMediaIOAutoDetectableTimecodeFormat::VITC
319       Записывает в Timecode значение LOCTEXT("VITCLabel", "VITC")
320       Выходит из ближайшего цикла или switch — break;
323   Объявляет — FText ConfigurationText = FText::Format(LOCTEXT("FMediaIOConfigurationToText", "{0} - {1} [device{2}/{3}{4}/{5}]") , MediaConfiguration.bIsInput ? LOCTEXT("In", "In") : LOCTEXT("Out", "Out") , FText::FromName(MediaConfiguration.MediaConnection.Device.DeviceName) , FText::AsNumber(MediaConfiguration.MediaConnection.Device.DeviceIdentifier) , IMediaIOCoreDeviceProvider::GetTransportName(MediaConfiguration.MediaConnection.TransportType, MediaConfiguration.MediaConnection.QuadTransportType) , FText::AsNumber(MediaConfiguration.MediaConnection.PortIdentifier) , MediaConfiguration.MediaMode.GetModeName() );
332   Возвращает FText::Format(LOCTEXT("MediaTimecodeConfigurationRefText", "{0}/{1}") , ConfigurationText , Timecode )
337 Возвращает LOCTEXT("InvalidConfiguration", "<Invalid>")
```

<a id="sym-456400"></a>

## UE::MediaIOCore::FDeinterlacer::Deinterlace

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOCoreDeinterlacer.cpp, строка 19 · function

```
TArray<TSharedRef<FMediaIOCoreTextureSampleBase>> UE::MediaIOCore::FDeinterlacer::Deinterlace(const FVideoFrame & InVideoFrame) const
```

AST · строки 19–40

```
21 Объявляет — TArray<TSharedRef<FMediaIOCoreTextureSampleBase>> Samples;
23 Объявляет — const TSharedPtr<FMediaIOCoreTextureSampleBase> TextureSample = AcquireSampleDelegate.Execute();
25 Если (TextureSample && TextureSample->Initialize(InVideoFrame.VideoBuffer , InVideoFrame.BufferSize , InVideoFrame.Stride , InVideoFrame.Width , InVideoFrame.Height , InVideoFrame.SampleFormat , InVideoFrame.Time , InVideoFrame.FrameRate , InVideoFrame.Timecode , InVideoFrame.SourceColorSettings))
36   Вызывает Samples.Add(TextureSample.ToSharedRef())
39 Возвращает Samples
```

<a id="sym-456401"></a>

## UE::MediaIOCore::FBobDeinterlacer::Deinterlace

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOCoreDeinterlacer.cpp, строка 42 · function

```
TArray<TSharedRef<FMediaIOCoreTextureSampleBase>> UE::MediaIOCore::FBobDeinterlacer::Deinterlace(const FVideoFrame & InVideoFrame) const
```

AST · строки 42–112

```
44 Объявляет — TArray<TSharedRef<FMediaIOCoreTextureSampleBase>> Samples;
46 Объявляет — const TSharedPtr<FMediaIOCoreTextureSampleBase> TextureSampleEven = AcquireSampleDelegate.Execute();
47 Объявляет — const TSharedPtr<FMediaIOCoreTextureSampleBase> TextureSampleOdd = AcquireSampleDelegate.Execute();
49 Если (TextureSampleEven && TextureSampleOdd)
51   Объявляет — TArray<uint8> EvenBuffer;
52   Вызывает EvenBuffer.Reserve(InVideoFrame.BufferSize)
54   Объявляет — TArray<uint8> OddBuffer;
55   Вызывает OddBuffer.Reserve(InVideoFrame.BufferSize)
57   Цикл — for (uint32 IndexY = (InterlaceFieldOrder == EMediaIOInterlaceFieldOrder::TopFieldFirst ? 0 : 1); IndexY < InVideoFrame.Height; IndexY += 2)
59     Объявляет — const uint8* Source = reinterpret_cast<const uint8*>(InVideoFrame.VideoBuffer) + (IndexY * InVideoFrame.Stride);
60     Вызывает EvenBuffer.Append(Source, InVideoFrame.Stride)
61     Вызывает EvenBuffer.Append(Source, InVideoFrame.Stride)
64   Цикл — for (uint32 IndexY = (InterlaceFieldOrder == EMediaIOInterlaceFieldOrder::TopFieldFirst ? 1 : 0); IndexY < InVideoFrame.Height; IndexY += 2)
66     Объявляет — const uint8* Source = reinterpret_cast<const uint8*>(InVideoFrame.VideoBuffer) + (IndexY * InVideoFrame.Stride);
67     Вызывает OddBuffer.Append(Source, InVideoFrame.Stride)
68     Вызывает OddBuffer.Append(Source, InVideoFrame.Stride)
77   Объявляет — const FTimespan FieldDuration = CVarDeinterlacerStaggerFrames.GetValueOnAnyThread() ? FTimespan(ETimespan::TicksPerSecond * InVideoFrame.FrameRate.AsInterval()) : FTimespan::Zero();
81   Если (TextureSampleEven->Initialize( MoveTemp(EvenBuffer) , InVideoFrame.Stride , InVideoFrame.Width , InVideoFrame.Height , InVideoFrame.SampleFormat , InVideoFrame.Time , InVideoFrame.FrameRate , InVideoFrame.Timecode , InVideoFrame.SourceColorSettings))
92     Вызывает Samples.Add(TextureSampleEven.ToSharedRef())
96   Если (Samples.Num() && TextureSampleOdd->Initialize( MoveTemp(OddBuffer) , InVideoFrame.Stride , InVideoFrame.Width , InVideoFrame.Height , InVideoFrame.SampleFormat , InVideoFrame.Time + FieldDuration , InVideoFrame.FrameRate , InVideoFrame.Timecode , InVideoFrame.SourceColorSettings))
107     Вызывает Samples.Add(TextureSampleOdd.ToSharedRef())
111 Возвращает Samples
```

<a id="sym-456402"></a>

## UE::MediaIOCore::FBlendDeinterlacer::Deinterlace

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOCoreDeinterlacer.cpp, строка 114 · function

```
TArray<TSharedRef<FMediaIOCoreTextureSampleBase>> UE::MediaIOCore::FBlendDeinterlacer::Deinterlace(const FVideoFrame & InVideoFrame) const
```

AST · строки 114–168

```
116 Объявляет — TArray<TSharedRef<FMediaIOCoreTextureSampleBase>> Samples;
118 Если (const TSharedPtr<FMediaIOCoreTextureSampleBase> TextureSample = AcquireSampleDelegate.Execute())
120   Объявляет — TArray<uint8> OutputBuffer;
121   Вызывает OutputBuffer.AddZeroed(InVideoFrame.BufferSize)
123   Объявляет — const uint8* Source = static_cast<const uint8*>(InVideoFrame.VideoBuffer);
124   Объявляет — const uint32 Stride = InVideoFrame.Stride;
125   Объявляет — const uint32 Height = InVideoFrame.Height;
127   Объявляет — const uint32 TopFieldParity = (InterlaceFieldOrder == EMediaIOInterlaceFieldOrder::TopFieldFirst) ? 0 : 1;
132   Вызывает ParallelFor(Height / 2, [&](int32 PairIndex) { const uint32 TopY = static_cast<uint32>(PairIndex) * 2 + TopFieldParity; const uint32 BotY = TopY ^ 1; const uint8* TopLine = Source + (TopY * Stride); const uint8* BotLine = Source + (BotY * Stride); const uint32 OutY0 = static_cast<uint32>(PairIndex) * 2; uint8* DestA = OutputBuffer.GetData() + (OutY0 * Stride); uint8* DestB = OutputBuffer.GetData() + ((OutY0 + 1) * Stride); for (uint32 X = 0; X < Stride; X++) { const uint8 Avg = static_cast<uint8>(FMath::DivideAndRoundUp(TopLine[X] + BotLine[X], 2)); DestA[X] = Avg; DestB[X] = Avg; } })
152   Если (TextureSample->Initialize( MoveTemp(OutputBuffer) , InVideoFrame.Stride , InVideoFrame.Width , InVideoFrame.Height , InVideoFrame.SampleFormat , InVideoFrame.Time , InVideoFrame.FrameRate , InVideoFrame.Timecode , InVideoFrame.SourceColorSettings))
163     Вызывает Samples.Add(TextureSample.ToSharedRef())
167 Возвращает Samples
```

<a id="sym-456403"></a>

## UE::MediaIOCore::FBlendDeinterlacer::Deinterlace::__anon9d7bb3980102

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOCoreDeinterlacer.cpp, строка 133 · function

```
UE::MediaIOCore::FBlendDeinterlacer::Deinterlace::__anon9d7bb3980102(int32 PairIndex)
```

Лямбда AST · строки 133–150

```
132 Захват лямбды — [&]
134 Объявляет — const uint32 TopY = static_cast<uint32>(PairIndex) * 2 + TopFieldParity;
135 Объявляет — const uint32 BotY = TopY ^ 1;
137 Объявляет — const uint8* TopLine = Source + (TopY * Stride);
138 Объявляет — const uint8* BotLine = Source + (BotY * Stride);
140 Объявляет — const uint32 OutY0 = static_cast<uint32>(PairIndex) * 2;
141 Объявляет — uint8* DestA = OutputBuffer.GetData() + (OutY0 * Stride);
142 Объявляет — uint8* DestB = OutputBuffer.GetData() + ((OutY0 + 1) * Stride);
144 Цикл — for (uint32 X = 0; X < Stride; X++)
146   Объявляет — const uint8 Avg = static_cast<uint8>(FMath::DivideAndRoundUp(TopLine[X] + BotLine[X], 2));
147   Записывает в DestA[X] значение Avg
148   Записывает в DestB[X] значение Avg
```

<a id="sym-456404"></a>

## UE::MediaIOCore::FDiscardDeinterlacer::Deinterlace

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOCoreDeinterlacer.cpp, строка 170 · function

```
TArray<TSharedRef<FMediaIOCoreTextureSampleBase>> UE::MediaIOCore::FDiscardDeinterlacer::Deinterlace(const FVideoFrame & InVideoFrame) const
```

AST · строки 170–201

```
172 Объявляет — TArray<TSharedRef<FMediaIOCoreTextureSampleBase>> Samples;
173 Если (const TSharedPtr<FMediaIOCoreTextureSampleBase> TextureSample = AcquireSampleDelegate.Execute())
175   Объявляет — TArray<uint8> Buffer;
176   Вызывает Buffer.Reserve(InVideoFrame.BufferSize)
178   Цикл — for (uint32 YIndex = InterlaceFieldOrder == EMediaIOInterlaceFieldOrder::TopFieldFirst ? 0 : 1; YIndex < InVideoFrame.Height; YIndex += 2)
180     Объявляет — const uint8* Source = reinterpret_cast<const uint8*>(InVideoFrame.VideoBuffer) + (YIndex * InVideoFrame.Stride);
181     Вызывает Buffer.Append(Source, InVideoFrame.Stride)
182     Вызывает Buffer.Append(Source, InVideoFrame.Stride)
185   Если (TextureSample->Initialize( MoveTemp(Buffer) , InVideoFrame.Stride , InVideoFrame.Width , InVideoFrame.Height , InVideoFrame.SampleFormat , InVideoFrame.Time , InVideoFrame.FrameRate , InVideoFrame.Timecode , InVideoFrame.SourceColorSettings))
196     Вызывает Samples.Add(TextureSample.ToSharedRef())
200 Возвращает Samples
```

<a id="sym-456405"></a>

## IMediaIOCoreDeviceProvider::GetTransportName

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOCoreDeviceProvider.cpp, строка 10 · function

```
FText IMediaIOCoreDeviceProvider::GetTransportName(EMediaIOTransportType InLinkType,EMediaIOQuadLinkTransportType InQuadLinkType)
```

AST · строки 10–30

```
12 Объявляет — FText Transport = LOCTEXT("Single", "single");
13 Если (InLinkType == EMediaIOTransportType::DualLink)
15   Записывает в Transport значение LOCTEXT("Dual", "dual")
17 Иначе
17   Если (InLinkType == EMediaIOTransportType::QuadLink && InQuadLinkType == EMediaIOQuadLinkTransportType::SquareDivision)
19     Записывает в Transport значение LOCTEXT("QuadSquare", "quadSQ")
21   Иначе
21     Если (InLinkType == EMediaIOTransportType::QuadLink && InQuadLinkType == EMediaIOQuadLinkTransportType::TwoSampleInterleave)
23       Записывает в Transport значение LOCTEXT("QuadTSI", "quadSI")
25     Иначе
25       Если (InLinkType == EMediaIOTransportType::HDMI)
27         Записывает в Transport значение LOCTEXT("HDMI", "HDMI")
29 Возвращает Transport
```

<a id="sym-456406"></a>

## IMediaIOCoreDeviceProvider::ToText

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOCoreDeviceProvider.cpp, строка 32 · function

```
FText IMediaIOCoreDeviceProvider::ToText(const FMediaIOConfiguration & InConfiguration,bool bInIsAutoDetected) const
```

AST · строки 32–56

```
34 Если (bInIsAutoDetected)
36   Возвращает FText::Format(LOCTEXT("FMediaIOConfigurationToTextAutoDetect", "{0} - {1} [device{2}/{3}{4}/auto]") , InConfiguration.bIsInput ? LOCTEXT("In", "In") : LOCTEXT("Out", "Out") , FText::FromName(InConfiguration.MediaConnection.Device.DeviceName) , FText::AsNumber(InConfiguration.MediaConnection.Device.DeviceIdentifier) , GetTransportName(InConfiguration.MediaConnection.TransportType, InConfiguration.MediaConnection.QuadTransportType) , FText::AsNumber(InConfiguration.MediaConnection.PortIdentifier) )
44 Если (InConfiguration.IsValid())
46   Возвращает FText::Format(LOCTEXT("FMediaIOConfigurationToText", "{0} - {1} [device{2}/{3}{4}/{5}]") , InConfiguration.bIsInput ? LOCTEXT("In", "In") : LOCTEXT("Out", "Out") , FText::FromName(InConfiguration.MediaConnection.Device.DeviceName) , FText::AsNumber(InConfiguration.MediaConnection.Device.DeviceIdentifier) , GetTransportName(InConfiguration.MediaConnection.TransportType, InConfiguration.MediaConnection.QuadTransportType) , FText::AsNumber(InConfiguration.MediaConnection.PortIdentifier) , InConfiguration.MediaMode.GetModeName() )
55 Возвращает LOCTEXT("Invalid", "<Invalid>")
```

<a id="sym-456407"></a>

## IMediaIOCoreDeviceProvider::ToText

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOCoreDeviceProvider.cpp, строка 59 · function

```
FText IMediaIOCoreDeviceProvider::ToText(const FMediaIOConnection & InConnection) const
```

AST · строки 59–71

```
61 Если (InConnection.IsValid())
63   Возвращает FText::Format(LOCTEXT("FMediaIOConnectionToText", "{0} [device{1}/{2}{3}]") , FText::FromName(InConnection.Device.DeviceName) , FText::AsNumber(InConnection.Device.DeviceIdentifier) , GetTransportName(InConnection.TransportType, InConnection.QuadTransportType) , FText::AsNumber(InConnection.PortIdentifier) )
70 Возвращает LOCTEXT("Invalid", "<Invalid>")
```

<a id="sym-456408"></a>

## IMediaIOCoreDeviceProvider::ToText

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOCoreDeviceProvider.cpp, строка 74 · function

```
FText IMediaIOCoreDeviceProvider::ToText(const FMediaIODevice & InDevice) const
```

AST · строки 74–84

```
76 Если (InDevice.IsValid())
78   Возвращает FText::Format(LOCTEXT("FMediaIODeviceToText", "{0} [device{1}]") , FText::FromName(InDevice.DeviceName) , InDevice.DeviceIdentifier )
83 Возвращает LOCTEXT("Invalid", "<Invalid>")
```

<a id="sym-456409"></a>

## IMediaIOCoreDeviceProvider::ToText

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOCoreDeviceProvider.cpp, строка 87 · function

```
FText IMediaIOCoreDeviceProvider::ToText(const FMediaIOMode & InMode) const
```

Возвращает результат InMode.GetModeName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–90

```
89 Возвращает InMode.GetModeName()
```

<a id="sym-456410"></a>

## IMediaIOCoreDeviceProvider::ToText

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOCoreDeviceProvider.cpp, строка 93 · function

```
FText IMediaIOCoreDeviceProvider::ToText(const FMediaIOInputConfiguration & InConfiguration) const
```

AST · строки 93–116

```
95 Если (InConfiguration.IsValid())
97   Объявляет — FText KeyText = FText::GetEmpty();
98   Если (InConfiguration.InputType == EMediaIOInputType::FillAndKey)
100     Записывает в KeyText значение FText::Format(LOCTEXT("FMediaIOInputConfigurationKeyToText", " - Key[{0}{1}]") , GetTransportName(InConfiguration.MediaConfiguration.MediaConnection.TransportType, InConfiguration.MediaConfiguration.MediaConnection.QuadTransportType) , FText::AsNumber(InConfiguration.KeyPortIdentifier) )
106   Возвращает FText::Format(LOCTEXT("FMediaIOInputConfigurationToText", "Fill - {0} [device{1}/{2}{3}/{4}{5}]") , FText::FromName(InConfiguration.MediaConfiguration.MediaConnection.Device.DeviceName) , FText::AsNumber(InConfiguration.MediaConfiguration.MediaConnection.Device.DeviceIdentifier) , GetTransportName(InConfiguration.MediaConfiguration.MediaConnection.TransportType, InConfiguration.MediaConfiguration.MediaConnection.QuadTransportType) , FText::AsNumber(InConfiguration.MediaConfiguration.MediaConnection.PortIdentifier) , InConfiguration.MediaConfiguration.MediaMode.GetModeName() , KeyText )
115 Возвращает LOCTEXT("Invalid", "<Invalid>")
```

<a id="sym-456411"></a>

## IMediaIOCoreDeviceProvider::ToText

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOCoreDeviceProvider.cpp, строка 119 · function

```
FText IMediaIOCoreDeviceProvider::ToText(const FMediaIOOutputConfiguration & InConfiguration) const
```

AST · строки 119–160

```
121 Если (InConfiguration.IsValid())
123   Объявляет — FText KeyText = FText::GetEmpty();
124   Если (InConfiguration.OutputType == EMediaIOOutputType::FillAndKey)
126     Записывает в KeyText значение FText::Format(LOCTEXT("FMediaIOOutputConfigurationKeyToText", " - Key[{0}{1}]") , GetTransportName(InConfiguration.MediaConfiguration.MediaConnection.TransportType, InConfiguration.MediaConfiguration.MediaConnection.QuadTransportType) , FText::AsNumber(InConfiguration.KeyPortIdentifier) )
132   Объявляет — FText ReferenceText = FText::GetEmpty();
133   Если (InConfiguration.OutputReference == EMediaIOReferenceType::Input)
135     Записывает в ReferenceText значение FText::Format(LOCTEXT("FMediaIOOutputConfigurationRefToText", " - Ref[{0}{1}]") , GetTransportName(InConfiguration.MediaConfiguration.MediaConnection.TransportType, InConfiguration.MediaConfiguration.MediaConnection.QuadTransportType) , FText::AsNumber(InConfiguration.ReferencePortIdentifier) )
140   Иначе
140     Если (InConfiguration.OutputReference == EMediaIOReferenceType::External)
142       Записывает в ReferenceText значение LOCTEXT("External", "External")
144     Иначе
144       Если (InConfiguration.OutputReference == EMediaIOReferenceType::FreeRun)
146         Записывает в ReferenceText значение LOCTEXT("FreeRun", "FreeRun")
149   Возвращает FText::Format(LOCTEXT("FMediaIOOutputConfigurationToText", "Fill - {0} [device{1}/{2}{3}/{4}]{5}{6}") , FText::FromName(InConfiguration.MediaConfiguration.MediaConnection.Device.DeviceName) , FText::AsNumber(InConfiguration.MediaConfiguration.MediaConnection.Device.DeviceIdentifier) , GetTransportName(InConfiguration.MediaConfiguration.MediaConnection.TransportType, InConfiguration.MediaConfiguration.MediaConnection.QuadTransportType) , FText::AsNumber(InConfiguration.MediaConfiguration.MediaConnection.PortIdentifier) , InConfiguration.MediaConfiguration.MediaMode.GetModeName() , KeyText , ReferenceText )
159 Возвращает LOCTEXT("Invalid", "<Invalid>")
```

<a id="sym-456412"></a>

## UE::MediaIOCore::InterlaceFieldSync::IsEnabled

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOCoreDisplayedFieldRegistry.cpp, строка 36 · function

```
bool UE::MediaIOCore::InterlaceFieldSync::IsEnabled()
```

Возвращает результат CVarEnabled.GetValueOnAnyThread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает CVarEnabled.GetValueOnAnyThread()
```

<a id="sym-456413"></a>

## UE::MediaIOCore::InterlaceFieldSync::GetSyncName

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOCoreDisplayedFieldRegistry.cpp, строка 41 · function

```
FName UE::MediaIOCore::InterlaceFieldSync::GetSyncName()
```

AST · строки 41–48

```
43 Если (!IsEnabled())
45   Возвращает NAME_None
47 Возвращает SyncTag
```

<a id="sym-456414"></a>

## UE::MediaIOCore::InterlaceFieldSync::GetInputSyncName

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOCoreDisplayedFieldRegistry.cpp, строка 50 · function

```
FName UE::MediaIOCore::InterlaceFieldSync::GetInputSyncName(const FString & InSourceUrl)
```

AST · строки 50–62

```
52 Если (!IsEnabled())
54   Возвращает NAME_None
56 Объявляет — const FString InputUrlFilter = CVarInputUrlFilter.GetValueOnAnyThread();
57 Если (!InputUrlFilter.IsEmpty() && !InSourceUrl.Contains(InputUrlFilter))
59   Возвращает NAME_None
61 Возвращает GetSyncName()
```

<a id="sym-456415"></a>

## UE::MediaIOCore::FDisplayedFieldRegistry::Get

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOCoreDisplayedFieldRegistry.cpp, строка 65 · function

```
FDisplayedFieldRegistry & UE::MediaIOCore::FDisplayedFieldRegistry::Get()
```

Границы Ctags · строки 65–69

```
67 Объявляет — static FDisplayedFieldRegistry Instance;
68 Возвращает Instance
```

<a id="sym-456416"></a>

## UE::MediaIOCore::FDisplayedFieldRegistry::Initialize

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOCoreDisplayedFieldRegistry.cpp, строка 71 · function

```
void UE::MediaIOCore::FDisplayedFieldRegistry::Initialize()
```

AST · строки 71–78

```
73 Объявляет — FDisplayedFieldRegistry& Self = Get();
74 Если (!Self.SampleRenderedHandle.IsValid())
76   Записывает в Self.SampleRenderedHandle значение FMediaDelegates::OnSampleRendered_RenderThread.AddStatic(&FDisplayedFieldRegistry::OnSampleRendered_RenderThread)
```

<a id="sym-456417"></a>

## UE::MediaIOCore::FDisplayedFieldRegistry::Shutdown

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOCoreDisplayedFieldRegistry.cpp, строка 80 · function

```
void UE::MediaIOCore::FDisplayedFieldRegistry::Shutdown()
```

AST · строки 80–92

```
82 Объявляет — FDisplayedFieldRegistry& Self = Get();
83 Если (Self.SampleRenderedHandle.IsValid())
85   Вызывает FMediaDelegates::OnSampleRendered_RenderThread.Remove(Self.SampleRenderedHandle)
86   Вызывает Self.SampleRenderedHandle.Reset()
89 Объявляет — FScopeLock Lock(&Self.CriticalSection);
90 Вызывает Self.PendingTags.Reset()
91 Вызывает Self.RecordsByTag.Reset()
```

<a id="sym-456418"></a>

## UE::MediaIOCore::FDisplayedFieldRegistry::TagSample

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOCoreDisplayedFieldRegistry.cpp, строка 94 · function

```
void UE::MediaIOCore::FDisplayedFieldRegistry::TagSample(const FMediaIOCoreTextureSampleBase * InSample,FName InSyncTag,EDisplayedFieldIdentity InField)
```

AST · строки 94–111

```
96 Если (!InSample || InSyncTag.IsNone())
98   Завершает вызов без значения
102 Объявляет — const IMediaTextureSample* Key = static_cast<const IMediaTextureSample*>(InSample);
104 Объявляет — FScopeLock Lock(&CriticalSection);
105 Если (PendingTags.Num() >= MaxPendingTags)
108   Вызывает PendingTags.Reset()
110 Вызывает PendingTags.Add(Key, FPendingTag{ InSyncTag, InField, Key->GetTime().Time.GetTicks() })
```

<a id="sym-456419"></a>

## UE::MediaIOCore::FDisplayedFieldRegistry::PropagateTag

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOCoreDisplayedFieldRegistry.cpp, строка 113 · function

```
void UE::MediaIOCore::FDisplayedFieldRegistry::PropagateTag(const FMediaIOCoreTextureSampleBase * InSource,const FMediaIOCoreTextureSampleBase * InProxy)
```

AST · строки 113–132

```
115 Если (!InSource || !InProxy)
117   Завершает вызов без значения
120 Объявляет — const IMediaTextureSample* SourceKey = static_cast<const IMediaTextureSample*>(InSource);
121 Объявляет — const IMediaTextureSample* ProxyKey = static_cast<const IMediaTextureSample*>(InProxy);
123 Объявляет — FScopeLock Lock(&CriticalSection);
124 Если (const FPendingTag* Found = PendingTags.Find(SourceKey))
127   Объявляет — FPendingTag Copy = *Found;
128   Записывает в Copy.ValidationTimeTicks значение ProxyKey->GetTime().Time.GetTicks()
129   Вызывает PendingTags.Add(ProxyKey, Copy)
130   Вызывает PendingTags.Remove(SourceKey)
```

<a id="sym-456420"></a>

## UE::MediaIOCore::FDisplayedFieldRegistry::Lookup

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOCoreDisplayedFieldRegistry.cpp, строка 134 · function

```
bool UE::MediaIOCore::FDisplayedFieldRegistry::Lookup(FName InSyncTag,uint64 InRenderFrame,EDisplayedFieldIdentity & OutField) const
```

AST · строки 134–150

```
136 Объявляет — FScopeLock Lock(&CriticalSection);
137 Если (const TArray<FRecord>* Records = RecordsByTag.Find(InSyncTag))
140   Цикл — for (int32 Index = Records->Num() - 1; Index >= 0; --Index)
142     Если ((*Records)[Index].RenderFrame == InRenderFrame)
144       Записывает в OutField значение (*Records)[Index].Field
145       Возвращает true
149 Возвращает false
```

<a id="sym-456421"></a>

## UE::MediaIOCore::FDisplayedFieldRegistry::Record

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOCoreDisplayedFieldRegistry.cpp, строка 152 · function

```
void UE::MediaIOCore::FDisplayedFieldRegistry::Record(FName InSyncTag,uint64 InRenderFrame,EDisplayedFieldIdentity InField)
```

AST · строки 152–161

```
154 Объявляет — FScopeLock Lock(&CriticalSection);
155 Объявляет — TArray<FRecord>& Records = RecordsByTag.FindOrAdd(InSyncTag);
156 Вызывает Records.Add(FRecord{ InRenderFrame, InField })
157 Если (Records.Num() > MaxRecordsPerTag)
159   Вызывает Records.RemoveAt(0, Records.Num() - MaxRecordsPerTag)
```

<a id="sym-456422"></a>

## UE::MediaIOCore::FDisplayedFieldRegistry::OnSampleRendered_RenderThread

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOCoreDisplayedFieldRegistry.cpp, строка 163 · function

```
void UE::MediaIOCore::FDisplayedFieldRegistry::OnSampleRendered_RenderThread(const FTextureResource *,TSharedPtr<IMediaTextureSample,ESPMode::ThreadSafe> InSample)
```

AST · строки 163–193

```
165 Если (!InSample)
167   Завершает вызов без значения
170 Объявляет — FDisplayedFieldRegistry& Self = Get();
171 Объявляет — const IMediaTextureSample* Key = InSample.Get();
173 Объявляет — FPendingTag Tag;
174 Объявляет — bool bFound = false;
176 Объявляет — FScopeLock Lock(&Self.CriticalSection);
177 Если (const FPendingTag* Found = Self.PendingTags.Find(Key))
180   Если (Found->ValidationTimeTicks == InSample->GetTime().Time.GetTicks())
182     Записывает в Tag значение *Found
183     Записывает в bFound значение true
185   Вызывает Self.PendingTags.Remove(Key)
189 Если (bFound && !Tag.SyncTag.IsNone())
191   Вызывает Self.Record(Tag.SyncTag, GFrameCounterRenderThread, Tag.Field)
```

<a id="sym-456423"></a>

## MediaIOCoreFileWriter::WriteRawFile

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOCoreFileWriter.cpp, строка 14 · function

```
void MediaIOCoreFileWriter::WriteRawFile(const FString & InFilename,uint8 * InBuffer,uint32 InSize,bool bAppend)
```

AST · строки 14–55

```
16 Ветка препроцессора — #if ALLOW_DEBUG_FILES
17   Если (!InFilename.IsEmpty())
19     Объявляет — FString OutputDirectory = FPaths::Combine(*FPaths::ProjectDir(), TEXT("Saved"), TEXT("Media"));
20     Вызывает FPaths::NormalizeDirectoryName(OutputDirectory)
22     Если (!FPaths::DirectoryExists(OutputDirectory))
24       Если (!IFileManager::Get().MakeDirectory(*OutputDirectory, true))
26         Завершает вызов без значения
30     Объявляет — FString OutputFilename = FPaths::Combine(OutputDirectory, InFilename);
33     Объявляет — FDateTime CurrentDateAndTime = FDateTime::Now();
34     Если (bAppend)
36       Обновляет OutputFilename операцией += с FString(".raw")
38     Иначе
40       Обновляет OutputFilename операцией += с FString("_") + CurrentDateAndTime.ToString() + FString(".raw")
43     Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
44     Если (bAppend || !PlatformFile.FileExists(*OutputFilename))
46       Объявляет — TUniquePtr<IFileHandle> FileHandle;
47       Вызывает FileHandle.Reset(PlatformFile.OpenWrite(*OutputFilename, bAppend))
48       Если (FileHandle)
50         Вызывает FileHandle->Write(InBuffer, InSize)
```

<a id="sym-456424"></a>

## DEFINE_LOG_CATEGORY

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOCoreModule.cpp, строка 14 · prototype

```
DEFINE_LOG_CATEGORY(LogMediaIOCore)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-456425"></a>

## FMediaIOCoreModule::StartupModule

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOCoreModule.cpp, строка 22 · function

```
void FMediaIOCoreModule::StartupModule()
```

AST · строки 22–29

```
24 Объявляет — FString PluginShaderDir = FPaths::Combine(IPluginManager::Get().FindPlugin(TEXT("MediaIOFramework"))->GetBaseDir(), TEXT("Shaders"));
25 Вызывает AddShaderSourceDirectoryMapping(TEXT("/MediaIOShaders"), PluginShaderDir)
28 Вызывает UE::MediaIOCore::FDisplayedFieldRegistry::Initialize()
```

<a id="sym-456426"></a>

## FMediaIOCoreModule::ShutdownModule

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOCoreModule.cpp, строка 31 · function

```
void FMediaIOCoreModule::ShutdownModule()
```

Передаёт управление UE::MediaIOCore::FDisplayedFieldRegistry::Shutdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 31–34

```
33 Вызывает UE::MediaIOCore::FDisplayedFieldRegistry::Shutdown()
```

<a id="sym-456427"></a>

## FMediaIOCoreModule::RegisterDeviceProvider

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOCoreModule.cpp, строка 36 · function

```
void FMediaIOCoreModule::RegisterDeviceProvider(IMediaIOCoreDeviceProvider * InProvider)
```

AST · строки 36–42

```
38 Если (InProvider)
40   Вызывает DeviceProviders.Add(InProvider)
```

<a id="sym-456428"></a>

## FMediaIOCoreModule::UnregisterDeviceProvider

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOCoreModule.cpp, строка 44 · function

```
void FMediaIOCoreModule::UnregisterDeviceProvider(IMediaIOCoreDeviceProvider * InProvider)
```

Передаёт управление DeviceProviders.RemoveSingleSwap с аргументами InProvider. Сам вызов записан как отдельная инструкция.

AST · строки 44–47

```
46 Вызывает DeviceProviders.RemoveSingleSwap(InProvider)
```

<a id="sym-456429"></a>

## FMediaIOCoreModule::GetDeviceProvider

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOCoreModule.cpp, строка 49 · function

```
IMediaIOCoreDeviceProvider * FMediaIOCoreModule::GetDeviceProvider(FName InProviderName)
```

AST · строки 49–59

```
51 Перебор — for(IMediaIOCoreDeviceProvider* DeviceProvider : DeviceProviders)
53   Если (DeviceProvider->GetFName() == InProviderName)
55     Возвращает DeviceProvider
58 Возвращает nullptr
```

<a id="sym-456430"></a>

## FMediaIOCoreModule::GetDeviceProviders

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOCoreModule.cpp, строка 61 · function

```
TConstArrayView<IMediaIOCoreDeviceProvider * > FMediaIOCoreModule::GetDeviceProviders() const
```

AST · строки 61–64

```
63 Возвращает DeviceProviders
```

<a id="sym-456431"></a>

## IMediaIOCoreModule::IsAvailable

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOCoreModule.cpp, строка 70 · function

```
bool IMediaIOCoreModule::IsAvailable()
```

AST · строки 70–73

```
72 Возвращает FModuleManager::Get().IsModuleLoaded("MediaIOCore")
```

<a id="sym-456432"></a>

## IMediaIOCoreModule::Get

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOCoreModule.cpp, строка 75 · function

```
IMediaIOCoreModule & IMediaIOCoreModule::Get()
```

Границы Ctags · строки 75–78

```
77 Возвращает FModuleManager::LoadModuleChecked<FMediaIOCoreModule>("MediaIOCore")
```

<a id="sym-456433"></a>

## IMPLEMENT_MODULE

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOCoreModule.cpp, строка 83 · prototype

```
IMPLEMENT_MODULE(FMediaIOCoreModule,MediaIOCore)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-456434"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOCoreModule.h, строка 6 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogMediaIOCore,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-456435"></a>

## UMediaIOCoreSubsystem::Initialize

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOCoreSubsystem.cpp, строка 8 · function

```
void UMediaIOCoreSubsystem::Initialize(FSubsystemCollectionBase & InCollection)
```

AST · строки 8–11

```
10 Записывает в DeviceDestroyedHandle значение FAudioDeviceManagerDelegates::OnAudioDeviceDestroyed.AddUObject(this, &UMediaIOCoreSubsystem::OnAudioDeviceDestroyed)
```

<a id="sym-456436"></a>

## UMediaIOCoreSubsystem::Deinitialize

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOCoreSubsystem.cpp, строка 13 · function

```
void UMediaIOCoreSubsystem::Deinitialize()
```

Передаёт управление FAudioDeviceManagerDelegates::OnAudioDeviceDestroyed.Remove с аргументами DeviceDestroyedHandle. Сам вызов записан как отдельная инструкция.

AST · строки 13–16

```
15 Вызывает FAudioDeviceManagerDelegates::OnAudioDeviceDestroyed.Remove(DeviceDestroyedHandle)
```

<a id="sym-456437"></a>

## UMediaIOCoreSubsystem::CreateAudioOutput

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOCoreSubsystem.cpp, строка 18 · function

```
TSharedPtr<FMediaIOAudioOutput> UMediaIOCoreSubsystem::CreateAudioOutput(const FCreateAudioOutputArgs & InArgs)
```

AST · строки 18–49

```
20 Объявляет — TSharedPtr<FMediaIOAudioCapture> MediaIOAudioCapture;
21 Операция — using FOnAudioCaptured = FMediaIOAudioCapture::FOnAudioCaptured;
23 Если (InArgs.AudioDeviceHandle.IsValid())
25   Если (const TSharedPtr<FMediaIOAudioCapture, ESPMode::ThreadSafe>* FoundMediaIOAudioCapture = MediaIOAudioCaptures.Find(InArgs.AudioDeviceHandle.GetDeviceID()))
27     Записывает в MediaIOAudioCapture значение *FoundMediaIOAudioCapture
29   Иначе
31     Объявляет — const FOnAudioCaptured OnAudioCapturedDelegate = FOnAudioCaptured::CreateUObject(this, &UMediaIOCoreSubsystem::OnBufferReceivedByCapture, InArgs.AudioDeviceHandle.GetDeviceID());
32     Записывает в MediaIOAudioCapture значение MediaIOAudioCaptures.Add(InArgs.AudioDeviceHandle.GetDeviceID(), MakeShared<FMediaIOAudioCapture>())
33     Вызывает MediaIOAudioCapture->Initialize(InArgs.AudioDeviceHandle, OnAudioCapturedDelegate)
36 Иначе
39   Если (!MainMediaIOAudioCapture)
41     Объявляет — const FOnAudioCaptured OnAudioCapturedDelegate = FOnAudioCaptured::CreateUObject(this, &UMediaIOCoreSubsystem::OnBufferReceivedByCapture, InArgs.AudioDeviceHandle.GetDeviceID());
42     Записывает в MainMediaIOAudioCapture значение MakeShared<FMainMediaIOAudioCapture>()
43     Вызывает MainMediaIOAudioCapture->Initialize(OnAudioCapturedDelegate)
45   Записывает в MediaIOAudioCapture значение MainMediaIOAudioCapture
48 Возвращает MediaIOAudioCapture->CreateAudioOutput(InArgs.NumOutputChannels, InArgs.TargetFrameRate, InArgs.MaxSampleLatency, InArgs.OutputSampleRate)
```

<a id="sym-456438"></a>

## UMediaIOCoreSubsystem::GetNumAudioInputChannels

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOCoreSubsystem.cpp, строка 51 · function

```
int32 UMediaIOCoreSubsystem::GetNumAudioInputChannels() const
```

AST · строки 51–58

```
53 Если (MainMediaIOAudioCapture)
55   Возвращает MainMediaIOAudioCapture->GetNumInputChannels()
57 Возвращает 0
```

<a id="sym-456439"></a>

## UMediaIOCoreSubsystem::OnAudioDeviceDestroyed

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOCoreSubsystem.cpp, строка 60 · function

```
void UMediaIOCoreSubsystem::OnAudioDeviceDestroyed(Audio::FDeviceId InAudioDeviceId)
```

AST · строки 60–66

```
62 Если (MediaIOAudioCaptures.Contains(InAudioDeviceId))
64   Вызывает MediaIOAudioCaptures.Remove(InAudioDeviceId)
```

<a id="sym-456440"></a>

## UMediaIOCoreSubsystem::OnBufferReceivedByCapture

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOCoreSubsystem.cpp, строка 68 · function

```
void UMediaIOCoreSubsystem::OnBufferReceivedByCapture(float * Data,int32 NumSamples,Audio::FDeviceId AudioDeviceID) const
```

Передаёт управление BufferReceivedDelegate.Broadcast с аргументами AudioDeviceID, Data, NumSamples. Сам вызов записан как отдельная инструкция.

AST · строки 68–71

```
70 Вызывает BufferReceivedDelegate.Broadcast(AudioDeviceID, Data, NumSamples)
```

<a id="sym-456441"></a>

## FMediaIOCoreTextureSampleConverter::Setup

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOCoreTextureSampleConverter.cpp, строка 9 · function

```
void FMediaIOCoreTextureSampleConverter::Setup(const TSharedPtr<FMediaIOCoreTextureSampleBase> & InSample)
```

Выполняет присваивание JITRProxySample из InSample. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 9–13

```
12 Записывает в JITRProxySample значение InSample
```

<a id="sym-456442"></a>

## FMediaIOCoreTextureSampleConverter::Convert

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOCoreTextureSampleConverter.cpp, строка 15 · function

```
bool FMediaIOCoreTextureSampleConverter::Convert(FRHICommandListImmediate & RHICmdList,FTextureRHIRef & InDestinationTexture,const FConversionHints & Hints)
```

AST · строки 15–35

```
17 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(JITR)
20 Объявляет — TSharedPtr<FMediaIOCoreTextureSampleBase> SamplePtr = JITRProxySample.Pin();
21 Если (SamplePtr.IsValid() == false)
23   Возвращает false
27 Объявляет — TSharedPtr<FMediaIOCorePlayerBase> PlayerPtr = SamplePtr->GetPlayer();
28 Если (PlayerPtr.IsValid() == false)
30   Возвращает false
34 Возвращает PlayerPtr->JustInTimeSampleRender_RenderThread(RHICmdList, InDestinationTexture, SamplePtr)
```

<a id="sym-456443"></a>

## FMediaIOCoreTextureSampleConverter::GetConverterInfoFlags

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOCoreTextureSampleConverter.cpp, строка 37 · function

```
uint32 FMediaIOCoreTextureSampleConverter::GetConverterInfoFlags() const
```

AST · строки 37–43

```
42 Возвращает IMediaTextureSampleConverter::ConverterInfoFlags_PreprocessOnly
```

<a id="sym-456444"></a>

## UE::MediaCaptureData::FCaptureFrameArgs::GetFormat

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOFrameManager.h, строка 30 · function

```
EPixelFormat UE::MediaCaptureData::FCaptureFrameArgs::GetFormat() const
```

AST · строки 30–37

```
32 Если (RDGResourceToCapture)
34   Возвращает RDGResourceToCapture->Desc.Format
36 Возвращает ResourceToCapture->GetFormat()
```

<a id="sym-456445"></a>

## UE::MediaCaptureData::FCaptureFrameArgs::HasValidResource

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOFrameManager.h, строка 39 · function

```
bool UE::MediaCaptureData::FCaptureFrameArgs::HasValidResource() const
```

AST · строки 39–42

```
41 Возвращает ResourceToCapture || RDGResourceToCapture
```

<a id="sym-456446"></a>

## UE::MediaCaptureData::FCaptureFrameArgs::GetSizeXY

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOFrameManager.h, строка 44 · function

```
FIntPoint UE::MediaCaptureData::FCaptureFrameArgs::GetSizeXY() const
```

AST · строки 44–51

```
46 Если (RDGResourceToCapture)
48   Возвращает FIntPoint(RDGResourceToCapture->Desc.GetSize().X, RDGResourceToCapture->Desc.GetSize().Y)
50 Возвращает ResourceToCapture->GetSizeXY()
```

<a id="sym-456447"></a>

## UE::MediaCaptureData::FCaptureFrameArgs::GetSizeX

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOFrameManager.h, строка 53 · function

```
int32 UE::MediaCaptureData::FCaptureFrameArgs::GetSizeX() const
```

AST · строки 53–56

```
55 Возвращает GetSizeXY().X
```

<a id="sym-456448"></a>

## UE::MediaCaptureData::FCaptureFrameArgs::GetSizeY

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOFrameManager.h, строка 58 · function

```
int32 UE::MediaCaptureData::FCaptureFrameArgs::GetSizeY() const
```

AST · строки 58–61

```
60 Возвращает GetSizeXY().Y
```

<a id="sym-456449"></a>

## UE::MediaCaptureData::FFrame::~FFrame

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOFrameManager.h, строка 67 · prototype

```
UE::MediaCaptureData::FFrame::~FFrame()
```

Явное объявление · строки 67–67

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-456450"></a>

## UE::MediaCaptureData::FFrame::GetId

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOFrameManager.h, строка 69 · prototype

```
int32 UE::MediaCaptureData::FFrame::GetId() const
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-456451"></a>

## UE::MediaCaptureData::FFrame::IsPending

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOFrameManager.h, строка 71 · prototype

```
bool UE::MediaCaptureData::FFrame::IsPending() const
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-456452"></a>

## UE::MediaCaptureData::FFrameManager::~FFrameManager

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOFrameManager.h, строка 80 · function

```
UE::MediaCaptureData::FFrameManager::~FFrameManager()
```

AST · строки 80–87

```
82 Вызывает ENQUEUE_RENDER_COMMAND(MediaCaptureFrameManagerCleaning)( [FramesToBeReleased = MoveTemp(Frames)](FRHICommandListImmediate& RHICmdList) mutable { FramesToBeReleased.Reset(); })
```

<a id="sym-456453"></a>

## UE::MediaCaptureData::FFrameManager::~FFrameManager::__anona3d586680102

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOFrameManager.h, строка 84 · function

```
UE::MediaCaptureData::FFrameManager::~FFrameManager::__anona3d586680102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 84–86

```
83 Захват лямбды — [FramesToBeReleased = MoveTemp(Frames)]
85 Вызывает FramesToBeReleased.Reset()
```

<a id="sym-456454"></a>

## UE::MediaCaptureData::FFrameManager::ForEachFrame

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOFrameManager.h, строка 90 · function

```
void UE::MediaCaptureData::FFrameManager::ForEachFrame(TFunctionRef<void (const TSharedPtr<FFrame> &)> Function)
```

AST · строки 90–96

```
92 Перебор — for (const TSharedPtr<FFrame>& Frame : Frames)
94   Вызывает Function(Frame)
```

<a id="sym-456455"></a>

## UE::MediaCaptureData::FFrameManager::GetFramesState

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOFrameManager.h, строка 99 · function

```
FString UE::MediaCaptureData::FFrameManager::GetFramesState()
```

AST · строки 99–109

```
101 Объявляет — TStringBuilder<256> ReadbackInfoBuilder;
102 Операция — ReadbackInfoBuilder << "\n"
103 Цикл — for (int32 Index = 0; Index < Frames.Num(); Index++)
105   Операция — ReadbackInfoBuilder << FString::Format(TEXT("Frame {0} State:  {1}\n"), { Index, Frames[Index]->IsPending() ? TEXT("Pending") : TEXT("Idle") })
108 Возвращает ReadbackInfoBuilder.ToString()
```

<a id="sym-456456"></a>

## UE::MediaCaptureData::FFrameManager::GetFrames

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOFrameManager.h, строка 112 · function

```
TConstArrayView<TSharedPtr<FFrame>> UE::MediaCaptureData::FFrameManager::GetFrames() const
```

AST · строки 112–115

```
114 Возвращает Frames
```

<a id="sym-456457"></a>

## UE::MediaCaptureData::FFrameManager::AddFrame

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOFrameManager.h, строка 118 · function

```
void UE::MediaCaptureData::FFrameManager::AddFrame(TSharedPtr<FFrame> NewFrame)
```

AST · строки 118–122

```
120 Вызывает AvailableFrames.Enqueue(NewFrame->GetId())
121 Вызывает Frames.Add(MoveTemp(NewFrame))
```

<a id="sym-456458"></a>

## UE::MediaCaptureData::FFrameManager::MarkAvailable

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOFrameManager.h, строка 125 · function

```
void UE::MediaCaptureData::FFrameManager::MarkAvailable(const FFrame & InFrame)
```

AST · строки 125–131

```
127 Если (ensure(!InFrame.IsPending()))
129   Вызывает AvailableFrames.Enqueue(InFrame.GetId())
```

<a id="sym-456459"></a>

## UE::MediaCaptureData::FFrameManager::MarkPending

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOFrameManager.h, строка 134 · function

```
void UE::MediaCaptureData::FFrameManager::MarkPending(const FFrame & InFrame)
```

AST · строки 134–140

```
136 Если (ensure(InFrame.IsPending()))
138   Вызывает PendingFrames.Enqueue(InFrame.GetId())
```

<a id="sym-456460"></a>

## UE::MediaCaptureData::FFrameManager::CompleteNextPending

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOFrameManager.h, строка 143 · function

```
void UE::MediaCaptureData::FFrameManager::CompleteNextPending(const FFrame & InFrame)
```

AST · строки 143–150

```
145 Объявляет — TOptional<int32> NextPending = PendingFrames.Dequeue();
146 Если (ensure(NextPending.IsSet() && InFrame.GetId() == NextPending.GetValue()))
148   Вызывает MarkAvailable(InFrame)
```

<a id="sym-456461"></a>

## UE::MediaCaptureData::FFrameManager::GetNextAvailable

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOFrameManager.h, строка 154 · function

```
TSharedPtr<FrameType> UE::MediaCaptureData::FFrameManager::GetNextAvailable()
```

AST · строки 154–174

```
156 Объявляет — TSharedPtr<FrameType> NextAvailableFrame;
158 Операция — static_assert(TIsDerivedFrom<FrameType, FFrame>::Value, "The frame type must derive from FFrame.");
159 Объявляет — TOptional<int32> NextAvailable = AvailableFrames.Dequeue();
160 Если (NextAvailable.IsSet())
162   Записывает в NextAvailableFrame значение StaticCastSharedPtr<FrameType>(Frames[NextAvailable.GetValue()])
167 Объявляет — TSharedPtr<FFrame> NextPendingFrame = PeekNextPending<FFrame>();
168 Если (NextPendingFrame && NextAvailableFrame)
170   Вызывает ensureMsgf(NextPendingFrame->GetId() != NextAvailableFrame->GetId(), TEXT("The next pending frame was the same as the next available frame, this should not have happened!"))
173 Возвращает NextAvailableFrame
```

<a id="sym-456462"></a>

## UE::MediaCaptureData::FFrameManager::PeekNextPending

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOFrameManager.h, строка 178 · function

```
TSharedPtr<FrameType> UE::MediaCaptureData::FFrameManager::PeekNextPending()
```

AST · строки 178–187

```
180 Операция — static_assert(TIsDerivedFrom<FrameType, FFrame>::Value, "The frame type must derive from FFrame.");
181 Если (const int32* NextPending = PendingFrames.Peek())
183   Возвращает StaticCastSharedPtr<FrameType>(Frames[*NextPending])
186 Возвращает nullptr
```

<a id="sym-456463"></a>

## UE::MediaCaptureData::FCaptureFrame::FCaptureFrame

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOFrameManager.h, строка 202 · function

```
UE::MediaCaptureData::FCaptureFrame::FCaptureFrame(int32 InFrameId)
```

AST · строки 202–205

```
203 Инициализирует — : FrameId(InFrameId)
204 Пустое тело функции.
```

<a id="sym-456464"></a>

## UE::MediaCaptureData::FCaptureFrame::GetId

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOFrameManager.h, строка 208 · function

```
int32 UE::MediaCaptureData::FCaptureFrame::GetId() const
```

AST · строки 208–211

```
210 Возвращает FrameId
```

<a id="sym-456465"></a>

## UE::MediaCaptureData::FCaptureFrame::IsPending

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOFrameManager.h, строка 214 · function

```
bool UE::MediaCaptureData::FCaptureFrame::IsPending() const
```

AST · строки 214–217

```
216 Возвращает bReadbackRequested || bDoingGPUCopy
```

<a id="sym-456466"></a>

## UE::MediaCaptureData::FCaptureFrame::HasValidResource

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOFrameManager.h, строка 220 · function

```
bool UE::MediaCaptureData::FCaptureFrame::HasValidResource() const
```

AST · строки 220–223

```
222 Возвращает GetTextureResource() || GetBufferResource()
```

<a id="sym-456467"></a>

## UE::MediaCaptureData::FCaptureFrame::IsTextureResource

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOFrameManager.h, строка 226 · prototype

```
bool UE::MediaCaptureData::FCaptureFrame::IsTextureResource() const
```

Явное объявление · строки 226–226

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-456468"></a>

## UE::MediaCaptureData::FCaptureFrame::IsBufferResource

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOFrameManager.h, строка 228 · prototype

```
bool UE::MediaCaptureData::FCaptureFrame::IsBufferResource() const
```

Явное объявление · строки 228–228

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-456469"></a>

## UE::MediaCaptureData::FCaptureFrame::Lock

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOFrameManager.h, строка 231 · prototype

```
void * UE::MediaCaptureData::FCaptureFrame::Lock(FRHICommandListImmediate & RHICmdList,int32 & OutRowStride)
```

Явное объявление · строки 231–231

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-456470"></a>

## UE::MediaCaptureData::FCaptureFrame::Lock_Unsafe

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOFrameManager.h, строка 234 · function

```
void * UE::MediaCaptureData::FCaptureFrame::Lock_Unsafe(int32 & OutRowStride)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 234–234

```
234 Возвращает nullptr
```

<a id="sym-456471"></a>

## UE::MediaCaptureData::FCaptureFrame::Unlock

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOFrameManager.h, строка 237 · prototype

```
void UE::MediaCaptureData::FCaptureFrame::Unlock()
```

Явное объявление · строки 237–237

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-456472"></a>

## UE::MediaCaptureData::FCaptureFrame::Unlock_Unsafe

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOFrameManager.h, строка 240 · function

```
void UE::MediaCaptureData::FCaptureFrame::Unlock_Unsafe()
```

AST · строки 240–240

```
240 Пустое тело функции.
```

<a id="sym-456473"></a>

## UE::MediaCaptureData::FCaptureFrame::IsReadbackReady

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOFrameManager.h, строка 243 · prototype

```
bool UE::MediaCaptureData::FCaptureFrame::IsReadbackReady(FRHIGPUMask GPUMask)
```

Явное объявление · строки 243–243

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-456474"></a>

## UE::MediaCaptureData::FCaptureFrame::EnqueueCopy

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOFrameManager.h, строка 246 · prototype

```
void UE::MediaCaptureData::FCaptureFrame::EnqueueCopy(FRDGBuilder & RDGBuilder,FRDGViewableResource * ResourceToReadback,bool bIsAnyThreadSupported)
```

Явное объявление · строки 246–246

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-456475"></a>

## UE::MediaCaptureData::FCaptureFrame::GetTextureResource

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOFrameManager.h, строка 252 · function

```
FRHITexture * UE::MediaCaptureData::FCaptureFrame::GetTextureResource() const
```

AST · строки 252–260

```
254 Если (IsTextureResource())
256   Возвращает RenderPassResources.GetLastRenderTarget()->GetRHI()
259 Возвращает nullptr
```

<a id="sym-456476"></a>

## UE::MediaCaptureData::FCaptureFrame::GetBufferResource

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOFrameManager.h, строка 266 · function

```
FRHIBuffer * UE::MediaCaptureData::FCaptureFrame::GetBufferResource() const
```

AST · строки 266–274

```
268 Если (IsBufferResource())
270   Возвращает RenderPassResources.GetLastBuffer()->GetRHI()
273 Возвращает nullptr
```

<a id="sym-456477"></a>

## UE::MediaCaptureData::FTextureCaptureFrame::FTextureCaptureFrame

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOFrameManager.h, строка 311 · function

```
UE::MediaCaptureData::FTextureCaptureFrame::FTextureCaptureFrame(int32 InFrameId)
```

AST · строки 311–314

```
312 Инициализирует — : FCaptureFrame(InFrameId)
313 Пустое тело функции.
```

<a id="sym-456478"></a>

## UE::MediaCaptureData::FTextureCaptureFrame::IsTextureResource

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOFrameManager.h, строка 318 · function

```
bool UE::MediaCaptureData::FTextureCaptureFrame::IsTextureResource() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 318–321

```
320 Возвращает true
```

<a id="sym-456479"></a>

## UE::MediaCaptureData::FTextureCaptureFrame::IsBufferResource

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOFrameManager.h, строка 323 · function

```
bool UE::MediaCaptureData::FTextureCaptureFrame::IsBufferResource() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 323–326

```
325 Возвращает false
```

<a id="sym-456480"></a>

## UE::MediaCaptureData::FTextureCaptureFrame::Lock

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOFrameManager.h, строка 328 · function

```
void * UE::MediaCaptureData::FTextureCaptureFrame::Lock(FRHICommandListImmediate & RHICmdList,int32 & OutRowStride)
```

AST · строки 328–339

```
330 Если (ReadbackTexture->IsReady() == false)
332   Вызывает UE_LOGF(LogMediaIOCore, Verbose, "Fence for texture readback was not ready")
335 Объявляет — int32 ReadbackWidth;
336 Объявляет — void* ReadbackPointer = ReadbackTexture->Lock(ReadbackWidth);
337 Записывает в OutRowStride значение ReadbackWidth * UMediaCapture::GetBytesPerPixel(GetTextureResource()->GetDesc().Format)
338 Возвращает ReadbackPointer
```

<a id="sym-456481"></a>

## UE::MediaCaptureData::FTextureCaptureFrame::Lock_Unsafe

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOFrameManager.h, строка 341 · function

```
void * UE::MediaCaptureData::FTextureCaptureFrame::Lock_Unsafe(int32 & OutRowStride)
```

AST · строки 341–348

```
343 Объявляет — void* ReadbackPointer = nullptr;
344 Объявляет — int32 ReadbackWidth, ReadbackHeight;
345 Вызывает GDynamicRHI->RHIMapStagingSurface(ReadbackTexture->DestinationStagingTextures[ReadbackTexture->GetLastCopyGPUMask().GetFirstIndex()], nullptr, ReadbackPointer, ReadbackWidth, ReadbackHeight, ReadbackTexture->GetLastCopyGPUMask().GetFirstIndex())
346 Записывает в OutRowStride значение ReadbackWidth * UMediaCapture::GetBytesPerPixel(GetTextureResource()->GetDesc().Format)
347 Возвращает ReadbackPointer
```

<a id="sym-456482"></a>

## UE::MediaCaptureData::FTextureCaptureFrame::Unlock

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOFrameManager.h, строка 350 · function

```
void UE::MediaCaptureData::FTextureCaptureFrame::Unlock()
```

Передаёт управление ReadbackTexture->Unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 350–353

```
352 Вызывает ReadbackTexture->Unlock()
```

<a id="sym-456483"></a>

## UE::MediaCaptureData::FTextureCaptureFrame::Unlock_Unsafe

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOFrameManager.h, строка 355 · function

```
void UE::MediaCaptureData::FTextureCaptureFrame::Unlock_Unsafe()
```

AST · строки 355–358

```
357 Вызывает GDynamicRHI->RHIUnmapStagingSurface(ReadbackTexture->DestinationStagingTextures[ReadbackTexture->GetLastCopyGPUMask().GetFirstIndex()], ReadbackTexture->GetLastCopyGPUMask().GetFirstIndex())
```

<a id="sym-456484"></a>

## UE::MediaCaptureData::FTextureCaptureFrame::IsReadbackReady

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOFrameManager.h, строка 360 · function

```
bool UE::MediaCaptureData::FTextureCaptureFrame::IsReadbackReady(FRHIGPUMask GPUMask)
```

Возвращает результат ReadbackTexture->IsReady с аргументами GPUMask. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 360–363

```
362 Возвращает ReadbackTexture->IsReady(GPUMask)
```

<a id="sym-456485"></a>

## UE::MediaCaptureData::FTextureCaptureFrame::EnqueueCopy

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOFrameManager.h, строка 365 · function

```
void UE::MediaCaptureData::FTextureCaptureFrame::EnqueueCopy(FRDGBuilder & RDGBuilder,FRDGViewableResource * ResourceToReadback,bool bIsAnyThreadSupported)
```

AST · строки 365–368

```
367 Вызывает AddEnqueueCopyPass(RDGBuilder, ReadbackTexture.Get(), static_cast<FRDGTexture*>(ResourceToReadback))
```

<a id="sym-456486"></a>

## UE::MediaCaptureData::FBufferCaptureFrame::FBufferCaptureFrame

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOFrameManager.h, строка 384 · function

```
UE::MediaCaptureData::FBufferCaptureFrame::FBufferCaptureFrame(int32 InFrameId)
```

AST · строки 384–387

```
385 Инициализирует — : FCaptureFrame(InFrameId)
386 Пустое тело функции.
```

<a id="sym-456487"></a>

## UE::MediaCaptureData::FBufferCaptureFrame::IsTextureResource

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOFrameManager.h, строка 390 · function

```
bool UE::MediaCaptureData::FBufferCaptureFrame::IsTextureResource() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 390–393

```
392 Возвращает false
```

<a id="sym-456488"></a>

## UE::MediaCaptureData::FBufferCaptureFrame::IsBufferResource

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOFrameManager.h, строка 395 · function

```
bool UE::MediaCaptureData::FBufferCaptureFrame::IsBufferResource() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 395–398

```
397 Возвращает true
```

<a id="sym-456489"></a>

## UE::MediaCaptureData::FBufferCaptureFrame::Lock

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOFrameManager.h, строка 400 · function

```
void * UE::MediaCaptureData::FBufferCaptureFrame::Lock(FRHICommandListImmediate & RHICmdList,int32 & OutRowStride)
```

AST · строки 400–410

```
402 Если (ReadbackBuffer->IsReady() == false)
404   Вызывает UE_LOGF(LogMediaIOCore, Verbose, "Fence for buffer readback was not ready, blocking.")
405   Вызывает RHICmdList.SubmitAndBlockUntilGPUIdle()
408 Записывает в OutRowStride значение GetBufferResource()->GetStride()
409 Возвращает ReadbackBuffer->Lock(GetBufferResource()->GetSize())
```

<a id="sym-456490"></a>

## UE::MediaCaptureData::FBufferCaptureFrame::Lock_Unsafe

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOFrameManager.h, строка 412 · function

```
void * UE::MediaCaptureData::FBufferCaptureFrame::Lock_Unsafe(int32 & OutRowStride)
```

AST · строки 412–417

```
414 Объявляет — void* ReadbackPointer = GDynamicRHI->RHILockStagingBuffer(DestinationStagingBuffers[LastCopyGPUMask.GetFirstIndex()], nullptr, 0, GetBufferResource()->GetSize());
415 Записывает в OutRowStride значение GetBufferResource()->GetStride()
416 Возвращает ReadbackPointer
```

<a id="sym-456491"></a>

## UE::MediaCaptureData::FBufferCaptureFrame::Unlock

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOFrameManager.h, строка 419 · function

```
void UE::MediaCaptureData::FBufferCaptureFrame::Unlock()
```

Передаёт управление ReadbackBuffer->Unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 419–422

```
421 Вызывает ReadbackBuffer->Unlock()
```

<a id="sym-456492"></a>

## UE::MediaCaptureData::FBufferCaptureFrame::Unlock_Unsafe

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOFrameManager.h, строка 424 · function

```
void UE::MediaCaptureData::FBufferCaptureFrame::Unlock_Unsafe()
```

AST · строки 424–427

```
426 Вызывает GDynamicRHI->RHIUnlockStagingBuffer(DestinationStagingBuffers[LastCopyGPUMask.GetFirstIndex()])
```

<a id="sym-456493"></a>

## UE::MediaCaptureData::FBufferCaptureFrame::IsReadbackReady

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOFrameManager.h, строка 429 · function

```
bool UE::MediaCaptureData::FBufferCaptureFrame::IsReadbackReady(FRHIGPUMask GPUMask)
```

Возвращает результат ReadbackBuffer->IsReady с аргументами GPUMask. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 429–432

```
431 Возвращает ReadbackBuffer->IsReady(GPUMask)
```

<a id="sym-456494"></a>

## UE::MediaCaptureData::FBufferCaptureFrame::RDG_BUFFER_ACCESS

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOFrameManager.h, строка 436 · function

```
FEnqueueCopyBufferPass, UE::MediaCaptureData::FBufferCaptureFrame::RDG_BUFFER_ACCESS(Buffer,ERHIAccess::CopySrc)
```

Границы Ctags · строки 436–474

```
443 Если (bIsAnyThreadSupported)
445   Объявляет — FEnqueueCopyBufferPass* PassParameters = RDGBuilder.AllocParameters<FEnqueueCopyBufferPass>();
446   Записывает в PassParameters->Buffer значение static_cast<FRDGBuffer*>(ResourceToReadback)
448   Объявляет — TSharedPtr<FBufferCaptureFrame> CaptureFramePtr = AsShared();
449   Вызывает RDGBuilder.AddPass( RDG_EVENT_NAME("EnqueueCopy(%s)", ResourceToReadback->Name), PassParameters, ERDGPassFlags::Readback, [CaptureFramePtr, ResourceToReadback](FRHICommandList& RHICmdList) { CaptureFramePtr->LastCopyGPUMask = RHICmdList.GetGPUMask(); for (uint32 GPUIndex : CaptureFramePtr->LastCopyGPUMask) { SCOPED_GPU_MASK(RHICmdList, FRHIGPUMask::FromIndex(GPUIndex)); if (!CaptureFramePtr->DestinationStagingBuffers[GPUIndex]) { CaptureFramePtr->DestinationStagingBuffers[GPUIndex] = RHICreateStagingBuffer(); } RHICmdList.CopyToStagingBuffer(static_cast<FRHIBuffer*>(ResourceToReadback->GetRHI()), CaptureFramePtr->DestinationStagingBuffers[GPUIndex], 0, CaptureFramePtr->GetBufferResource()->GetSize()); } })
470 Иначе
472   Вызывает AddEnqueueCopyPass(RDGBuilder, ReadbackBuffer.Get(), static_cast<FRDGBuffer*>(ResourceToReadback), GetBufferResource()->GetSize())
```

<a id="sym-456495"></a>

## UE::MediaCaptureData::FBufferCaptureFrame::RDG_BUFFER_ACCESS::__anona3d586680202

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaIOFrameManager.h, строка 454 · function

```
UE::MediaCaptureData::FBufferCaptureFrame::RDG_BUFFER_ACCESS::__anona3d586680202(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 454–468

```
453 Захват лямбды — [CaptureFramePtr, ResourceToReadback]
455 Записывает в CaptureFramePtr->LastCopyGPUMask значение RHICmdList.GetGPUMask()
457 Перебор — for (uint32 GPUIndex : CaptureFramePtr->LastCopyGPUMask)
459   Вызывает SCOPED_GPU_MASK(RHICmdList, FRHIGPUMask::FromIndex(GPUIndex))
461   Если (!CaptureFramePtr->DestinationStagingBuffers[GPUIndex])
463     Записывает в CaptureFramePtr->DestinationStagingBuffers[GPUIndex] значение RHICreateStagingBuffer()
466   Вызывает RHICmdList.CopyToStagingBuffer(static_cast<FRHIBuffer*>(ResourceToReadback->GetRHI()), CaptureFramePtr->DestinationStagingBuffers[GPUIndex], 0, CaptureFramePtr->GetBufferResource()->GetSize())
```

<a id="sym-456496"></a>

## UMediaOutput::UMediaOutput

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaOutput.cpp, строка 15 · function

```
UMediaOutput::UMediaOutput(const FObjectInitializer & ObjectInitializer)
```

AST · строки 15–19

```
16 Инициализирует — : Super(ObjectInitializer) , NumberOfTextureBuffers(4)
18 Пустое тело функции.
```

<a id="sym-456497"></a>

## UMediaOutput::CreateMediaCapture

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaOutput.cpp, строка 21 · function

```
UMediaCapture * UMediaOutput::CreateMediaCapture()
```

AST · строки 21–36

```
23 Объявляет — UMediaCapture* Result = nullptr;
25 Объявляет — FString FailureReason;
26 Если (Validate(FailureReason))
28   Записывает в Result значение CreateMediaCaptureImpl()
30 Иначе
32   Вызывает UE_LOGF(LogMediaIOCore, Error, "Couldn't create the media capture. %ls", *FailureReason)
35 Возвращает Result
```

<a id="sym-456498"></a>

## UMediaOutput::Validate

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaOutput.cpp, строка 38 · function

```
bool UMediaOutput::Validate(FString & OutFailureReason) const
```

AST · строки 38–58

```
40 Объявляет — FIntPoint RequestedSize = GetRequestedSize();
41 Если (RequestedSize != UMediaOutput::RequestCaptureSourceSize)
43   Если (RequestedSize.X < 1 || RequestedSize.Y < 1)
45     Записывает в OutFailureReason значение TEXT("The requested size is invalid.")
46     Возвращает false
50 Объявляет — const int32 MaxSupportedNumberOfbuffers = 8;
51 Если (NumberOfTextureBuffers < 1 || NumberOfTextureBuffers > MaxSupportedNumberOfbuffers)
53   Записывает в OutFailureReason значение TEXT("NumberOfTextureBuffers is not valid.")
54   Возвращает false
57 Возвращает true
```

<a id="sym-456499"></a>

## UMediaOutput::PostEditChangeProperty

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/MediaOutput.cpp, строка 61 · function

```
void UMediaOutput::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 61–66

```
63 Вызывает UObject::PostEditChangeProperty(PropertyChangedEvent)
65 Вызывает OnOutputModifiedDelegate.Broadcast(this)
```

<a id="sym-456500"></a>

## MediaIOCorePlayerDetail::ComputeTimeCodeOffset

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCorePlayerBase.cpp, строка 45 · function

```
double MediaIOCorePlayerDetail::ComputeTimeCodeOffset()
```

AST · строки 45–52

```
47 Объявляет — const FDateTime DateTime = FDateTime::Now();
48 Объявляет — double HighPerformanceClock = FPlatformTime::Seconds();
49 Объявляет — const FTimespan Timespan = DateTime.GetTimeOfDay();
50 Объявляет — double Delta = Timespan.GetTotalSeconds() - HighPerformanceClock;
51 Возвращает Delta
```

<a id="sym-456501"></a>

## MediaIOCorePlayerDetail::__anon75f725ea0102

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCorePlayerBase.cpp, строка 74 · function

```
MediaIOCorePlayerDetail::__anon75f725ea0102()
```

Лямбда AST · строки 74–74

```
74 Захват лямбды — []
74 Записывает в MediaIOCorePlayerDetail::bLogTimecode значение true
```

<a id="sym-456502"></a>

## MediaIOCorePlayerDetail::__anon75f725ea0202

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCorePlayerBase.cpp, строка 80 · function

```
MediaIOCorePlayerDetail::__anon75f725ea0202()
```

Лямбда AST · строки 80–80

```
80 Захват лямбды — []
80 Записывает в MediaIOCorePlayerDetail::bLogTimecode значение false
```

<a id="sym-456503"></a>

## FMediaIOCorePlayerBase::FMediaIOCorePlayerBase

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCorePlayerBase.cpp, строка 104 · function

```
FMediaIOCorePlayerBase::FMediaIOCorePlayerBase(IMediaEventSink & InEventSink)
```

AST · строки 104–111

```
105 Инициализирует — : EventSink(InEventSink) , Samples(MakeUnique<FMediaIOCoreSamples>()) , JITRSamples(MakeUnique<FJITRMediaTextureSamples>())
109 Объявляет — FGPUTextureTransferModule& Module = FGPUTextureTransferModule::Get();
110 Записывает в GPUTextureTransfer значение Module.GetTextureTransfer()
```

<a id="sym-456504"></a>

## FMediaIOCorePlayerBase::~FMediaIOCorePlayerBase

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCorePlayerBase.cpp, строка 113 · function

```
FMediaIOCorePlayerBase::~FMediaIOCorePlayerBase()
```

AST · строки 113–115

```
114 Пустое тело функции.
```

<a id="sym-456505"></a>

## FMediaIOCorePlayerBase::Close

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCorePlayerBase.cpp, строка 120 · function

```
void FMediaIOCorePlayerBase::Close()
```

AST · строки 120–142

```
122 Если (CurrentState != EMediaState::Closed)
124   Вызывает Deinterlacer.Reset()
126   Записывает в CurrentState значение EMediaState::Closed
127   Записывает в CurrentTime значение FTimespan::Zero()
128   Записывает в AudioTrackFormat.NumChannels значение 0
129   Записывает в AudioTrackFormat.SampleRate значение 0
131   Вызывает Samples->FlushSamples()
132   Вызывает JITRSamples->FlushSamples()
134   Вызывает UnregisterSampleBuffers()
135   Вызывает UnregisterTextures()
137   Вызывает EventSink.ReceiveMediaEvent(EMediaEvent::TracksChanged)
138   Вызывает EventSink.ReceiveMediaEvent(EMediaEvent::MediaClosed)
141 Вызывает ITimeManagementModule::Get().GetTimedDataInputCollection().Remove(this)
```

<a id="sym-456506"></a>

## FMediaIOCorePlayerBase::GetInfo

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCorePlayerBase.cpp, строка 144 · function

```
FString FMediaIOCorePlayerBase::GetInfo() const
```

AST · строки 144–169

```
146 Объявляет — FString Info;
148 Если (AudioTrackFormat.NumChannels > 0)
150   Обновляет Info операцией += с FString::Printf(TEXT("Stream\n"))
151   Обновляет Info операцией += с FString::Printf(TEXT("    Type: Audio\n"))
152   Обновляет Info операцией += с FString::Printf(TEXT("    Channels: %i\n"), AudioTrackFormat.NumChannels)
153   Обновляет Info операцией += с FString::Printf(TEXT("    Sample Rate: %i Hz\n"), AudioTrackFormat.SampleRate)
154   Обновляет Info операцией += с FString::Printf(TEXT("    Bits Per Sample: 32\n"))
157 Если (VideoTrackFormat.Dim != FIntPoint::ZeroValue)
159   Если (!Info.IsEmpty())
161     Обновляет Info операцией += с TEXT("\n")
163   Обновляет Info операцией += с FString::Printf(TEXT("Stream\n"))
164   Обновляет Info операцией += с FString::Printf(TEXT("    Type: Video\n"))
165   Обновляет Info операцией += с FString::Printf(TEXT("    Dimensions: %i x %i\n"), VideoTrackFormat.Dim.X, VideoTrackFormat.Dim.Y)
166   Обновляет Info операцией += с FString::Printf(TEXT("    Frame Rate: %g fps\n"), VideoFrameRate.AsDecimal())
168 Возвращает Info
```

<a id="sym-456507"></a>

## FMediaIOCorePlayerBase::GetCache

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCorePlayerBase.cpp, строка 171 · function

```
IMediaCache & FMediaIOCorePlayerBase::GetCache()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 171–174

```
173 Возвращает *this
```

<a id="sym-456508"></a>

## FMediaIOCorePlayerBase::GetControls

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCorePlayerBase.cpp, строка 176 · function

```
IMediaControls & FMediaIOCorePlayerBase::GetControls()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 176–179

```
178 Возвращает *this
```

<a id="sym-456509"></a>

## FMediaIOCorePlayerBase::GetSamples

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCorePlayerBase.cpp, строка 181 · function

```
IMediaSamples & FMediaIOCorePlayerBase::GetSamples()
```

Границы Ctags · строки 181–193

```
183 Объявляет — const bool bIsJITREnabled = IsJustInTimeRenderingEnabled();
185 Если (bIsJITREnabled)
187   Возвращает *JITRSamples
189 Иначе
191   Возвращает *Samples
```

<a id="sym-456510"></a>

## FMediaIOCorePlayerBase::GetSamples

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCorePlayerBase.cpp, строка 195 · function

```
const FMediaIOCoreSamples & FMediaIOCorePlayerBase::GetSamples() const
```

Границы Ctags · строки 195–198

```
197 Возвращает *Samples
```

<a id="sym-456511"></a>

## FMediaIOCorePlayerBase::GetStats

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCorePlayerBase.cpp, строка 200 · function

```
FString FMediaIOCorePlayerBase::GetStats() const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 200–203

```
202 Возвращает FString()
```

<a id="sym-456512"></a>

## FMediaIOCorePlayerBase::GetTracks

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCorePlayerBase.cpp, строка 205 · function

```
IMediaTracks & FMediaIOCorePlayerBase::GetTracks()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 205–208

```
207 Возвращает *this
```

<a id="sym-456513"></a>

## FMediaIOCorePlayerBase::GetUrl

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCorePlayerBase.cpp, строка 210 · function

```
FString FMediaIOCorePlayerBase::GetUrl() const
```

AST · строки 210–213

```
212 Возвращает OpenUrl
```

<a id="sym-456514"></a>

## FMediaIOCorePlayerBase::GetView

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCorePlayerBase.cpp, строка 215 · function

```
IMediaView & FMediaIOCorePlayerBase::GetView()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 215–218

```
217 Возвращает *this
```

<a id="sym-456515"></a>

## FMediaIOCorePlayerBase::Open

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCorePlayerBase.cpp, строка 220 · function

```
bool FMediaIOCorePlayerBase::Open(const FString & Url,const IMediaOptions * Options)
```

AST · строки 220–267

```
222 Вызывает Close()
223 Записывает в CurrentState значение EMediaState::Error
224 Вызывает ITimeManagementModule::Get().GetTimedDataInputCollection().Add(this)
226 Записывает в OpenUrl значение Url
227 Записывает в MediaSourceObject значение const_cast<UObject*>(Options->ToUObject())
228 Объявляет — const bool bReadMediaOptions = ReadMediaOptions(Options);
232 Если (UE::MediaIOCore::InterlaceFieldSync::IsEnabled())
234   Вызывает UE_LOGF(LogMediaIOCore, Display, "InterlaceFieldSync: opened input '%ls' (use this URL for MediaIO.InterlaceFieldSync.InputUrlFilter to select it).", *OpenUrl)
239 Если (!bAutoDetect && CanUseGPUTextureTransfer())
241   Вызывает CreateAndRegisterTextures()
244 Объявляет — const EMediaIOInterlaceFieldOrder InterlaceFieldOrder = static_cast<EMediaIOInterlaceFieldOrder>(Options->GetMediaOption(UE::CaptureCardMediaSource::InterlaceFieldOrder, (int64)EMediaIOInterlaceFieldOrder::TopFieldFirst));
245 Объявляет — const FString DefaultOption = TEXT("");
246 Объявляет — const FSoftObjectPath DeinterlacerPath = FSoftObjectPath(Options->GetMediaOption(UE::CaptureCardMediaSource::Deinterlacer, DefaultOption));
248 Объявляет — UObject* DeinterlacerInstancer = DeinterlacerPath.ResolveObject();
250 Объявляет — TSharedPtr<UE::MediaIOCore::FDeinterlacer> DeinterlacerInstance;
251 Если (DeinterlacerInstancer && DeinterlacerInstancer->IsA<UVideoDeinterlacer>())
253   Записывает в Deinterlacer значение Cast<UVideoDeinterlacer>(DeinterlacerInstancer)->Instantiate(UE::MediaIOCore::FDeinterlacer::FOnAcquireSample_AnyThread::CreateSP(this, &FMediaIOCorePlayerBase::AcquireTextureSample_AnyThread), InterlaceFieldOrder)
255 Иначе
257   Записывает в Deinterlacer значение MakeShared<UE::MediaIOCore::FDeinterlacer>(UE::MediaIOCore::FDeinterlacer::FOnAcquireSample_AnyThread::CreateSP(this, &FMediaIOCorePlayerBase::AcquireTextureSample_AnyThread), InterlaceFieldOrder)
260 Если (bReadMediaOptions)
262   Записывает в CurrentState значение EMediaState::Preparing
263   Вызывает EventSink.ReceiveMediaEvent(EMediaEvent::MediaConnecting)
266 Возвращает bReadMediaOptions
```

<a id="sym-456516"></a>

## FMediaIOCorePlayerBase::Open

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCorePlayerBase.cpp, строка 269 · function

```
bool FMediaIOCorePlayerBase::Open(const TSharedRef<FArchive,ESPMode::ThreadSafe> &,const FString &,const IMediaOptions *)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 269–272

```
271 Возвращает false
```

<a id="sym-456517"></a>

## FMediaIOCorePlayerBase::TickTimeManagement

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCorePlayerBase.cpp, строка 274 · function

```
void FMediaIOCorePlayerBase::TickTimeManagement()
```

AST · строки 274–309

```
276 Если (EvaluationType == EMediaIOSampleEvaluationType::Timecode)
278   Объявляет — TOptional<FQualifiedFrameTime> CurrentFrameTime = FApp::GetCurrentFrameTime();
279   Если (CurrentFrameTime.IsSet())
281     Если (!bWarnedIncompatibleFrameRate)
283       Если (!CurrentFrameTime->Rate.IsMultipleOf(VideoFrameRate) && !VideoFrameRate.IsMultipleOf(CurrentFrameTime->Rate))
285         Записывает в bWarnedIncompatibleFrameRate значение true
286         Вызывает UE_LOGF(LogMediaIOCore, Warning, "The video's frame rate is incompatible with engine's frame rate. %ls", *OpenUrl)
290     Если (FrameDelay != 0)
292       Объявляет — FFrameTime FrameNumberVideoRate = CurrentFrameTime->ConvertTo(VideoFrameRate);
293       Обновляет FrameNumberVideoRate.FrameNumber операцией -= с FrameDelay
294       Записывает в CurrentFrameTime->Time значение FFrameRate::TransformTime(FrameNumberVideoRate, VideoFrameRate, CurrentFrameTime->Rate)
297     Записывает в CurrentTime значение FTimespan::FromSeconds(CurrentFrameTime->AsSeconds())
299   Иначе
301     Вызывает UE_LOGF(LogMediaIOCore, Warning, "The video '%ls' is configured to use timecode but none is available on the engine.", *OpenUrl)
304 Иначе
307   Записывает в CurrentTime значение FTimespan::FromSeconds(GetApplicationSeconds() - TimeDelay)
```

<a id="sym-456518"></a>

## FMediaIOCorePlayerBase::TickFetch

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCorePlayerBase.cpp, строка 311 · function

```
void FMediaIOCorePlayerBase::TickFetch(FTimespan DeltaTime,FTimespan Timecode)
```

AST · строки 311–324

```
314 Если (CurrentState == EMediaState::Playing && IsJustInTimeRenderingEnabled())
320   Записывает в JITRSamples->ProxySample значение AcquireJITRProxySampleInitialized()
323 Вызывает Samples->CacheSamplesState(GetTime())
```

<a id="sym-456519"></a>

## FMediaIOCorePlayerBase::QueryCacheState

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCorePlayerBase.cpp, строка 328 · function

```
bool FMediaIOCorePlayerBase::QueryCacheState(EMediaCacheState State,TRangeSet<FTimespan> & OutTimeRanges) const
```

AST · строки 328–345

```
330 Если (!Samples || Samples->NumVideoSamples() <= 0)
332   Возвращает false
335 Объявляет — bool bHasQueried = false;
336 Если (State == EMediaCacheState::Loaded)
338   Объявляет — const FTimespan FrameDuration = FTimespan::FromSeconds(VideoFrameRate.AsInterval());
339   Объявляет — const FTimespan NextSampleTime = Samples->GetNextVideoSampleTime();
340   Вызывает OutTimeRanges.Add(TRange<FTimespan>(NextSampleTime, NextSampleTime + FrameDuration * Samples->NumVideoSamples()))
341   Записывает в bHasQueried значение true
344 Возвращает bHasQueried
```

<a id="sym-456520"></a>

## FMediaIOCorePlayerBase::GetSampleCount

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCorePlayerBase.cpp, строка 347 · function

```
int32 FMediaIOCorePlayerBase::GetSampleCount(EMediaCacheState State) const
```

AST · строки 347–359

```
349 Объявляет — int32 Count = 0;
350 Если (State == EMediaCacheState::Loaded)
352   Если (Samples)
354     Записывает в Count значение Samples->NumVideoSamples()
358 Возвращает Count
```

<a id="sym-456521"></a>

## FMediaIOCorePlayerBase::CanControl

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCorePlayerBase.cpp, строка 364 · function

```
bool FMediaIOCorePlayerBase::CanControl(EMediaControl Control) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 364–367

```
366 Возвращает false
```

<a id="sym-456522"></a>

## FMediaIOCorePlayerBase::GetDuration

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCorePlayerBase.cpp, строка 370 · function

```
FTimespan FMediaIOCorePlayerBase::GetDuration() const
```

AST · строки 370–373

```
372 Возвращает (CurrentState == EMediaState::Playing) ? FTimespan::MaxValue() : FTimespan::Zero()
```

<a id="sym-456523"></a>

## FMediaIOCorePlayerBase::GetRate

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCorePlayerBase.cpp, строка 376 · function

```
float FMediaIOCorePlayerBase::GetRate() const
```

AST · строки 376–379

```
378 Возвращает (CurrentState == EMediaState::Playing) ? 1.0f : 0.0f
```

<a id="sym-456524"></a>

## FMediaIOCorePlayerBase::GetState

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCorePlayerBase.cpp, строка 382 · function

```
EMediaState FMediaIOCorePlayerBase::GetState() const
```

AST · строки 382–385

```
384 Возвращает CurrentState
```

<a id="sym-456525"></a>

## FMediaIOCorePlayerBase::GetStatus

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCorePlayerBase.cpp, строка 388 · function

```
EMediaStatus FMediaIOCorePlayerBase::GetStatus() const
```

AST · строки 388–391

```
390 Возвращает (CurrentState == EMediaState::Preparing) ? EMediaStatus::Connecting : EMediaStatus::None
```

<a id="sym-456526"></a>

## FMediaIOCorePlayerBase::GetSupportedRates

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCorePlayerBase.cpp, строка 393 · function

```
TRangeSet<float> FMediaIOCorePlayerBase::GetSupportedRates(EMediaRateThinning) const
```

AST · строки 393–398

```
395 Объявляет — TRangeSet<float> Result;
396 Вызывает Result.Add(TRange<float>(1.0f))
397 Возвращает Result
```

<a id="sym-456527"></a>

## FMediaIOCorePlayerBase::GetTime

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCorePlayerBase.cpp, строка 400 · function

```
FTimespan FMediaIOCorePlayerBase::GetTime() const
```

AST · строки 400–403

```
402 Возвращает CurrentTime
```

<a id="sym-456528"></a>

## FMediaIOCorePlayerBase::IsLooping

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCorePlayerBase.cpp, строка 406 · function

```
bool FMediaIOCorePlayerBase::IsLooping() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 406–409

```
408 Возвращает false
```

<a id="sym-456529"></a>

## FMediaIOCorePlayerBase::Seek

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCorePlayerBase.cpp, строка 412 · function

```
bool FMediaIOCorePlayerBase::Seek(const FTimespan & Time)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 412–415

```
414 Возвращает false
```

<a id="sym-456530"></a>

## FMediaIOCorePlayerBase::SetLooping

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCorePlayerBase.cpp, строка 418 · function

```
bool FMediaIOCorePlayerBase::SetLooping(bool Looping)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 418–421

```
420 Возвращает false
```

<a id="sym-456531"></a>

## FMediaIOCorePlayerBase::SetRate

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCorePlayerBase.cpp, строка 424 · function

```
bool FMediaIOCorePlayerBase::SetRate(float Rate)
```

Возвращает результат FMath::IsNearlyEqual с аргументами Rate, 1.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 424–428

```
427 Возвращает FMath::IsNearlyEqual(Rate, 1.0f)
```

<a id="sym-456532"></a>

## FMediaIOCorePlayerBase::GetAudioTrackFormat

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCorePlayerBase.cpp, строка 434 · function

```
bool FMediaIOCorePlayerBase::GetAudioTrackFormat(int32 TrackIndex,int32 FormatIndex,FMediaAudioTrackFormat & OutFormat) const
```

AST · строки 434–443

```
436 Если (!IsHardwareReady() || TrackIndex != 0 || FormatIndex != 0)
438   Возвращает false
441 Записывает в OutFormat значение AudioTrackFormat
442 Возвращает true
```

<a id="sym-456533"></a>

## FMediaIOCorePlayerBase::GetNumTracks

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCorePlayerBase.cpp, строка 446 · function

```
int32 FMediaIOCorePlayerBase::GetNumTracks(EMediaTrackType TrackType) const
```

AST · строки 446–449

```
448 Возвращает 1
```

<a id="sym-456534"></a>

## FMediaIOCorePlayerBase::GetNumTrackFormats

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCorePlayerBase.cpp, строка 451 · function

```
int32 FMediaIOCorePlayerBase::GetNumTrackFormats(EMediaTrackType TrackType,int32 TrackIndex) const
```

AST · строки 451–454

```
453 Возвращает 1
```

<a id="sym-456535"></a>

## FMediaIOCorePlayerBase::GetSelectedTrack

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCorePlayerBase.cpp, строка 457 · function

```
int32 FMediaIOCorePlayerBase::GetSelectedTrack(EMediaTrackType TrackType) const
```

AST · строки 457–468

```
459 Выбор ветви — switch (TrackType)
461   Ветка EMediaTrackType::Audio
462   Ветка EMediaTrackType::Video
463     Возвращает 0
465   Ветка default
466     Возвращает INDEX_NONE
```

<a id="sym-456536"></a>

## FMediaIOCorePlayerBase::GetTrackDisplayName

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCorePlayerBase.cpp, строка 471 · function

```
FText FMediaIOCorePlayerBase::GetTrackDisplayName(EMediaTrackType TrackType,int32 TrackIndex) const
```

AST · строки 471–491

```
473 Если (!IsHardwareReady() || TrackIndex != 0)
475   Возвращает FText::GetEmpty()
478 Выбор ветви — switch (TrackType)
480   Ветка EMediaTrackType::Audio
481     Возвращает LOCTEXT("DefaultAudioTrackName", "Audio Track")
483   Ветка EMediaTrackType::Video
484     Возвращает LOCTEXT("DefaultVideoTrackName", "Video Track")
486   Ветка default
487     Выходит из ближайшего цикла или switch — break;
490 Возвращает FText::GetEmpty()
```

<a id="sym-456537"></a>

## FMediaIOCorePlayerBase::GetTrackFormat

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCorePlayerBase.cpp, строка 494 · function

```
int32 FMediaIOCorePlayerBase::GetTrackFormat(EMediaTrackType TrackType,int32 TrackIndex) const
```

AST · строки 494–500

```
496 Если (TrackType == EMediaTrackType::Video)
497   Возвращает 0
499 Возвращает INDEX_NONE
```

<a id="sym-456538"></a>

## FMediaIOCorePlayerBase::GetTrackLanguage

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCorePlayerBase.cpp, строка 503 · function

```
FString FMediaIOCorePlayerBase::GetTrackLanguage(EMediaTrackType TrackType,int32 TrackIndex) const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 503–506

```
505 Возвращает FString()
```

<a id="sym-456539"></a>

## FMediaIOCorePlayerBase::GetTrackName

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCorePlayerBase.cpp, строка 509 · function

```
FString FMediaIOCorePlayerBase::GetTrackName(EMediaTrackType TrackType,int32 TrackIndex) const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 509–512

```
511 Возвращает FString()
```

<a id="sym-456540"></a>

## FMediaIOCorePlayerBase::GetVideoTrackFormat

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCorePlayerBase.cpp, строка 515 · function

```
bool FMediaIOCorePlayerBase::GetVideoTrackFormat(int32 TrackIndex,int32 FormatIndex,FMediaVideoTrackFormat & OutFormat) const
```

AST · строки 515–524

```
517 Если (!IsHardwareReady() || TrackIndex != 0 || FormatIndex != 0)
519   Возвращает false
522 Записывает в OutFormat значение VideoTrackFormat
523 Возвращает true
```

<a id="sym-456541"></a>

## FMediaIOCorePlayerBase::SelectTrack

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCorePlayerBase.cpp, строка 527 · function

```
bool FMediaIOCorePlayerBase::SelectTrack(EMediaTrackType TrackType,int32 TrackIndex)
```

AST · строки 527–536

```
529 Если (!IsHardwareReady() || TrackIndex < INDEX_NONE || TrackIndex != 0)
531   Возвращает false
535 Возвращает (TrackType == EMediaTrackType::Audio || TrackType == EMediaTrackType::Video)
```

<a id="sym-456542"></a>

## FMediaIOCorePlayerBase::SetTrackFormat

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCorePlayerBase.cpp, строка 538 · function

```
bool FMediaIOCorePlayerBase::SetTrackFormat(EMediaTrackType TrackType,int32 TrackIndex,int32 FormatIndex)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 538–541

```
540 Возвращает false
```

<a id="sym-456543"></a>

## FMediaIOCorePlayerBase::ReadMediaOptions

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCorePlayerBase.cpp, строка 543 · function

```
bool FMediaIOCorePlayerBase::ReadMediaOptions(const IMediaOptions * Options)
```

AST · строки 543–602

```
546 Объявляет — const bool bUseTimeSynchronization = Options->GetMediaOption(TimeSynchronizableMedia::UseTimeSynchronizatioOption, false);
548 Записывает в FrameDelay значение Options->GetMediaOption(TimeSynchronizableMedia::FrameDelay, (int64)0)
549 Записывает в TimeDelay значение Options->GetMediaOption(TimeSynchronizableMedia::TimeDelay, 0.0)
550 Записывает в bAutoDetect значение Options->GetMediaOption(TimeSynchronizableMedia::AutoDetect, false)
552 Записывает в EvaluationType значение (EMediaIOSampleEvaluationType)(Options->GetMediaOption(UE::CaptureCardMediaSource::EvaluationType, (int64)EMediaIOSampleEvaluationType::PlatformTime))
553 Записывает в bJustInTimeRender значение Options->GetMediaOption(UE::CaptureCardMediaSource::RenderJIT, true)
554 Записывает в bFramelock значение Options->GetMediaOption(UE::CaptureCardMediaSource::Framelock, false)
557 Объявляет — int32 Numerator = Options->GetMediaOption(FMediaIOCoreMediaOption::FrameRateNumerator, (int64)30);
558 Объявляет — int32 Denominator = Options->GetMediaOption(FMediaIOCoreMediaOption::FrameRateDenominator, (int64)1);
559 Записывает в VideoFrameRate значение FFrameRate(Numerator, Denominator)
562 Объявляет — int32 ResolutionX = Options->GetMediaOption(FMediaIOCoreMediaOption::ResolutionWidth, (int64)1920);
563 Объявляет — int32 ResolutionY = Options->GetMediaOption(FMediaIOCoreMediaOption::ResolutionHeight, (int64)1080);
564 Записывает в VideoTrackFormat.Dim значение FIntPoint(ResolutionX, ResolutionY)
565 Записывает в VideoTrackFormat.FrameRates значение TRange<float>(VideoFrameRate.AsDecimal())
566 Записывает в VideoTrackFormat.FrameRate значение VideoFrameRate.AsDecimal()
567 Записывает в VideoTrackFormat.TypeName значение Options->GetMediaOption(FMediaIOCoreMediaOption::VideoModeName, FString(TEXT("1080p30")))
572 Если (!bUseTimeSynchronization)
574   Если (EvaluationType == EMediaIOSampleEvaluationType::Timecode)
576     Записывает в EvaluationType значение EMediaIOSampleEvaluationType::PlatformTime
579   Записывает в bFramelock значение false
583 Записывает в BaseSettings.EvaluationType значение GetEvaluationType()
584 Записывает в BaseSettings.FrameRate значение VideoFrameRate
585 Записывает в BaseSettings.PlayerTimeOffset значение MediaIOCorePlayerDetail::HighPerformanceClockDelta
586 Записывает в BaseSettings.AbsoluteMaxBufferSize значение MediaIOCorePlayerDetail::CVarMediaIOMaxBufferSize.GetValueOnGameThread()
588 Объявляет — TSharedPtr<IMediaOptions::FDataContainer, ESPMode::ThreadSafe> DefaultOption;
589 Объявляет — const TSharedPtr<UCaptureCardMediaSource::FOpenColorIODataContainer> OCIODataContainer = StaticCastSharedPtr<UCaptureCardMediaSource::FOpenColorIODataContainer>(Options->GetMediaOption(UE::CaptureCardMediaSource::OpenColorIOSettings, DefaultOption));
590 Если (OCIODataContainer)
592   Записывает в OCIOSettings значение MakeShared<FOpenColorIOColorConversionSettings>(OCIODataContainer->ColorConversionSettings)
595 Объявляет — TSharedPtr<IMediaOptions::FDataContainer, ESPMode::ThreadSafe> DataContainer = Options->GetMediaOption(UE::CaptureCardMediaSource::SourceColorSettingsOption, DefaultOption);
596 Если (DataContainer.IsValid())
598   Записывает в SourceColorSettings значение StaticCastSharedPtr<FNativeMediaSourceColorSettings, IMediaOptions::FDataContainer, ESPMode::ThreadSafe>(DataContainer)
601 Возвращает true
```

<a id="sym-456544"></a>

## FMediaIOCorePlayerBase::NotifyVideoFormatDetected

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCorePlayerBase.cpp, строка 604 · function

```
void FMediaIOCorePlayerBase::NotifyVideoFormatDetected()
```

AST · строки 604–611

```
607 Если (bAutoDetect && CanUseGPUTextureTransfer())
609   Вызывает CreateAndRegisterTextures()
```

<a id="sym-456545"></a>

## FMediaIOCorePlayerBase::GetApplicationSeconds

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCorePlayerBase.cpp, строка 613 · function

```
double FMediaIOCorePlayerBase::GetApplicationSeconds()
```

AST · строки 613–616

```
615 Возвращает MediaIOCorePlayerDetail::HighPerformanceClockDelta + FApp::GetCurrentTime()
```

<a id="sym-456546"></a>

## FMediaIOCorePlayerBase::GetPlatformSeconds

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCorePlayerBase.cpp, строка 618 · function

```
double FMediaIOCorePlayerBase::GetPlatformSeconds()
```

AST · строки 618–621

```
620 Возвращает MediaIOCorePlayerDetail::HighPerformanceClockDelta + FPlatformTime::Seconds()
```

<a id="sym-456547"></a>

## FMediaIOCorePlayerBase::IsTimecodeLogEnabled

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCorePlayerBase.cpp, строка 623 · function

```
bool FMediaIOCorePlayerBase::IsTimecodeLogEnabled()
```

AST · строки 623–630

```
625 Ветка препроцессора — #if !(UE_BUILD_SHIPPING)
626   Возвращает MediaIOCorePlayerDetail::bLogTimecode
627   Ветка препроцессора — #else
628     Возвращает false
```

<a id="sym-456548"></a>

## FMediaIOCorePlayerBase::CanUseGPUTextureTransfer

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCorePlayerBase.cpp, строка 632 · function

```
bool FMediaIOCorePlayerBase::CanUseGPUTextureTransfer() const
```

AST · строки 632–635

```
634 Возвращает GPUTextureTransfer && MediaIOCorePlayerDetail::CVarEnableGPUDirectInput.GetValueOnAnyThread()
```

<a id="sym-456549"></a>

## FMediaIOCorePlayerBase::HasTextureAvailableForGPUTransfer

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCorePlayerBase.cpp, строка 637 · function

```
bool FMediaIOCorePlayerBase::HasTextureAvailableForGPUTransfer() const
```

AST · строки 637–641

```
639 Объявляет — FScopeLock ScopeLock(&TexturesCriticalSection);
640 Возвращает !Textures.IsEmpty()
```

<a id="sym-456550"></a>

## FMediaIOCorePlayerBase::IsJustInTimeRenderingEnabled

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCorePlayerBase.cpp, строка 643 · function

```
bool FMediaIOCorePlayerBase::IsJustInTimeRenderingEnabled() const
```

AST · строки 643–646

```
645 Возвращает bJustInTimeRender
```

<a id="sym-456551"></a>

## FMediaIOCorePlayerBase::AddVideoSampleAfterGPUTransfer_RenderThread

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCorePlayerBase.cpp, строка 648 · function

```
void FMediaIOCorePlayerBase::AddVideoSampleAfterGPUTransfer_RenderThread(const TSharedRef<FMediaIOCoreTextureSampleBase> & Sample)
```

AST · строки 648–658

```
650 Вызывает checkSlow(IsInRenderingThread())
652 Вызывает LogBookmark(TEXT("MIO Tex Copy"), Sample)
654 Если (!IsJustInTimeRenderingEnabled())
656   Вызывает Samples->AddVideo(Sample)
```

<a id="sym-456552"></a>

## FMediaIOCorePlayerBase::OnSampleDestroyed

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCorePlayerBase.cpp, строка 660 · function

```
void FMediaIOCorePlayerBase::OnSampleDestroyed(TRefCountPtr<FRHITexture> InTexture)
```

AST · строки 660–667

```
662 Объявляет — FScopeLock ScopeLock(&TexturesCriticalSection);
663 Если (InTexture && RegisteredTextures.Contains(InTexture))
665   Вызывает Textures.Add(InTexture)
```

<a id="sym-456553"></a>

## FMediaIOCorePlayerBase::RegisterSampleBuffer

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCorePlayerBase.cpp, строка 669 · function

```
void FMediaIOCorePlayerBase::RegisterSampleBuffer(const TSharedPtr<FMediaIOCoreTextureSampleBase> & InSample)
```

AST · строки 669–714

```
671 Если (!RegisteredBuffers.Contains(InSample->GetMutableBuffer()))
673   Вызывает RegisteredBuffers.Add(InSample->GetMutableBuffer())
676   Вызывает ENQUEUE_RENDER_COMMAND(RegisterSampleBuffers)([this, InSample](FRHICommandListImmediate&) { if (!InSample->GetMutableBuffer()) { UE_LOGF(LogMediaIOCore, Error, "A buffer was not available while performing a gpu texture transfer."); return; } if (!InSample->GetTexture()) { UE_LOGF(LogMediaIOCore, Error, "A texture was not available while performing a gpu texture transfer."); return; } const uint32 TextureWidth = InSample->GetTexture()->GetDesc().Extent.X; const uint32 TextureHeight = InSample->GetTexture()->GetDesc().Extent.Y; uint32 TextureStride = TextureWidth * 4; EPixelFormat Format = InSample->GetTexture()->GetFormat(); if (Format == PF_R32G32B32A32_UINT) { TextureStride *= 4; } UE_LOGF(LogMediaIOCore, Verbose, "Registering buffer %llu", reinterpret_cast<uintptr_t>(InSample->GetMutableBuffer())); UE::GPUTextureTransfer::FRegisterDMABufferArgs Args; Args.Buffer = InSample->GetMutableBuffer(); Args.Width = TextureWidth; Args.Height = TextureHeight; Args.Stride = TextureStride; Args.PixelFormat = Format == PF_B8G8R8A8 ? UE::GPUTextureTransfer::EPixelFormat::PF_8Bit : UE::GPUTextureTransfer::EPixelFormat::PF_10Bit; GPUTextureTransfer->RegisterBuffer(Args); })
710 Иначе
712   Вызывает UE_LOGF(LogMediaIOCore, VeryVerbose, "Buffer already registered: %llu", reinterpret_cast<uintptr_t>(InSample->GetMutableBuffer()))
```

<a id="sym-456554"></a>

## FMediaIOCorePlayerBase::RegisterSampleBuffer::__anon75f725ea0302

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCorePlayerBase.cpp, строка 677 · function

```
FMediaIOCorePlayerBase::RegisterSampleBuffer::__anon75f725ea0302(FRHICommandListImmediate&)
```

Лямбда AST · строки 677–708

```
676 Захват лямбды — [this, InSample]
678 Если (!InSample->GetMutableBuffer())
680   Вызывает UE_LOGF(LogMediaIOCore, Error, "A buffer was not available while performing a gpu texture transfer.")
681   Завершает вызов без значения
684 Если (!InSample->GetTexture())
686   Вызывает UE_LOGF(LogMediaIOCore, Error, "A texture was not available while performing a gpu texture transfer.")
687   Завершает вызов без значения
690 Объявляет — const uint32 TextureWidth = InSample->GetTexture()->GetDesc().Extent.X;
691 Объявляет — const uint32 TextureHeight = InSample->GetTexture()->GetDesc().Extent.Y;
692 Объявляет — uint32 TextureStride = TextureWidth * 4;
694 Объявляет — EPixelFormat Format = InSample->GetTexture()->GetFormat();
695 Если (Format == PF_R32G32B32A32_UINT)
697   Обновляет TextureStride операцией *= с 4
700 Вызывает UE_LOGF(LogMediaIOCore, Verbose, "Registering buffer %llu", reinterpret_cast<uintptr_t>(InSample->GetMutableBuffer()))
701 Объявляет — UE::GPUTextureTransfer::FRegisterDMABufferArgs Args;
702 Записывает в Args.Buffer значение InSample->GetMutableBuffer()
703 Записывает в Args.Width значение TextureWidth
704 Записывает в Args.Height значение TextureHeight
705 Записывает в Args.Stride значение TextureStride
706 Записывает в Args.PixelFormat значение Format == PF_B8G8R8A8 ? UE::GPUTextureTransfer::EPixelFormat::PF_8Bit : UE::GPUTextureTransfer::EPixelFormat::PF_10Bit
707 Вызывает GPUTextureTransfer->RegisterBuffer(Args)
```

<a id="sym-456555"></a>

## FMediaIOCorePlayerBase::UnregisterSampleBuffers

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCorePlayerBase.cpp, строка 716 · function

```
void FMediaIOCorePlayerBase::UnregisterSampleBuffers()
```

AST · строки 716–730

```
718 Вызывает ENQUEUE_RENDER_COMMAND(UnregisterSampleBuffers)([TextureTransfer = GPUTextureTransfer, BuffersToUnregister = RegisteredBuffers](FRHICommandListImmediate&) { if (TextureTransfer) { for (void* RegisteredBuffer : BuffersToUnregister) { TextureTransfer->UnregisterBuffer(RegisteredBuffer); } } })
729 Вызывает RegisteredBuffers.Reset()
```

<a id="sym-456556"></a>

## FMediaIOCorePlayerBase::UnregisterSampleBuffers::__anon75f725ea0402

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCorePlayerBase.cpp, строка 719 · function

```
FMediaIOCorePlayerBase::UnregisterSampleBuffers::__anon75f725ea0402(FRHICommandListImmediate&)
```

Лямбда AST · строки 719–727

```
718 Захват лямбды — [TextureTransfer = GPUTextureTransfer, BuffersToUnregister = RegisteredBuffers]
720 Если (TextureTransfer)
722   Перебор — for (void* RegisteredBuffer : BuffersToUnregister)
724     Вызывает TextureTransfer->UnregisterBuffer(RegisteredBuffer)
```

<a id="sym-456557"></a>

## FMediaIOCorePlayerBase::CreateAndRegisterTextures

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCorePlayerBase.cpp, строка 732 · function

```
void FMediaIOCorePlayerBase::CreateAndRegisterTextures()
```

AST · строки 732–833

```
735 Если (!IsInGameThread())
737   Вызывает AsyncTask(ENamedThreads::GameThread, [this]() { CreateAndRegisterTextures(); })
742   Завершает вызов без значения
746 Вызывает UnregisterTextures()
748 Вызывает ENQUEUE_RENDER_COMMAND(MediaIOCorePlayerCreateTextures)( [this](FRHICommandListImmediate& CommandList) { if (!GPUTextureTransfer) { UE_LOGF(LogMediaIOCore, Error, "Could not register textures for gpu texture transfer, as the GPUTextureTransfer object was null."); return; } // We need only one texture for JIT rendering. However the original non-JITR pipeline // requires the number of textures must not be less than the number of buffers const bool bIsJustInTimeRenderingEnabled = IsJustInTimeRenderingEnabled(); const uint32 VideoFrameBuffersAmount = GetNumVideoFrameBuffers(); const uint32 TexturesAmount = bIsJustInTimeRenderingEnabled ? 1 : VideoFrameBuffersAmount; RegisteredTextures.Reserve(TexturesAmount); Textures.Reserve(TexturesAmount); for (uint8 Index = 0; Index < TexturesAmount; Index++) { TRefCountPtr<FRHITexture> RHITexture; const FString TextureName = FString::Printf(TEXT("FMediaIOCorePlayerTexture %d"), Index); uint32 TextureWidth = VideoTrackFormat.Dim.X; const uint32 TextureHeight = VideoTrackFormat.Dim.Y; uint32 Stride = TextureWidth; EPixelFormat InputFormat = EPixelFormat::PF_Unknown; EMediaIOCoreColorFormat ColorFormat = GetColorFormat(); if (ColorFormat == EMediaIOCoreColorFormat::YUV8) { InputFormat = EPixelFormat::PF_B8G8R8A8; TextureWidth /= 2; Stride = TextureWidth * 4; } else if (ColorFormat == EMediaIOCoreColorFormat::YUV10) { InputFormat = EPixelFormat::PF_A2B10G10R10; TextureWidth = 4 * (TextureWidth / 6); Stride = TextureWidth * 4; } else { checkf(false, TEXT("Format not supported")); } ETextureCreateFlags CreateFlags = ETextureCreateFlags::Shared; if (RHIGetInterfaceType() == ERHIInterfaceType::Vulkan) { CreateFlags = ETextureCreateFlags::External; } FRHITextureCreateDesc CreateDesc = FRHITextureCreateDesc::Create2D(*TextureName) .SetExtent(TextureWidth, TextureHeight) .SetFormat(InputFormat) .SetClearValue(FClearValueBinding::White) .SetFlags(CreateFlags | ETextureCreateFlags::RenderTargetable | ETextureCreateFlags::ShaderResource) .SetInitialState(ERHIAccess::SRVMask); RHITexture = CommandList.CreateTexture(CreateDesc); UE_LOGF(LogMediaIOCore, Verbose, "Registering texture %llu", reinterpret_cast<uintptr_t>(RHITexture->GetNativeResource())); UE::GPUTextureTransfer::FRegisterDMATextureArgs Args; Args.RHITexture = RHITexture.GetReference(); Args.Stride = Stride; Args.Width = TextureWidth; Args.Height = TextureHeight; Args.RHIResourceMemory = nullptr; Args.PixelFormat = ColorFormat == EMediaIOCoreColorFormat::YUV8 ? UE::GPUTextureTransfer::EPixelFormat::PF_8Bit : UE::GPUTextureTransfer::EPixelFormat::PF_10Bit; GPUTextureTransfer->RegisterTexture(Args); RegisteredTextures.Add(RHITexture); { FScopeLock Lock(&TexturesCriticalSection); Textures.Add(RHITexture); } } })
830 Объявляет — FRenderCommandFence RenderFence;
831 Вызывает RenderFence.BeginFence()
832 Вызывает RenderFence.Wait()
```

<a id="sym-456558"></a>

## FMediaIOCorePlayerBase::CreateAndRegisterTextures::__anon75f725ea0502

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCorePlayerBase.cpp, строка 738 · function

```
FMediaIOCorePlayerBase::CreateAndRegisterTextures::__anon75f725ea0502()
```

Лямбда AST · строки 738–740

```
737 Захват лямбды — [this]
739 Вызывает CreateAndRegisterTextures()
```

<a id="sym-456559"></a>

## FMediaIOCorePlayerBase::CreateAndRegisterTextures::__anon75f725ea0602

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCorePlayerBase.cpp, строка 750 · function

```
FMediaIOCorePlayerBase::CreateAndRegisterTextures::__anon75f725ea0602(FRHICommandListImmediate& CommandList)
```

Лямбда AST · строки 750–828

```
749 Захват лямбды — [this]
751 Если (!GPUTextureTransfer)
753   Вызывает UE_LOGF(LogMediaIOCore, Error, "Could not register textures for gpu texture transfer, as the GPUTextureTransfer object was null.")
754   Завершает вызов без значения
759 Объявляет — const bool bIsJustInTimeRenderingEnabled = IsJustInTimeRenderingEnabled();
760 Объявляет — const uint32 VideoFrameBuffersAmount = GetNumVideoFrameBuffers();
761 Объявляет — const uint32 TexturesAmount = bIsJustInTimeRenderingEnabled ? 1 : VideoFrameBuffersAmount;
763 Вызывает RegisteredTextures.Reserve(TexturesAmount)
764 Вызывает Textures.Reserve(TexturesAmount)
766 Цикл — for (uint8 Index = 0; Index < TexturesAmount; Index++)
768   Объявляет — TRefCountPtr<FRHITexture> RHITexture;
769   Объявляет — const FString TextureName = FString::Printf(TEXT("FMediaIOCorePlayerTexture %d"), Index);
771   Объявляет — uint32 TextureWidth = VideoTrackFormat.Dim.X;
772   Объявляет — const uint32 TextureHeight = VideoTrackFormat.Dim.Y;
773   Объявляет — uint32 Stride = TextureWidth;
774   Объявляет — EPixelFormat InputFormat = EPixelFormat::PF_Unknown;
776   Объявляет — EMediaIOCoreColorFormat ColorFormat = GetColorFormat();
778   Если (ColorFormat == EMediaIOCoreColorFormat::YUV8)
780     Записывает в InputFormat значение EPixelFormat::PF_B8G8R8A8
781     Обновляет TextureWidth операцией /= с 2
782     Записывает в Stride значение TextureWidth * 4
784   Иначе
784     Если (ColorFormat == EMediaIOCoreColorFormat::YUV10)
786       Записывает в InputFormat значение EPixelFormat::PF_A2B10G10R10
787       Записывает в TextureWidth значение 4 * (TextureWidth / 6)
788       Записывает в Stride значение TextureWidth * 4
790     Иначе
792       Вызывает checkf(false, TEXT("Format not supported"))
795   Объявляет — ETextureCreateFlags CreateFlags = ETextureCreateFlags::Shared;
796   Если (RHIGetInterfaceType() == ERHIInterfaceType::Vulkan)
798     Записывает в CreateFlags значение ETextureCreateFlags::External
801   Объявляет — FRHITextureCreateDesc CreateDesc = FRHITextureCreateDesc::Create2D(*TextureName) .SetExtent(TextureWidth, TextureHeight) .SetFormat(InputFormat) .SetClearValue(FClearValueBinding::White) .SetFlags(CreateFlags | ETextureCreateFlags::RenderTargetable | ETextureCreateFlags::ShaderResource) .SetInitialState(ERHIAccess::SRVMask);
808   Записывает в RHITexture значение CommandList.CreateTexture(CreateDesc)
810   Вызывает UE_LOGF(LogMediaIOCore, Verbose, "Registering texture %llu", reinterpret_cast<uintptr_t>(RHITexture->GetNativeResource()))
812   Объявляет — UE::GPUTextureTransfer::FRegisterDMATextureArgs Args;
813   Записывает в Args.RHITexture значение RHITexture.GetReference()
814   Записывает в Args.Stride значение Stride
815   Записывает в Args.Width значение TextureWidth
816   Записывает в Args.Height значение TextureHeight
817   Записывает в Args.RHIResourceMemory значение nullptr
818   Записывает в Args.PixelFormat значение ColorFormat == EMediaIOCoreColorFormat::YUV8 ? UE::GPUTextureTransfer::EPixelFormat::PF_8Bit : UE::GPUTextureTransfer::EPixelFormat::PF_10Bit
820   Вызывает GPUTextureTransfer->RegisterTexture(Args)
821   Вызывает RegisteredTextures.Add(RHITexture)
824   Объявляет — FScopeLock Lock(&TexturesCriticalSection);
825   Вызывает Textures.Add(RHITexture)
```

<a id="sym-456560"></a>

## FMediaIOCorePlayerBase::UnregisterTextures

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCorePlayerBase.cpp, строка 835 · function

```
void FMediaIOCorePlayerBase::UnregisterTextures()
```

AST · строки 835–856

```
838 Вызывает ENQUEUE_RENDER_COMMAND(UnregisterSampleBuffers)([TextureTransfer = GPUTextureTransfer, TexturesToUnregister = RegisteredTextures](FRHICommandList& CommandList) { if (TextureTransfer) { for (const TRefCountPtr<FRHITexture>& RHITexture : TexturesToUnregister) { UE_LOGF(LogMediaIOCore, Verbose, "Unregistering texture %llu", reinterpret_cast<uintptr_t>(RHITexture->GetNativeResource())); TextureTransfer->UnregisterTexture(RHITexture.GetReference()); } } })
850 Вызывает RegisteredTextures.Reset()
853 Объявляет — FScopeLock Lock(&TexturesCriticalSection);
854 Вызывает Textures.Reset()
```

<a id="sym-456561"></a>

## FMediaIOCorePlayerBase::UnregisterTextures::__anon75f725ea0702

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCorePlayerBase.cpp, строка 839 · function

```
FMediaIOCorePlayerBase::UnregisterTextures::__anon75f725ea0702(FRHICommandList& CommandList)
```

Лямбда AST · строки 839–848

```
838 Захват лямбды — [TextureTransfer = GPUTextureTransfer, TexturesToUnregister = RegisteredTextures]
840 Если (TextureTransfer)
842   Перебор — for (const TRefCountPtr<FRHITexture>& RHITexture : TexturesToUnregister)
844     Вызывает UE_LOGF(LogMediaIOCore, Verbose, "Unregistering texture %llu", reinterpret_cast<uintptr_t>(RHITexture->GetNativeResource()))
845     Вызывает TextureTransfer->UnregisterTexture(RHITexture.GetReference())
```

<a id="sym-456562"></a>

## FMediaIOCorePlayerBase::PreGPUTransfer

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCorePlayerBase.cpp, строка 858 · function

```
void FMediaIOCorePlayerBase::PreGPUTransfer(const TSharedPtr<FMediaIOCoreTextureSampleBase> & InSample)
```

AST · строки 858–893

```
860 Объявляет — TRefCountPtr<FRHITexture> Texture;
864 Объявляет — FScopeLock Lock(&TexturesCriticalSection);
866 Объявляет — const bool bHasTexture = !Textures.IsEmpty();
867 Вызывает ensureMsgf(bHasTexture, TEXT("No texture available while doing a gpu texture transfer."))
869 Если (bHasTexture)
871   Записывает в Texture значение Textures.Pop()
876 Если (Texture && RegisteredTextures.Contains(Texture))
878   Вызывает InSample->SetTexture(Texture)
879   Вызывает InSample->SetDestructionCallback([MediaPlayerWeakPtr = TWeakPtr<FMediaIOCorePlayerBase>(AsShared())](TRefCountPtr<FRHITexture> InTexture) { if (TSharedPtr<FMediaIOCorePlayerBase> MediaPlayerPtr = MediaPlayerWeakPtr.Pin()) { MediaPlayerPtr->OnSampleDestroyed(InTexture); } })
887   Вызывает RegisterSampleBuffer(InSample)
889 Иначе
891   Вызывает UE_LOGF(LogMediaIOCore, Display, "Unregistered texture %llu encountered while doing a gpu texture transfer.", Texture ? reinterpret_cast<uintptr_t>(Texture->GetNativeResource()) : 0)
```

<a id="sym-456563"></a>

## FMediaIOCorePlayerBase::PreGPUTransfer::__anon75f725ea0802

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCorePlayerBase.cpp, строка 880 · function

```
FMediaIOCorePlayerBase::PreGPUTransfer::__anon75f725ea0802(TRefCountPtr<FRHITexture> InTexture)
```

Лямбда AST · строки 880–885

```
879 Захват лямбды — [MediaPlayerWeakPtr = TWeakPtr<FMediaIOCorePlayerBase>(AsShared())]
881 Если (TSharedPtr<FMediaIOCorePlayerBase> MediaPlayerPtr = MediaPlayerWeakPtr.Pin())
883   Вызывает MediaPlayerPtr->OnSampleDestroyed(InTexture)
```

<a id="sym-456564"></a>

## FMediaIOCorePlayerBase::PreGPUTransferJITR

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCorePlayerBase.cpp, строка 895 · function

```
void FMediaIOCorePlayerBase::PreGPUTransferJITR(const TSharedPtr<FMediaIOCoreTextureSampleBase> & InSample,const TSharedPtr<FMediaIOCoreTextureSampleBase> & InJITRProxySample)
```

AST · строки 895–924

```
897 Объявляет — TRefCountPtr<FRHITexture> Texture;
901 Объявляет — FScopeLock Lock(&TexturesCriticalSection);
903 Объявляет — const bool bHasTexture = !Textures.IsEmpty();
906 Вызывает ensureMsgf(bHasTexture, TEXT("No texture available while doing a gpu texture transfer."))
908 Записывает в Texture значение Textures[0]
912 Если (Texture && RegisteredTextures.Contains(Texture))
915   Вызывает InJITRProxySample->SetTexture(Texture)
916   Вызывает InJITRProxySample->SetBuffer(InSample->GetMutableBuffer())
918   Вызывает RegisterSampleBuffer(InJITRProxySample)
920 Иначе
922   Вызывает UE_LOGF(LogMediaIOCore, Display, "Unregistered texture %llu encountered while doing a gpu texture transfer.", Texture ? reinterpret_cast<uintptr_t>(Texture->GetNativeResource()) : 0)
```

<a id="sym-456565"></a>

## FMediaIOCorePlayerBase::ExecuteGPUTransfer

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCorePlayerBase.cpp, строка 926 · function

```
void FMediaIOCorePlayerBase::ExecuteGPUTransfer(const TSharedPtr<FMediaIOCoreTextureSampleBase> & InSample)
```

AST · строки 926–945

```
928 Вызывает ENQUEUE_RENDER_COMMAND(StartGPUTextureTransferCopy)( [MediaPlayerWeakPtr = TWeakPtr<FMediaIOCorePlayerBase>(AsShared()), InSample](FRHICommandListImmediate& RHICmdList) { if (InSample->GetTexture()) { if (TSharedPtr<FMediaIOCorePlayerBase> MediaPlayerPtr = MediaPlayerWeakPtr.Pin(); MediaPlayerPtr != nullptr && MediaPlayerPtr->GPUTextureTransfer != nullptr) { void* Buffer = InSample->GetMutableBuffer(); UE_LOGF(LogMediaIOCore, Verbose, "Starting Transfer with buffer %llu", reinterpret_cast<uintptr_t>(Buffer)); MediaPlayerPtr->GPUTextureTransfer->TransferTexture(Buffer, InSample->GetTexture(), UE::GPUTextureTransfer::ETransferDirection::CPU_TO_GPU); MediaPlayerPtr->GPUTextureTransfer->BeginSync((InSample)->GetMutableBuffer(), UE::GPUTextureTransfer::ETransferDirection::CPU_TO_GPU); MediaPlayerPtr->AddVideoSampleAfterGPUTransfer_RenderThread(InSample.ToSharedRef()); MediaPlayerPtr->GPUTextureTransfer->EndSync(InSample->GetMutableBuffer()); } } })
```

<a id="sym-456566"></a>

## FMediaIOCorePlayerBase::ExecuteGPUTransfer::__anon75f725ea0902

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCorePlayerBase.cpp, строка 930 · function

```
FMediaIOCorePlayerBase::ExecuteGPUTransfer::__anon75f725ea0902(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 930–944

```
929 Захват лямбды — [MediaPlayerWeakPtr = TWeakPtr<FMediaIOCorePlayerBase>(AsShared()), InSample]
931 Если (InSample->GetTexture())
933   Если (TSharedPtr<FMediaIOCorePlayerBase> MediaPlayerPtr = MediaPlayerWeakPtr.Pin(); MediaPlayerPtr != nullptr && MediaPlayerPtr->GPUTextureTransfer != nullptr)
936     Объявляет — void* Buffer = InSample->GetMutableBuffer();
937     Вызывает UE_LOGF(LogMediaIOCore, Verbose, "Starting Transfer with buffer %llu", reinterpret_cast<uintptr_t>(Buffer))
938     Вызывает MediaPlayerPtr->GPUTextureTransfer->TransferTexture(Buffer, InSample->GetTexture(), UE::GPUTextureTransfer::ETransferDirection::CPU_TO_GPU)
939     Вызывает MediaPlayerPtr->GPUTextureTransfer->BeginSync((InSample)->GetMutableBuffer(), UE::GPUTextureTransfer::ETransferDirection::CPU_TO_GPU)
940     Вызывает MediaPlayerPtr->AddVideoSampleAfterGPUTransfer_RenderThread(InSample.ToSharedRef())
941     Вызывает MediaPlayerPtr->GPUTextureTransfer->EndSync(InSample->GetMutableBuffer())
```

<a id="sym-456567"></a>

## FMediaIOCorePlayerBase::GetSamples_Internal

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCorePlayerBase.cpp, строка 947 · function

```
FMediaIOCoreSamples & FMediaIOCorePlayerBase::GetSamples_Internal()
```

Границы Ctags · строки 947–954

```
949 Если (IsJustInTimeRenderingEnabled())
951   Возвращает *JITRSamples
953 Возвращает *Samples
```

<a id="sym-456568"></a>

## FMediaIOCorePlayerBase::Deinterlace

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCorePlayerBase.cpp, строка 956 · function

```
TArray<TSharedRef<FMediaIOCoreTextureSampleBase>> FMediaIOCorePlayerBase::Deinterlace(const UE::MediaIOCore::FVideoFrame & InVideoFrame) const
```

AST · строки 956–976

```
958 Если (Deinterlacer)
960   Объявляет — TArray<TSharedRef<FMediaIOCoreTextureSampleBase>> DeinterlacedSamples = Deinterlacer->Deinterlace(InVideoFrame);
964   Объявляет — using namespace UE::MediaIOCore;
965   Объявляет — const FName SyncName = InterlaceFieldSync::GetInputSyncName(OpenUrl);
966   Если (!SyncName.IsNone() && DeinterlacedSamples.Num() == 2)
968     Объявляет — FDisplayedFieldRegistry& Registry = FDisplayedFieldRegistry::Get();
969     Вызывает Registry.TagSample(&DeinterlacedSamples[0].Get(), SyncName, EDisplayedFieldIdentity::FirstField)
970     Вызывает Registry.TagSample(&DeinterlacedSamples[1].Get(), SyncName, EDisplayedFieldIdentity::SecondField)
973   Возвращает DeinterlacedSamples
975 Возвращает {}
```

<a id="sym-456569"></a>

## FMediaIOCorePlayerBase::GetChannels

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCorePlayerBase.cpp, строка 978 · function

```
TArray<ITimedDataInputChannel * > FMediaIOCorePlayerBase::GetChannels() const
```

AST · строки 978–981

```
980 Возвращает Channels
```

<a id="sym-456570"></a>

## FMediaIOCorePlayerBase::GetDisplayName

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCorePlayerBase.cpp, строка 983 · function

```
FText FMediaIOCorePlayerBase::GetDisplayName() const
```

AST · строки 983–998

```
985 Объявляет — IMediaModule* MediaModule = FModuleManager::Get().GetModulePtr<IMediaModule>("Media");
986 Если (!MediaModule)
988   Возвращает LOCTEXT("InvalidMediaModule", "NoMediaModule")
991 Объявляет — IMediaPlayerFactory* PlayerFactory = MediaModule->GetPlayerFactory(GetPlayerPluginGUID());
992 Если (PlayerFactory == nullptr)
994   Возвращает LOCTEXT("InvalidPlayerFactory", "NoPlayerFactory")
997 Возвращает FText::Format(LOCTEXT("PlayerDisplayName", "{0} - {1}"), FText::FromName(PlayerFactory->GetPlayerName()), FText::FromString(GetUrl()))
```

<a id="sym-456571"></a>

## FMediaIOCorePlayerBase::GetEvaluationType

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCorePlayerBase.cpp, строка 1000 · function

```
ETimedDataInputEvaluationType FMediaIOCorePlayerBase::GetEvaluationType() const
```

AST · строки 1000–1017

```
1002 Выбор ветви — switch (EvaluationType)
1004   Ветка EMediaIOSampleEvaluationType::Latest
1005     Возвращает ETimedDataInputEvaluationType::None
1007   Ветка EMediaIOSampleEvaluationType::PlatformTime
1008     Возвращает ETimedDataInputEvaluationType::PlatformTime
1010   Ветка EMediaIOSampleEvaluationType::Timecode
1011     Возвращает ETimedDataInputEvaluationType::Timecode
1013   Ветка default
1014     Вызывает checkNoEntry()
1015     Возвращает ETimedDataInputEvaluationType::None
```

<a id="sym-456572"></a>

## FMediaIOCorePlayerBase::SetEvaluationType

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCorePlayerBase.cpp, строка 1019 · function

```
void FMediaIOCorePlayerBase::SetEvaluationType(ETimedDataInputEvaluationType Evaluation)
```

AST · строки 1019–1059

```
1021 Объявляет — bool bNewEvaluationModeSet = false;
1023 Выбор ветви — switch (Evaluation)
1025   Ветка ETimedDataInputEvaluationType::None
1026     Записывает в bNewEvaluationModeSet значение (EvaluationType != EMediaIOSampleEvaluationType::Latest)
1027     Записывает в EvaluationType значение EMediaIOSampleEvaluationType::Latest
1028     Выходит из ближайшего цикла или switch — break;
1030   Ветка ETimedDataInputEvaluationType::PlatformTime
1031     Записывает в bNewEvaluationModeSet значение (EvaluationType != EMediaIOSampleEvaluationType::PlatformTime)
1032     Записывает в EvaluationType значение EMediaIOSampleEvaluationType::PlatformTime
1033     Выходит из ближайшего цикла или switch — break;
1035   Ветка ETimedDataInputEvaluationType::Timecode
1036     Записывает в bNewEvaluationModeSet значение (EvaluationType != EMediaIOSampleEvaluationType::Timecode)
1037     Записывает в EvaluationType значение EMediaIOSampleEvaluationType::Timecode
1038     Выходит из ближайшего цикла или switch — break;
1040   Ветка default
1041     Вызывает checkNoEntry()
1042     Выходит из ближайшего цикла или switch — break;
1045 Если (bNewEvaluationModeSet)
1047   Записывает в BaseSettings.EvaluationType значение GetEvaluationType()
1048   Вызывает SetupSampleChannels()
1050   Если (UCaptureCardMediaSource* CaptureSource = Cast<UCaptureCardMediaSource>(MediaSourceObject.Get()))
1052     Записывает в CaptureSource->EvaluationType значение EvaluationType
1053     Если (EvaluationType == EMediaIOSampleEvaluationType::Timecode)
1055       Записывает в CaptureSource->bUseTimeSynchronization значение true
```

<a id="sym-456573"></a>

## FMediaIOCorePlayerBase::GetEvaluationOffsetInSeconds

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCorePlayerBase.cpp, строка 1061 · function

```
double FMediaIOCorePlayerBase::GetEvaluationOffsetInSeconds() const
```

AST · строки 1061–1078

```
1063 Выбор ветви — switch (EvaluationType)
1065   Ветка EMediaIOSampleEvaluationType::Latest
1066     Возвращает 0
1068   Ветка EMediaIOSampleEvaluationType::PlatformTime
1069     Возвращает TimeDelay
1071   Ветка EMediaIOSampleEvaluationType::Timecode
1072     Возвращает ITimedDataInput::ConvertFrameOffsetInSecondOffset(FrameDelay, VideoFrameRate)
1074   Ветка default
1075     Вызывает checkNoEntry()
1076     Возвращает 0
```

<a id="sym-456574"></a>

## FMediaIOCorePlayerBase::SetEvaluationOffsetInSeconds

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCorePlayerBase.cpp, строка 1080 · function

```
void FMediaIOCorePlayerBase::SetEvaluationOffsetInSeconds(double Offset)
```

AST · строки 1080–1108

```
1082 Выбор ветви — switch (EvaluationType)
1084   Ветка EMediaIOSampleEvaluationType::Latest
1085     Выходит из ближайшего цикла или switch — break;
1087   Ветка EMediaIOSampleEvaluationType::PlatformTime
1088     Записывает в TimeDelay значение Offset
1089     Выходит из ближайшего цикла или switch — break;
1091   Ветка EMediaIOSampleEvaluationType::Timecode
1093     Объявляет — const double FrameOffset = ITimedDataInput::ConvertSecondOffsetInFrameOffset(Offset, VideoFrameRate);
1094     Записывает в FrameDelay значение FMath::CeilToInt(FrameOffset)
1095     Выходит из ближайшего цикла или switch — break;
1098   Ветка default
1099     Вызывает checkNoEntry()
1100     Выходит из ближайшего цикла или switch — break;
1103 Если (UTimeSynchronizableMediaSource* Source = Cast<UTimeSynchronizableMediaSource>(MediaSourceObject.Get()))
1105   Записывает в Source->FrameDelay значение FrameDelay
1106   Записывает в Source->TimeDelay значение TimeDelay
```

<a id="sym-456575"></a>

## FMediaIOCorePlayerBase::GetFrameRate

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCorePlayerBase.cpp, строка 1110 · function

```
FFrameRate FMediaIOCorePlayerBase::GetFrameRate() const
```

AST · строки 1110–1113

```
1112 Возвращает VideoFrameRate
```

<a id="sym-456576"></a>

## FMediaIOCorePlayerBase::IsDataBufferSizeControlledByInput

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCorePlayerBase.cpp, строка 1115 · function

```
bool FMediaIOCorePlayerBase::IsDataBufferSizeControlledByInput() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1115–1119

```
1118 Возвращает false
```

<a id="sym-456577"></a>

## FMediaIOCorePlayerBase::AddChannel

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCorePlayerBase.cpp, строка 1121 · function

```
void FMediaIOCorePlayerBase::AddChannel(ITimedDataInputChannel * Channel)
```

Передаёт управление Channels.AddUnique с аргументами Channel. Сам вызов записан как отдельная инструкция.

AST · строки 1121–1124

```
1123 Вызывает Channels.AddUnique(Channel)
```

<a id="sym-456578"></a>

## FMediaIOCorePlayerBase::RemoveChannel

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCorePlayerBase.cpp, строка 1126 · function

```
void FMediaIOCorePlayerBase::RemoveChannel(ITimedDataInputChannel * Channel)
```

Передаёт управление Channels.Remove с аргументами Channel. Сам вызов записан как отдельная инструкция.

AST · строки 1126–1129

```
1128 Вызывает Channels.Remove(Channel)
```

<a id="sym-456579"></a>

## FMediaIOCorePlayerBase::SupportsSubFrames

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCorePlayerBase.cpp, строка 1131 · function

```
bool FMediaIOCorePlayerBase::SupportsSubFrames() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1131–1134

```
1133 Возвращает false
```

<a id="sym-456580"></a>

## FMediaIOCorePlayerBase::GetSettingsObject

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCorePlayerBase.cpp, строка 1136 · function

```
UObject * FMediaIOCorePlayerBase::GetSettingsObject() const
```

Возвращает результат MediaSourceObject.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1136–1139

```
1138 Возвращает MediaSourceObject.Get()
```

<a id="sym-456581"></a>

## FMediaIOCorePlayerBase::AddAudioSample

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCorePlayerBase.cpp, строка 1141 · function

```
void FMediaIOCorePlayerBase::AddAudioSample(const TSharedRef<FMediaIOCoreAudioSampleBase> & Sample)
```

AST · строки 1141–1144

```
1143 Вызывает GetSamples_Internal().AddAudio(Sample)
```

<a id="sym-456582"></a>

## FMediaIOCorePlayerBase::AddCaptionSample

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCorePlayerBase.cpp, строка 1146 · function

```
void FMediaIOCorePlayerBase::AddCaptionSample(const TSharedRef<FMediaIOCoreCaptionSampleBase> & Sample)
```

AST · строки 1146–1149

```
1148 Вызывает GetSamples_Internal().AddCaption(Sample)
```

<a id="sym-456583"></a>

## FMediaIOCorePlayerBase::AddMetadataSample

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCorePlayerBase.cpp, строка 1151 · function

```
void FMediaIOCorePlayerBase::AddMetadataSample(const TSharedRef<FMediaIOCoreBinarySampleBase> & Sample)
```

AST · строки 1151–1154

```
1153 Вызывает GetSamples_Internal().AddMetadata(Sample)
```

<a id="sym-456584"></a>

## FMediaIOCorePlayerBase::AddSubtitleSample

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCorePlayerBase.cpp, строка 1156 · function

```
void FMediaIOCorePlayerBase::AddSubtitleSample(const TSharedRef<FMediaIOCoreSubtitleSampleBase> & Sample)
```

AST · строки 1156–1159

```
1158 Вызывает GetSamples_Internal().AddSubtitle(Sample)
```

<a id="sym-456585"></a>

## FMediaIOCorePlayerBase::AddVideoSample

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCorePlayerBase.cpp, строка 1161 · function

```
void FMediaIOCorePlayerBase::AddVideoSample(const TSharedRef<FMediaIOCoreTextureSampleBase> & Sample)
```

AST · строки 1161–1190

```
1163 Вызывает LogBookmark(TEXT("MIO in"), Sample)
1167 Если (IsJustInTimeRenderingEnabled())
1169   Вызывает Samples->AddVideo(Sample)
1172 Иначе
1174   Объявляет — const bool bCanUseGPUTextureTransfer = CanUseGPUTextureTransfer();
1175   Объявляет — const bool bIsAwaitingForGPUTransfer = Sample->IsAwaitingForGPUTransfer();
1179   Если (bCanUseGPUTextureTransfer && bIsAwaitingForGPUTransfer)
1181     Вызывает PreGPUTransfer(Sample)
1182     Вызывает ExecuteGPUTransfer(Sample)
1185   Иначе
1187     Вызывает Samples->AddVideo(Sample)
```

<a id="sym-456586"></a>

## FMediaIOCorePlayerBase::JustInTimeSampleRender_RenderThread

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCorePlayerBase.cpp, строка 1192 · function

```
bool FMediaIOCorePlayerBase::JustInTimeSampleRender_RenderThread(FRHICommandListImmediate & RHICmdList,FTextureRHIRef & InDestinationTexture,TSharedPtr<FMediaIOCoreTextureSampleBase> & JITRProxySample)
```

AST · строки 1192–1238

```
1194 Вызывает checkSlow(IsInRenderingThread())
1197 Если (!JITRProxySample.IsValid())
1199   Вызывает UE_LOGF(LogMediaIOCore, Warning, "Invalid JITR sample.")
1200   Возвращает false
1204 Если (LastEngineRTFrameThatUpdatedJustInTime == GFrameCounterRenderThread)
1206   Возвращает false
1210 Объявляет — FFrameInfo FrameInformation;
1211 Записывает в FrameInformation.RequestedTimecode значение JITRProxySample->GetTimecode().Get(FTimecode())
1212 Записывает в FrameInformation.SampleTimespan значение JITRProxySample->GetTime().Time
1213 Записывает в FrameInformation.EvaluationOffset значение JITRProxySample->GetEvaluationOffsetInSeconds()
1215 Объявляет — TSharedPtr<FMediaIOCoreTextureSampleBase> SourceSample = PickSampleToRender_RenderThread(FrameInformation);
1217 Если (!SourceSample)
1219   Вызывает UE_LOGF(LogMediaIOCore, Warning, "JustInTimeSampleRender couldn't find a sample to render")
1220   Возвращает false
1223 Вызывает LogBookmark(TEXT("JITR out"), SourceSample.ToSharedRef())
1226 Вызывает JITRProxySample->CopyConfiguration(SourceSample)
1229 Вызывает UE::MediaIOCore::FDisplayedFieldRegistry::Get().PropagateTag(SourceSample.Get(), JITRProxySample.Get())
1232 Вызывает TransferTexture_RenderThread(RHICmdList, SourceSample, JITRProxySample)
1235 Записывает в LastEngineRTFrameThatUpdatedJustInTime значение GFrameCounterRenderThread
1237 Возвращает true
```

<a id="sym-456587"></a>

## FMediaIOCorePlayerBase::CreateTextureSampleConverter

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCorePlayerBase.cpp, строка 1240 · function

```
TSharedPtr<FMediaIOCoreTextureSampleConverter> FMediaIOCorePlayerBase::CreateTextureSampleConverter() const
```

AST · строки 1240–1243

```
1242 Возвращает MakeShared<FMediaIOCoreTextureSampleConverter>()
```

<a id="sym-456588"></a>

## FMediaIOCorePlayerBase::AcquireJITRProxySampleInitialized

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCorePlayerBase.cpp, строка 1245 · function

```
TSharedPtr<FMediaIOCoreTextureSampleBase> FMediaIOCorePlayerBase::AcquireJITRProxySampleInitialized()
```

AST · строки 1245–1281

```
1248 Объявляет — FMediaIOCoreSampleJITRConfigurationArgs Args;
1249 Записывает в Args.Width значение VideoTrackFormat.Dim.X
1250 Записывает в Args.Height значение VideoTrackFormat.Dim.Y
1251 Записывает в Args.Player значение AsShared().ToSharedPtr()
1252 Записывает в Args.Timecode значение FApp::GetTimecode()
1254 Записывает в Args.Time значение CurrentTime
1255 Записывает в Args.EvaluationOffsetInSeconds значение GetEvaluationOffsetInSeconds()
1256 Записывает в Args.Converter значение CreateTextureSampleConverter()
1257 Записывает в Args.FrameRate значение VideoFrameRate
1259 Вызывает check(Args.Converter.IsValid())
1262 Объявляет — TSharedPtr<FMediaIOCoreTextureSampleBase> NewSample = AcquireTextureSample_AnyThread();
1263 Если (!NewSample.IsValid())
1265   Возвращает nullptr
1269 Вызывает Args.Converter->Setup(NewSample)
1272 Объявляет — const bool bInitialized = NewSample->InitializeJITR(Args);
1274 Если (!bInitialized)
1276   Возвращает nullptr
1278 Вызывает NewSample->SetColorConversionSettings(OCIOSettings)
1280 Возвращает NewSample
```

<a id="sym-456589"></a>

## FMediaIOCorePlayerBase::PickSampleToRender_RenderThread

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCorePlayerBase.cpp, строка 1283 · function

```
TSharedPtr<FMediaIOCoreTextureSampleBase> FMediaIOCorePlayerBase::PickSampleToRender_RenderThread(const FFrameInfo & InFrameInformation)
```

AST · строки 1283–1304

```
1285 Выбор ветви — switch (EvaluationType)
1288   Ветка EMediaIOSampleEvaluationType::Latest
1289     Возвращает PickSampleToRenderForLatest_RenderThread(InFrameInformation)
1292   Ветка EMediaIOSampleEvaluationType::PlatformTime
1293     Возвращает PickSampleToRenderForTimeSynchronized_RenderThread(InFrameInformation)
1296   Ветка EMediaIOSampleEvaluationType::Timecode
1297     Возвращает (bFramelock ? PickSampleToRenderFramelocked_RenderThread(InFrameInformation) : PickSampleToRenderForTimeSynchronized_RenderThread(InFrameInformation))
1300   Ветка default
1301     Вызывает checkNoEntry()
1302     Возвращает PickSampleToRenderForLatest_RenderThread(InFrameInformation)
```

<a id="sym-456590"></a>

## FMediaIOCorePlayerBase::PickSampleToRenderForLatest_RenderThread

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCorePlayerBase.cpp, строка 1306 · function

```
TSharedPtr<FMediaIOCoreTextureSampleBase> FMediaIOCorePlayerBase::PickSampleToRenderForLatest_RenderThread(const FFrameInfo & InFrameInformation)
```

AST · строки 1306–1314

```
1308 Объявляет — const TArray<TSharedPtr<IMediaTextureSample>> TextureSamples = Samples->GetVideoSamples();
1311 Возвращает TextureSamples.Num() > 0 ? StaticCastSharedPtr<FMediaIOCoreTextureSampleBase, IMediaTextureSample, ESPMode::ThreadSafe>(TextureSamples[0]) : nullptr
```

<a id="sym-456591"></a>

## FMediaIOCorePlayerBase::PickSampleToRenderForTimeSynchronized_RenderThread

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCorePlayerBase.cpp, строка 1316 · function

```
TSharedPtr<FMediaIOCoreTextureSampleBase> FMediaIOCorePlayerBase::PickSampleToRenderForTimeSynchronized_RenderThread(const FFrameInfo & InFrameInformation)
```

AST · строки 1316–1375

```
1319 Объявляет — FTimespan TargetSampleTimespan;
1323 Если (EvaluationType == EMediaIOSampleEvaluationType::Timecode && InFrameInformation.RequestedTimecode != FTimecode())
1326   Записывает в TargetSampleTimespan значение InFrameInformation.RequestedTimecode.ToTimespan(VideoFrameRate)
1328 Иначе
1331   Записывает в TargetSampleTimespan значение InFrameInformation.SampleTimespan
1335 Объявляет — const FTimespan RequestedOffsetTimespan = FTimespan::FromSeconds(InFrameInformation.EvaluationOffset);
1336 Объявляет — const FTimespan TargetTimespanCorrected = TargetSampleTimespan - RequestedOffsetTimespan;
1339 Объявляет — int32 ClosestIndex = -1;
1340 Объявляет — int64 SmallestInterval(TNumericLimits<int64>::Max());
1343 Объявляет — const TArray<TSharedPtr<IMediaTextureSample>> TextureSamples = Samples->GetVideoSamples();
1344 Если (TextureSamples.Num() == 0)
1346   Возвращает nullptr
1348 Цикл — for (int32 Index = 0; Index < TextureSamples.Num(); ++Index)
1352   Объявляет — const FTimespan TestTimespan = TextureSamples[Index]->GetTime().Time;
1355   Объявляет — const int64 TestInterval = FMath::Abs((TestTimespan - TargetTimespanCorrected).GetTicks());
1359   Если (TestInterval <= SmallestInterval)
1361     Записывает в ClosestIndex значение Index
1362     Записывает в SmallestInterval значение TestInterval
1364   Иначе
1368     Выходит из ближайшего цикла или switch — break;
1372 Вызывает checkSlow(ClosestIndex >= 0 && ClosestIndex < TextureSamples.Num())
1374 Возвращает StaticCastSharedPtr<FMediaIOCoreTextureSampleBase, IMediaTextureSample, ESPMode::ThreadSafe>(TextureSamples[ClosestIndex])
```

<a id="sym-456592"></a>

## FMediaIOCorePlayerBase::PickSampleToRenderFramelocked_RenderThread

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCorePlayerBase.cpp, строка 1377 · function

```
TSharedPtr<FMediaIOCoreTextureSampleBase> FMediaIOCorePlayerBase::PickSampleToRenderFramelocked_RenderThread(const FFrameInfo & InFrameInformation)
```

AST · строки 1377–1407

```
1380 Объявляет — uint32 CurrentLatency = FrameDelay;
1381 Объявляет — TSharedPtr<FMediaIOCoreTextureSampleBase> SampleToReturn;
1382 Объявляет — constexpr double TimeoutSeconds = 1.0;
1383 Объявляет — const double StartTimeSeconds = FPlatformTime::Seconds();
1384 Объявляет — uint64 FrameNumber = GFrameCounterRenderThread + CurrentLatency - 1;
1385 Цикл с условием — while (true)
1387   Объявляет — const TArray<TSharedPtr<IMediaTextureSample>> TextureSamples = Samples->GetVideoSamples();
1388   Цикл — for (int32 Index = 0; Index < TextureSamples.Num(); ++Index)
1390     Записывает в SampleToReturn значение StaticCastSharedPtr<FMediaIOCoreTextureSampleBase>(TextureSamples[Index])
1391     Если (SampleToReturn->GetFrameNumber() == FrameNumber)
1393       Возвращает SampleToReturn
1396   Записывает в SampleToReturn значение nullptr
1397   Вызывает FPlatformProcess::SleepNoStats(0.001f)
1398   Если ((FPlatformTime::Seconds() - StartTimeSeconds) > TimeoutSeconds)
1400     Выходит из ближайшего цикла или switch — break;
1404 Вызывает UE_LOGF(LogMediaIOCore, Warning, "Timeout waiting for frame #%llu to be rendered.", FrameNumber)
1406 Возвращает nullptr
```

<a id="sym-456593"></a>

## FMediaIOCorePlayerBase::TransferTexture_RenderThread

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCorePlayerBase.cpp, строка 1409 · function

```
void FMediaIOCorePlayerBase::TransferTexture_RenderThread(FRHICommandListImmediate & RHICmdList,const TSharedPtr<FMediaIOCoreTextureSampleBase> & Sample,const TSharedPtr<FMediaIOCoreTextureSampleBase> & JITRProxySample)
```

AST · строки 1409–1430

```
1412 Объявляет — const bool bIsSampleAwaitingForGpuTransfer = Sample->IsAwaitingForGPUTransfer();
1413 Если (CanUseGPUTextureTransfer() && bIsSampleAwaitingForGpuTransfer)
1415   Вызывает RHI_BREADCRUMB_EVENT_STAT(RHICmdList, STAT_MediaIOPlayer_JITR_TransferTexture, "JITR_TransferTexture")
1418   Вызывает PreGPUTransferJITR(Sample, JITRProxySample)
1421   Вызывает ExecuteGPUTransfer(JITRProxySample)
1424 Иначе
1428   Вызывает JITRProxySample->SetBuffer(Sample->GetMutableBuffer())
```

<a id="sym-456594"></a>

## FMediaIOCorePlayerBase::GetAnalyticsEventPrefix

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCorePlayerBase.cpp, строка 1433 · function

```
FString FMediaIOCorePlayerBase::GetAnalyticsEventPrefix() const
```

Возвращает результат TEXT с аргументами "MediaFramework.MediaIOCorePlayerBase". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1433–1436

```
1435 Возвращает TEXT("MediaFramework.MediaIOCorePlayerBase")
```

<a id="sym-456595"></a>

## FMediaIOCorePlayerBase::RecordSourceOpenedEvent

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCorePlayerBase.cpp, строка 1438 · function

```
void FMediaIOCorePlayerBase::RecordSourceOpenedEvent() const
```

AST · строки 1438–1449

```
1440 Если (FEngineAnalytics::IsAvailable())
1442   Объявляет — const FString EventName = TEXT("SourceOpened");
1444   Объявляет — TArray<FAnalyticsEventAttribute> EventAttributes;
1445   Вызывает GetAnalyticsEventAttributes(EventName, EventAttributes)
1447   Вызывает FEngineAnalytics::GetProvider().RecordEvent(GetAnalyticsEventPrefix() + EventName, EventAttributes)
```

<a id="sym-456596"></a>

## FMediaIOCorePlayerBase::GetAnalyticsEventAttributes

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCorePlayerBase.cpp, строка 1451 · function

```
void FMediaIOCorePlayerBase::GetAnalyticsEventAttributes(const FString & EventName,TArray<FAnalyticsEventAttribute> & InOutAttributes) const
```

AST · строки 1451–1457

```
1453 Вызывает InOutAttributes.Add(FAnalyticsEventAttribute(TEXT("ResolutionWidth"), FString::Printf(TEXT("%d"), VideoTrackFormat.Dim.X)))
1454 Вызывает InOutAttributes.Add(FAnalyticsEventAttribute(TEXT("ResolutionHeight"), FString::Printf(TEXT("%d"), VideoTrackFormat.Dim.Y)))
1455 Вызывает InOutAttributes.Add(FAnalyticsEventAttribute(TEXT("FrameRate"), *VideoFrameRate.ToPrettyText().ToString()))
1456 Вызывает InOutAttributes.Add(FAnalyticsEventAttribute(TEXT("UsesOCIO"), OCIOSettings.IsValid() && OCIOSettings->IsValid() ? TEXT("Yes") : TEXT("No")))
```

<a id="sym-456597"></a>

## FMediaIOCorePlayerBase::LogBookmark

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCorePlayerBase.cpp, строка 1460 · function

```
void FMediaIOCorePlayerBase::LogBookmark(const FString & Text,const TSharedRef<IMediaTextureSample> & Sample)
```

AST · строки 1460–1478

```
1463 Объявляет — const bool bDetailedInsights = MediaIOCorePlayerDetail::CVarMediaIOJITRInsights.GetValueOnAnyThread();
1464 Если (bDetailedInsights)
1466   Объявляет — const TOptional<FTimecode> Timecode = Sample->GetTimecode();
1467   Если (Timecode.IsSet())
1469     Объявляет — const FFrameNumber FrameNumber = Timecode.GetValue().ToFrameNumber(VideoFrameRate);
1470     Вызывает TRACE_BOOKMARK(TEXT("%s [%d]"), *Text, FrameNumber.Value % 100)
1472   Иначе
1474     Объявляет — const int32 Milliseconds = Sample->GetTime().Time.GetFractionMilli();
1475     Вызывает TRACE_BOOKMARK(TEXT("%s [%d]"), *Text, Milliseconds)
```

<a id="sym-456598"></a>

## FMediaIOCorePlayerBase::FJITRMediaTextureSamples::FetchVideo

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCorePlayerBase.cpp, строка 1480 · function

```
bool FMediaIOCorePlayerBase::FJITRMediaTextureSamples::FetchVideo(TRange<FTimespan> TimeRange,TSharedPtr<IMediaTextureSample> & OutSample)
```

Границы Ctags · строки 1480–1492

```
1482 Если (!ProxySample.IsValid())
1484   Возвращает false
1487 Записывает в OutSample значение ProxySample
1489 Вызывает ProxySample.Reset()
1491 Возвращает true
```

<a id="sym-456599"></a>

## FMediaIOCorePlayerBase::FJITRMediaTextureSamples::PeekVideoSampleTime

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCorePlayerBase.cpp, строка 1494 · function

```
bool FMediaIOCorePlayerBase::FJITRMediaTextureSamples::PeekVideoSampleTime(FMediaTimeStamp & TimeStamp)
```

Каждый обычный вызов этой реализации возвращает false.

Границы Ctags · строки 1494–1497

```
1496 Возвращает false
```

<a id="sym-456600"></a>

## FMediaIOCorePlayerBase::FJITRMediaTextureSamples::FlushSamples

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCorePlayerBase.cpp, строка 1499 · function

```
void FMediaIOCorePlayerBase::FJITRMediaTextureSamples::FlushSamples()
```

Передаёт управление ProxySample.Reset без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 1499–1502

```
1501 Вызывает ProxySample.Reset()
```

<a id="sym-456601"></a>

## FMediaIOCoreSamples::FMediaIOCoreSamples

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCoreSamples.cpp, строка 11 · function

```
FMediaIOCoreSamples::FMediaIOCoreSamples()
```

AST · строки 11–19

```
12 Инициализирует — : VideoSamples("Video") , AudioSamples("Audio") , MetadataSamples("Metadata") , SubtitleSamples("Subtitles") , CaptionSamples("Caption")
17 Пустое тело функции.
```

<a id="sym-456602"></a>

## FMediaIOCoreSamples::CacheSamplesState

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCoreSamples.cpp, строка 21 · function

```
void FMediaIOCoreSamples::CacheSamplesState(FTimespan PlayerTime)
```

AST · строки 21–28

```
23 Вызывает VideoSamples.CacheState(PlayerTime)
24 Вызывает AudioSamples.CacheState(PlayerTime)
25 Вызывает MetadataSamples.CacheState(PlayerTime)
26 Вызывает SubtitleSamples.CacheState(PlayerTime)
27 Вызывает CaptionSamples.CacheState(PlayerTime)
```

<a id="sym-456603"></a>

## FMediaIOCoreSamples::EnableTimedDataChannels

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCoreSamples.cpp, строка 30 · function

```
void FMediaIOCoreSamples::EnableTimedDataChannels(ITimedDataInput * Input,EMediaIOSampleType SampleTypes)
```

AST · строки 30–37

```
32 Вызывает VideoSamples.EnableChannel(Input, EnumHasAnyFlags(SampleTypes, EMediaIOSampleType::Video))
33 Вызывает AudioSamples.EnableChannel(Input, EnumHasAnyFlags(SampleTypes, EMediaIOSampleType::Audio))
34 Вызывает MetadataSamples.EnableChannel(Input, EnumHasAnyFlags(SampleTypes, EMediaIOSampleType::Metadata))
35 Вызывает SubtitleSamples.EnableChannel(Input, EnumHasAnyFlags(SampleTypes, EMediaIOSampleType::Subtitles))
36 Вызывает CaptionSamples.EnableChannel(Input, EnumHasAnyFlags(SampleTypes, EMediaIOSampleType::Caption))
```

<a id="sym-456604"></a>

## FMediaIOCoreSamples::InitializeVideoBuffer

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCoreSamples.cpp, строка 39 · function

```
void FMediaIOCoreSamples::InitializeVideoBuffer(const FMediaIOSamplingSettings & InSettings)
```

Передаёт управление VideoSamples.UpdateSettings с аргументами InSettings. Сам вызов записан как отдельная инструкция.

AST · строки 39–42

```
41 Вызывает VideoSamples.UpdateSettings(InSettings)
```

<a id="sym-456605"></a>

## FMediaIOCoreSamples::InitializeAudioBuffer

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCoreSamples.cpp, строка 44 · function

```
void FMediaIOCoreSamples::InitializeAudioBuffer(const FMediaIOSamplingSettings & InSettings)
```

Передаёт управление AudioSamples.UpdateSettings с аргументами InSettings. Сам вызов записан как отдельная инструкция.

AST · строки 44–47

```
46 Вызывает AudioSamples.UpdateSettings(InSettings)
```

<a id="sym-456606"></a>

## FMediaIOCoreSamples::InitializeMetadataBuffer

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCoreSamples.cpp, строка 49 · function

```
void FMediaIOCoreSamples::InitializeMetadataBuffer(const FMediaIOSamplingSettings & InSettings)
```

Передаёт управление MetadataSamples.UpdateSettings с аргументами InSettings. Сам вызов записан как отдельная инструкция.

AST · строки 49–52

```
51 Вызывает MetadataSamples.UpdateSettings(InSettings)
```

<a id="sym-456607"></a>

## FMediaIOCoreSamples::InitializeSubtitlesBuffer

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCoreSamples.cpp, строка 54 · function

```
void FMediaIOCoreSamples::InitializeSubtitlesBuffer(const FMediaIOSamplingSettings & InSettings)
```

Передаёт управление SubtitleSamples.UpdateSettings с аргументами InSettings. Сам вызов записан как отдельная инструкция.

AST · строки 54–57

```
56 Вызывает SubtitleSamples.UpdateSettings(InSettings)
```

<a id="sym-456608"></a>

## FMediaIOCoreSamples::InitializeCaptionBuffer

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCoreSamples.cpp, строка 59 · function

```
void FMediaIOCoreSamples::InitializeCaptionBuffer(const FMediaIOSamplingSettings & InSettings)
```

Передаёт управление CaptionSamples.UpdateSettings с аргументами InSettings. Сам вызов записан как отдельная инструкция.

AST · строки 59–62

```
61 Вызывает CaptionSamples.UpdateSettings(InSettings)
```

<a id="sym-456609"></a>

## FMediaIOCoreSamples::FetchAudio

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCoreSamples.cpp, строка 68 · function

```
bool FMediaIOCoreSamples::FetchAudio(TRange<FTimespan> TimeRange,TSharedPtr<IMediaAudioSample,ESPMode::ThreadSafe> & OutSample)
```

Возвращает результат AudioSamples.FetchSample с аргументами TimeRange, OutSample. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–71

```
70 Возвращает AudioSamples.FetchSample(TimeRange, OutSample)
```

<a id="sym-456610"></a>

## FMediaIOCoreSamples::FetchCaption

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCoreSamples.cpp, строка 74 · function

```
bool FMediaIOCoreSamples::FetchCaption(TRange<FTimespan> TimeRange,TSharedPtr<IMediaOverlaySample,ESPMode::ThreadSafe> & OutSample)
```

Возвращает результат CaptionSamples.FetchSample с аргументами TimeRange, OutSample. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–77

```
76 Возвращает CaptionSamples.FetchSample(TimeRange, OutSample)
```

<a id="sym-456611"></a>

## FMediaIOCoreSamples::FetchMetadata

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCoreSamples.cpp, строка 80 · function

```
bool FMediaIOCoreSamples::FetchMetadata(TRange<FTimespan> TimeRange,TSharedPtr<IMediaBinarySample,ESPMode::ThreadSafe> & OutSample)
```

Возвращает результат MetadataSamples.FetchSample с аргументами TimeRange, OutSample. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–83

```
82 Возвращает MetadataSamples.FetchSample(TimeRange, OutSample)
```

<a id="sym-456612"></a>

## FMediaIOCoreSamples::FetchSubtitle

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCoreSamples.cpp, строка 86 · function

```
bool FMediaIOCoreSamples::FetchSubtitle(TRange<FTimespan> TimeRange,TSharedPtr<IMediaOverlaySample,ESPMode::ThreadSafe> & OutSample)
```

Возвращает результат SubtitleSamples.FetchSample с аргументами TimeRange, OutSample. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–89

```
88 Возвращает SubtitleSamples.FetchSample(TimeRange, OutSample)
```

<a id="sym-456613"></a>

## FMediaIOCoreSamples::FetchVideo

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCoreSamples.cpp, строка 92 · function

```
bool FMediaIOCoreSamples::FetchVideo(TRange<FTimespan> TimeRange,TSharedPtr<IMediaTextureSample,ESPMode::ThreadSafe> & OutSample)
```

Возвращает результат VideoSamples.FetchSample с аргументами TimeRange, OutSample. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–95

```
94 Возвращает VideoSamples.FetchSample(TimeRange, OutSample)
```

<a id="sym-456614"></a>

## FMediaIOCoreSamples::FlushSamples

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCoreSamples.cpp, строка 98 · function

```
void FMediaIOCoreSamples::FlushSamples()
```

AST · строки 98–105

```
100 Вызывает AudioSamples.FlushSamples()
101 Вызывает CaptionSamples.FlushSamples()
102 Вызывает MetadataSamples.FlushSamples()
103 Вызывает SubtitleSamples.FlushSamples()
104 Вызывает VideoSamples.FlushSamples()
```

<a id="sym-456615"></a>

## FMediaIOCoreSamples::PeekVideoSampleTime

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCoreSamples.cpp, строка 107 · function

```
bool FMediaIOCoreSamples::PeekVideoSampleTime(FMediaTimeStamp & TimeStamp)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 107–111

```
110 Возвращает false
```

<a id="sym-456616"></a>

## FMediaIOCoreSamples::SetSampleBufferSize

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Player/MediaIOCoreSamples.cpp, строка 113 · function

```
void FMediaIOCoreSamples::SetSampleBufferSize(int32 BufferSize)
```

AST · строки 113–120

```
115 Вызывает AudioSamples.SetDataBufferSize(BufferSize)
116 Вызывает CaptionSamples.SetDataBufferSize(BufferSize)
117 Вызывает MetadataSamples.SetDataBufferSize(BufferSize)
118 Вызывает SubtitleSamples.SetDataBufferSize(BufferSize)
119 Вызывает VideoSamples.SetDataBufferSize(BufferSize)
```

<a id="sym-456617"></a>

## URenderTargetMediaCapture::OnRHIResourceCaptured_RenderingThread

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/RenderTargetMediaCapture.cpp, строка 16 · function

```
void URenderTargetMediaCapture::OnRHIResourceCaptured_RenderingThread(FRHICommandListImmediate & RHICmdList,const FCaptureBaseData & InBaseData,TSharedPtr<FMediaCaptureUserData,ESPMode::ThreadSafe> InUserData,FTextureRHIRef InTexture)
```

AST · строки 16–47

```
24 Объявляет — FScopeLock ScopeLock(&RenderTargetCriticalSection);
26 Если (!RenderTarget || !RenderTarget->GetRenderTargetResource())
28   Завершает вызов без значения
31 Объявляет — const FTextureRHIRef RenderTargetRHIRef = RenderTarget->GetRenderTargetResource()->GetRenderTargetTexture();
33 Если (!RenderTargetRHIRef.IsValid())
35   Завершает вызов без значения
40 Вызывает RHICmdList.CopyTexture( InTexture, RenderTargetRHIRef, FRHICopyTextureInfo() )
46 Вызывает RenderTarget->GetRenderTargetResource()->FlushDeferredResourceUpdate(RHICmdList)
```

<a id="sym-456618"></a>

## URenderTargetMediaCapture::InitializeCapture

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/RenderTargetMediaCapture.cpp, строка 49 · function

```
bool URenderTargetMediaCapture::InitializeCapture()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 49–52

```
51 Возвращает true
```

<a id="sym-456619"></a>

## URenderTargetMediaCapture::PostInitializeCaptureViewport

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/RenderTargetMediaCapture.cpp, строка 54 · function

```
bool URenderTargetMediaCapture::PostInitializeCaptureViewport(TSharedPtr<FSceneViewport> & InSceneViewport)
```

AST · строки 54–66

```
56 Объявляет — const FTextureRHIRef& BackBuffer = InSceneViewport->GetRenderTargetTexture();
58 Если (!BackBuffer.IsValid())
60   Вызывает UE_LOGF(LogMediaIOCore, Error, "RenderTargetMediaCapture: Scene viewport had no backbuffer.")
61   Возвращает false
64 Объявляет — const FRHITextureDesc& Desc = BackBuffer->GetDesc();
65 Возвращает StartNewCapture(Desc.Extent, Desc.Format)
```

<a id="sym-456620"></a>

## URenderTargetMediaCapture::PostInitializeCaptureRenderTarget

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/RenderTargetMediaCapture.cpp, строка 68 · function

```
bool URenderTargetMediaCapture::PostInitializeCaptureRenderTarget(UTextureRenderTarget2D * InRenderTarget)
```

AST · строки 68–71

```
70 Возвращает StartNewCapture(FIntPoint(InRenderTarget->SizeX, InRenderTarget->SizeY), InRenderTarget->GetFormat())
```

<a id="sym-456621"></a>

## URenderTargetMediaCapture::PostInitializeCaptureRHIResource

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/RenderTargetMediaCapture.cpp, строка 73 · function

```
bool URenderTargetMediaCapture::PostInitializeCaptureRHIResource(const FRHICaptureResourceDescription & InResourceDescription)
```

Возвращает результат StartNewCapture с аргументами InResourceDescription.ResourceSize, InResourceDescription.PixelFormat. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–76

```
75 Возвращает StartNewCapture(InResourceDescription.ResourceSize, InResourceDescription.PixelFormat)
```

<a id="sym-456622"></a>

## URenderTargetMediaCapture::PostInitializeCaptureMediaTexture

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/RenderTargetMediaCapture.cpp, строка 78 · function

```
bool URenderTargetMediaCapture::PostInitializeCaptureMediaTexture(UMediaTexture * InMediaTexture)
```

AST · строки 78–81

```
80 Возвращает StartNewCapture(FIntPoint(InMediaTexture->GetWidth(), InMediaTexture->GetHeight()), EPixelFormat::PF_B8G8R8A8)
```

<a id="sym-456623"></a>

## URenderTargetMediaCapture::StopCaptureImpl

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/RenderTargetMediaCapture.cpp, строка 83 · function

```
void URenderTargetMediaCapture::StopCaptureImpl(bool)
```

AST · строки 83–86

```
85 Вызывает TRACE_BOOKMARK(TEXT("RenderTargetMediaCapture::StopCapture"))
```

<a id="sym-456624"></a>

## URenderTargetMediaCapture::StartNewCapture

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/RenderTargetMediaCapture.cpp, строка 88 · function

```
bool URenderTargetMediaCapture::StartNewCapture(const FIntPoint & InSourceTargetSize,EPixelFormat InSourceTargetFormat)
```

AST · строки 88–121

```
90 Вызывает TRACE_BOOKMARK(TEXT("RenderTargetMediaCapture::StartNewCapture"))
92 Записывает в RenderTarget значение nullptr
94 Объявляет — const URenderTargetMediaOutput* RenderTargetMediaOutput = CastChecked<URenderTargetMediaOutput>(MediaOutput);
96 Если (RenderTargetMediaOutput)
98   Объявляет — FScopeLock ScopeLock(&RenderTargetCriticalSection);
100   Записывает в RenderTarget значение RenderTargetMediaOutput->RenderTarget.LoadSynchronous()
102   Если (RenderTarget)
104     Вызывает SetState(EMediaCaptureState::Capturing)
105     Возвращает true
107   Иначе
109     Вызывает UE_LOGF(LogMediaIOCore, Error, "RenderTargetMediaCapture: Missing render target object: '%ls'.", *RenderTargetMediaOutput->RenderTarget.ToString())
112 Иначе
114   Вызывает UE_LOGF(LogMediaIOCore, Error, "RenderTargetMediaCapture: Media Output not found or of unexpected type.")
118 Вызывает SetState(EMediaCaptureState::Error)
120 Возвращает false
```

<a id="sym-456625"></a>

## URenderTargetMediaCapture::ShouldCaptureRHIResource

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/RenderTargetMediaCapture.h, строка 18 · function

```
bool URenderTargetMediaCapture::ShouldCaptureRHIResource() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 18–21

```
20 Возвращает true
```

<a id="sym-456626"></a>

## URenderTargetMediaCapture::OnRHIResourceCaptured_RenderingThread

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/RenderTargetMediaCapture.h, строка 23 · prototype

```
void URenderTargetMediaCapture::OnRHIResourceCaptured_RenderingThread(FRHICommandListImmediate & RHICmdList,const FCaptureBaseData & InBaseData,TSharedPtr<FMediaCaptureUserData,ESPMode::ThreadSafe> InUserData,FTextureRHIRef InTexture)
```

[Разбор связанной реализации](symbols-0457.md#sym-456617)

<a id="sym-456627"></a>

## URenderTargetMediaCapture::InitializeCapture

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/RenderTargetMediaCapture.h, строка 31 · prototype

```
bool URenderTargetMediaCapture::InitializeCapture()
```

[Разбор связанной реализации](symbols-0457.md#sym-456618)

<a id="sym-456628"></a>

## URenderTargetMediaCapture::PostInitializeCaptureViewport

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/RenderTargetMediaCapture.h, строка 32 · prototype

```
bool URenderTargetMediaCapture::PostInitializeCaptureViewport(TSharedPtr<FSceneViewport> & InSceneViewport)
```

[Разбор связанной реализации](symbols-0457.md#sym-456619)

<a id="sym-456629"></a>

## URenderTargetMediaCapture::PostInitializeCaptureRenderTarget

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/RenderTargetMediaCapture.h, строка 33 · prototype

```
bool URenderTargetMediaCapture::PostInitializeCaptureRenderTarget(UTextureRenderTarget2D * InRenderTarget)
```

[Разбор связанной реализации](symbols-0457.md#sym-456620)

<a id="sym-456630"></a>

## URenderTargetMediaCapture::PostInitializeCaptureRHIResource

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/RenderTargetMediaCapture.h, строка 34 · prototype

```
bool URenderTargetMediaCapture::PostInitializeCaptureRHIResource(const FRHICaptureResourceDescription & InResourceDescription)
```

[Разбор связанной реализации](symbols-0457.md#sym-456621)

<a id="sym-456631"></a>

## URenderTargetMediaCapture::PostInitializeCaptureMediaTexture

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/RenderTargetMediaCapture.h, строка 35 · prototype

```
bool URenderTargetMediaCapture::PostInitializeCaptureMediaTexture(UMediaTexture * InMediaTexture)
```

[Разбор связанной реализации](symbols-0457.md#sym-456622)

<a id="sym-456632"></a>

## URenderTargetMediaCapture::StopCaptureImpl

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/RenderTargetMediaCapture.h, строка 36 · prototype

```
void URenderTargetMediaCapture::StopCaptureImpl(bool bAllowPendingFrameToBeProcess)
```

[Разбор связанной реализации](symbols-0457.md#sym-456623)

<a id="sym-456633"></a>

## URenderTargetMediaCapture::StartNewCapture

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/RenderTargetMediaCapture.h, строка 42 · prototype

```
bool URenderTargetMediaCapture::StartNewCapture(const FIntPoint & InSourceTargetSize,EPixelFormat InSourceTargetFormat)
```

[Разбор связанной реализации](symbols-0457.md#sym-456624)

<a id="sym-456634"></a>

## URenderTargetMediaOutput::Validate

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/RenderTargetMediaOutput.cpp, строка 11 · function

```
bool URenderTargetMediaOutput::Validate(FString & OutFailureReason) const
```

AST · строки 11–27

```
13 Если (!Super::Validate(OutFailureReason))
15   Возвращает false
18 Объявляет — const UTextureRenderTarget2D* LoadedRenderTarget = RenderTarget.LoadSynchronous();
20 Если (!LoadedRenderTarget)
22   Записывает в OutFailureReason значение FString::Printf(TEXT("Missing render target object: '%s'."), *RenderTarget.ToString())
23   Возвращает false
26 Возвращает true
```

<a id="sym-456635"></a>

## URenderTargetMediaOutput::GetRequestedSize

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/RenderTargetMediaOutput.cpp, строка 29 · function

```
FIntPoint URenderTargetMediaOutput::GetRequestedSize() const
```

AST · строки 29–37

```
31 Если (const UTextureRenderTarget2D* LoadedRenderTarget = RenderTarget.LoadSynchronous())
33   Возвращает FIntPoint(LoadedRenderTarget->SizeX, LoadedRenderTarget->SizeY)
36 Возвращает RequestCaptureSourceSize
```

<a id="sym-456636"></a>

## URenderTargetMediaOutput::GetRequestedPixelFormat

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/RenderTargetMediaOutput.cpp, строка 40 · function

```
EPixelFormat URenderTargetMediaOutput::GetRequestedPixelFormat() const
```

AST · строки 40–48

```
42 Если (const UTextureRenderTarget2D* LoadedRenderTarget = RenderTarget.LoadSynchronous())
44   Возвращает LoadedRenderTarget->GetFormat()
47 Возвращает EPixelFormat::PF_Unknown
```

<a id="sym-456637"></a>

## URenderTargetMediaOutput::GetConversionOperation

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/RenderTargetMediaOutput.cpp, строка 50 · function

```
EMediaCaptureConversionOperation URenderTargetMediaOutput::GetConversionOperation(EMediaCaptureSourceType) const
```

AST · строки 50–58

```
52 Если (bInvertAlpha)
54   Возвращает EMediaCaptureConversionOperation::INVERT_ALPHA
57 Возвращает EMediaCaptureConversionOperation::NONE
```

<a id="sym-456638"></a>

## URenderTargetMediaOutput::CreateMediaCaptureImpl

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/RenderTargetMediaOutput.cpp, строка 60 · function

```
UMediaCapture * URenderTargetMediaOutput::CreateMediaCaptureImpl()
```

AST · строки 60–71

```
62 Объявляет — UMediaCapture* Result = NewObject<URenderTargetMediaCapture>();
64 Если (Result)
66   Вызывает UE_LOGF(LogMediaIOCore, Log, "Created Render Target Media Capture")
67   Вызывает Result->SetMediaOutput(this)
70 Возвращает Result
```

<a id="sym-456639"></a>

## URenderTargetMediaOutput::Validate

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/RenderTargetMediaOutput.h, строка 34 · prototype

```
bool URenderTargetMediaOutput::Validate(FString & FailureReason) const
```

[Разбор связанной реализации](symbols-0457.md#sym-456634)

<a id="sym-456640"></a>

## URenderTargetMediaOutput::GetRequestedSize

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/RenderTargetMediaOutput.h, строка 35 · prototype

```
FIntPoint URenderTargetMediaOutput::GetRequestedSize() const
```

[Разбор связанной реализации](symbols-0457.md#sym-456635)

<a id="sym-456641"></a>

## URenderTargetMediaOutput::GetRequestedPixelFormat

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/RenderTargetMediaOutput.h, строка 36 · prototype

```
EPixelFormat URenderTargetMediaOutput::GetRequestedPixelFormat() const
```

[Разбор связанной реализации](symbols-0457.md#sym-456636)

<a id="sym-456642"></a>

## URenderTargetMediaOutput::GetConversionOperation

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/RenderTargetMediaOutput.h, строка 37 · prototype

```
EMediaCaptureConversionOperation URenderTargetMediaOutput::GetConversionOperation(EMediaCaptureSourceType InSourceType) const
```

[Разбор связанной реализации](symbols-0457.md#sym-456637)

<a id="sym-456643"></a>

## URenderTargetMediaOutput::CreateMediaCaptureImpl

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/RenderTargetMediaOutput.h, строка 41 · prototype

```
UMediaCapture * URenderTargetMediaOutput::CreateMediaCaptureImpl()
```

[Разбор связанной реализации](symbols-0457.md#sym-456638)

<a id="sym-456644"></a>

## FMediaIOCoreAudioSampleBase::FMediaIOCoreAudioSampleBase

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Shared/MediaIOCoreAudioSampleBase.cpp, строка 6 · function

```
FMediaIOCoreAudioSampleBase::FMediaIOCoreAudioSampleBase()
```

AST · строки 6–11

```
7 Инициализирует — : Channels(0) , Duration(0) , SampleRate(0) , Time(FTimespan::MinValue())
11 Пустое тело функции.
```

<a id="sym-456645"></a>

## FMediaIOCoreAudioSampleBase::Initialize

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Shared/MediaIOCoreAudioSampleBase.cpp, строка 14 · function

```
bool FMediaIOCoreAudioSampleBase::Initialize(const int32 * InAudioBuffer,uint32 InBufferSize,uint32 InNumberOfChannels,uint32 InSampleRate,FTimespan InTime,const TOptional<FTimecode> & InTimecode)
```

AST · строки 14–24

```
16 Вызывает FreeSample()
18 Если (!SetProperties(InBufferSize, InNumberOfChannels, InSampleRate, InTime, InTimecode))
20   Возвращает false
23 Возвращает SetBuffer(InAudioBuffer, InBufferSize)
```

<a id="sym-456646"></a>

## FMediaIOCoreAudioSampleBase::Initialize

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Shared/MediaIOCoreAudioSampleBase.cpp, строка 27 · function

```
bool FMediaIOCoreAudioSampleBase::Initialize(TArray<int32> InAudioBuffer,uint32 InNumberOfChannels,uint32 InSampleRate,FTimespan InTime,const TOptional<FTimecode> & InTimecode)
```

AST · строки 27–37

```
29 Вызывает FreeSample()
31 Если (!SetProperties(InAudioBuffer.Num(), InNumberOfChannels, InSampleRate, InTime, InTimecode))
33   Возвращает false
36 Возвращает SetBuffer(MoveTemp(InAudioBuffer))
```

<a id="sym-456647"></a>

## FMediaIOCoreAudioSampleBase::SetBuffer

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Shared/MediaIOCoreAudioSampleBase.cpp, строка 40 · function

```
bool FMediaIOCoreAudioSampleBase::SetBuffer(const int32 * InAudioBuffer,uint32 InBufferSize)
```

AST · строки 40–51

```
42 Если (InAudioBuffer == nullptr)
44   Возвращает false
47 Вызывает Buffer.Reset(InBufferSize)
48 Вызывает Buffer.Append(InAudioBuffer, InBufferSize)
50 Возвращает true
```

<a id="sym-456648"></a>

## FMediaIOCoreAudioSampleBase::SetBuffer

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Shared/MediaIOCoreAudioSampleBase.cpp, строка 54 · function

```
bool FMediaIOCoreAudioSampleBase::SetBuffer(TArray<int32> InAudioBuffer)
```

AST · строки 54–64

```
56 Если (InAudioBuffer.Num() == 0)
58   Возвращает false
61 Записывает в Buffer значение MoveTemp(InAudioBuffer)
63 Возвращает true
```

<a id="sym-456649"></a>

## FMediaIOCoreAudioSampleBase::SetProperties

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Shared/MediaIOCoreAudioSampleBase.cpp, строка 66 · function

```
bool FMediaIOCoreAudioSampleBase::SetProperties(uint32 InBufferSize,uint32 InNumberOfChannels,uint32 InSampleRate,FTimespan InTime,const TOptional<FTimecode> & InTimecode)
```

AST · строки 66–82

```
68 Если (InNumberOfChannels * InSampleRate <= 0)
70   Возвращает false
73 Записывает в Time значение InTime
74 Записывает в Timecode значение InTimecode
75 Записывает в Channels значение InNumberOfChannels
76 Записывает в SampleRate значение InSampleRate
77 Записывает в Duration значение (InBufferSize * ETimespan::TicksPerSecond) / (Channels * SampleRate)
79 Вызывает Buffer.SetNum(InBufferSize, EAllowShrinking::No)
81 Возвращает true
```

<a id="sym-456650"></a>

## FMediaIOCoreAudioSampleBase::RequestBuffer

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Shared/MediaIOCoreAudioSampleBase.cpp, строка 85 · function

```
void * FMediaIOCoreAudioSampleBase::RequestBuffer(uint32 InBufferSize)
```

AST · строки 85–90

```
87 Вызывает FreeSample()
88 Вызывает Buffer.SetNumUninitialized(InBufferSize)
89 Возвращает Buffer.GetData()
```

<a id="sym-456651"></a>

## FMediaIOCoreBinarySampleBase::FMediaIOCoreBinarySampleBase

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Shared/MediaIOCoreBinarySampleBase.cpp, строка 6 · function

```
FMediaIOCoreBinarySampleBase::FMediaIOCoreBinarySampleBase()
```

AST · строки 6–8

```
7 Инициализирует — : Time(FTimespan::Zero())
8 Пустое тело функции.
```

<a id="sym-456652"></a>

## FMediaIOCoreBinarySampleBase::Initialize

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Shared/MediaIOCoreBinarySampleBase.cpp, строка 11 · function

```
bool FMediaIOCoreBinarySampleBase::Initialize(const uint8 * InBinaryBuffer,uint32 InBufferSize,FTimespan InTime,const FFrameRate & InFrameRate,const TOptional<FTimecode> & InTimecode)
```

AST · строки 11–21

```
13 Вызывает FreeSample()
15 Если (!SetProperties(InTime, InFrameRate, InTimecode))
17   Возвращает false
20 Возвращает SetBuffer(InBinaryBuffer, InBufferSize)
```

<a id="sym-456653"></a>

## FMediaIOCoreBinarySampleBase::Initialize

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Shared/MediaIOCoreBinarySampleBase.cpp, строка 24 · function

```
bool FMediaIOCoreBinarySampleBase::Initialize(TArray<uint8> InBinaryBuffer,FTimespan InTime,const FFrameRate & InFrameRate,const TOptional<FTimecode> & InTimecode)
```

AST · строки 24–34

```
26 Вызывает FreeSample()
28 Если (!SetProperties(InTime, InFrameRate, InTimecode))
30   Возвращает false
33 Возвращает SetBuffer(InBinaryBuffer)
```

<a id="sym-456654"></a>

## FMediaIOCoreBinarySampleBase::SetBuffer

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Shared/MediaIOCoreBinarySampleBase.cpp, строка 37 · function

```
bool FMediaIOCoreBinarySampleBase::SetBuffer(const uint8 * InBinaryBuffer,uint32 InBufferSize)
```

AST · строки 37–48

```
39 Если (InBinaryBuffer == nullptr)
41   Возвращает false
44 Вызывает Buffer.Reset(InBufferSize)
45 Вызывает Buffer.Append(InBinaryBuffer, InBufferSize)
47 Возвращает true
```

<a id="sym-456655"></a>

## FMediaIOCoreBinarySampleBase::SetBuffer

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Shared/MediaIOCoreBinarySampleBase.cpp, строка 51 · function

```
bool FMediaIOCoreBinarySampleBase::SetBuffer(TArray<uint8> InBinaryBuffer)
```

AST · строки 51–61

```
53 Если (InBinaryBuffer.Num() == 0)
55   Возвращает false
58 Записывает в Buffer значение MoveTemp(InBinaryBuffer)
60 Возвращает true
```

<a id="sym-456656"></a>

## FMediaIOCoreBinarySampleBase::SetProperties

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Shared/MediaIOCoreBinarySampleBase.cpp, строка 64 · function

```
bool FMediaIOCoreBinarySampleBase::SetProperties(FTimespan InTime,const FFrameRate & InFrameRate,const TOptional<FTimecode> & InTimecode)
```

AST · строки 64–70

```
66 Записывает в Time значение InTime
67 Записывает в Duration значение FTimespan(ETimespan::TicksPerSecond * InFrameRate.AsInterval())
68 Записывает в Timecode значение InTimecode
69 Возвращает true
```

<a id="sym-456657"></a>

## FMediaIOCoreBinarySampleBase::RequestBuffer

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Shared/MediaIOCoreBinarySampleBase.cpp, строка 73 · function

```
void * FMediaIOCoreBinarySampleBase::RequestBuffer(uint32 InBufferSize)
```

AST · строки 73–78

```
75 Вызывает FreeSample()
76 Вызывает Buffer.SetNumUninitialized(InBufferSize)
77 Возвращает Buffer.GetData()
```

<a id="sym-456658"></a>

## FMediaIOCoreEncodeTime::FMediaIOCoreEncodeTime

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Shared/MediaIOCoreEncodeTime.cpp, строка 5 · function

```
FMediaIOCoreEncodeTime::FMediaIOCoreEncodeTime(EMediaIOCoreEncodePixelFormat InFormat,void * InBuffer,uint32 InPitch,uint32 InWidth,uint32 InHeight,uint32 XOffset,uint32 YOffset)
```

AST · строки 5–39

```
6 Инициализирует — : Format(InFormat) , Buffer(InBuffer) , Pitch(InPitch) , Width(InWidth) , Height(InHeight) , XPixelOffset(XOffset) , YPixelOffset(YOffset)
14 Вызывает check(Buffer)
16 Если (Format == EMediaIOCoreEncodePixelFormat::A2B10G10R10)
19   Записывает в ColorBlack значение 0xC0000000
20   Записывает в ColorWhite значение 0xFFFFFFFF
22 Иначе
22   Если (Format == EMediaIOCoreEncodePixelFormat::CharUYVY)
26   Иначе
26     Если (Format == EMediaIOCoreEncodePixelFormat::CharBGRA)
28       Записывает в ColorBlack значение FColor::Black.ToPackedARGB()
29       Записывает в ColorWhite значение FColor::White.ToPackedARGB()
31     Иначе
31       Если (Format == EMediaIOCoreEncodePixelFormat::YUVv210)
35       Иначе
37         Вызывает check(false)
```

<a id="sym-456659"></a>

## FMediaIOCoreEncodeTime::SetPixelScaled

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Shared/MediaIOCoreEncodeTime.cpp, строка 61 · function

```
void FMediaIOCoreEncodeTime::SetPixelScaled(uint32 InX,uint32 InY,bool InSet,uint32 InScale) const
```

AST · строки 61–70

```
63 Цикл — for (uint32 ScaleY = 0; ScaleY < InScale; ScaleY++)
65   Цикл — for (uint32 ScaleX = 0; ScaleX < InScale; ScaleX++)
67     Вызывает SetPixel((InX+XPixelOffset) * InScale + ScaleX, (InY+YPixelOffset) * InScale + ScaleY, InSet)
```

<a id="sym-456660"></a>

## FMediaIOCoreEncodeTime::SetPixel

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Shared/MediaIOCoreEncodeTime.cpp, строка 72 · function

```
void FMediaIOCoreEncodeTime::SetPixel(uint32 InX,uint32 InY,bool InSet) const
```

AST · строки 72–156

```
74 Если ((InX >= Width) || (InY >= Height))
76   Завершает вызов без значения
79 Если (Format == EMediaIOCoreEncodePixelFormat::YUVv210)
82   Объявляет — uint32 Block = InX / 6;
83   Объявляет — uint32 Pixel = InX % 6;
84   Объявляет — const uint32 YBlockIndex[6] = { 0, 1, 1, 2, 3, 3 };
85   Объявляет — const uint32 YBlockOffset[6] = { 10, 0, 20, 10, 0, 20 };
86   Объявляет — const uint32 UBlockIndex[6] = { 0, 0, 1, 1, 2, 2 };
87   Объявляет — const uint32 UBlockOffset[6] = { 0, 0, 10, 10, 20, 20 };
88   Объявляет — const uint32 VBlockIndex[6] = { 0, 0, 2, 2, 3, 3 };
89   Объявляет — const uint32 VBlockOffset[6] = { 20, 20, 0, 0, 10, 10 };
91   Объявляет — uint32* BlockPointer = (reinterpret_cast<uint32*>((reinterpret_cast<char*>(Buffer) + (Pitch * InY)) + Block * 16));
92   Если (InSet)
95     Обновляет BlockPointer[YBlockIndex[Pixel]] операцией |= с 0x3ff << YBlockOffset[Pixel]
97   Иначе
100     Обновляет BlockPointer[YBlockIndex[Pixel]] операцией &= с (~(0x3ff << YBlockOffset[Pixel]))
104   Обновляет BlockPointer[UBlockIndex[Pixel]] операцией &= с (~(0x3ff << UBlockOffset[Pixel]))
105   Обновляет BlockPointer[UBlockIndex[Pixel]] операцией |= с 0x1ff << UBlockOffset[Pixel]
106   Обновляет BlockPointer[VBlockIndex[Pixel]] операцией &= с (~(0x3ff << VBlockOffset[Pixel]))
107   Обновляет BlockPointer[VBlockIndex[Pixel]] операцией |= с 0x1ff << VBlockOffset[Pixel]
110 Иначе
110   Если (Format == EMediaIOCoreEncodePixelFormat::CharUYVY)
112     Объявляет — uint32 Block = InX / 2;
113     Объявляет — uint32 Pixel = InX % 2;
114     Объявляет — uint32* BlockPointer = (reinterpret_cast<uint32*>((reinterpret_cast<char*>(Buffer) + (Pitch * InY)) + Block * 4));
116     Если (InSet)
119       Если (Pixel == 0)
121         Обновляет BlockPointer[0] операцией |= с 0xff000000
123       Иначе
125         Обновляет BlockPointer[0] операцией |= с 0x0000ff00
128     Иначе
131       Если (Pixel == 0)
133         Обновляет BlockPointer[0] операцией &= с ~0xff000000
135       Иначе
137         Обновляет BlockPointer[0] операцией &= с ~0x0000ff00
142     Обновляет BlockPointer[0] операцией &= с 0xff00ff00
143     Обновляет BlockPointer[0] операцией |= с 0x00800080
145   Иначе
147     Если (InSet)
149       Записывает в At(InX, InY) значение ColorWhite
151     Иначе
153       Записывает в At(InX, InY) значение ColorBlack
```

<a id="sym-456661"></a>

## FMediaIOCoreEncodeTime::DrawChar

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Shared/MediaIOCoreEncodeTime.cpp, строка 159 · function

```
void FMediaIOCoreEncodeTime::DrawChar(uint32 InX,uint32 InChar) const
```

AST · строки 159–180

```
161 Если (InChar >= MaxCharacter)
163   Завершает вызов без значения
166 Цикл — for (int y = 0; y < MaxCharacter; y++)
168   Цикл — for (int x = 0; x < 8; x++)
170     Если (Font[InChar][y] & (1 << x))
172       Вызывает SetPixelScaled(InX * 8 + x, y, true, 4)
174     Иначе
176       Вызывает SetPixelScaled(InX * 8 + x, y, false, 4)
```

<a id="sym-456662"></a>

## FMediaIOCoreEncodeTime::DrawTime

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Shared/MediaIOCoreEncodeTime.cpp, строка 183 · function

```
void FMediaIOCoreEncodeTime::DrawTime(uint32 InX,uint32 InTime) const
```

AST · строки 183–190

```
185 Объявляет — uint32 Hi = (InTime / 10) % 10;
186 Объявляет — uint32 Lo = InTime % 10;
188 Вызывает DrawChar(InX, Hi)
189 Вызывает DrawChar(InX + 1, Lo)
```

<a id="sym-456663"></a>

## FMediaIOCoreEncodeTime::Render

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Shared/MediaIOCoreEncodeTime.cpp, строка 193 · function

```
void FMediaIOCoreEncodeTime::Render(uint32 InHours,uint32 InMinutes,uint32 InSeconds,uint32 InFrames) const
```

AST · строки 193–203

```
195 Объявляет — const uint32 ColonCharacterIndex = 10;
196 Вызывает DrawTime(0, InHours)
197 Вызывает DrawChar(2, ColonCharacterIndex)
198 Вызывает DrawTime(3, InMinutes)
199 Вызывает DrawChar(5, ColonCharacterIndex)
200 Вызывает DrawTime(6, InSeconds)
201 Вызывает DrawChar(8, ColonCharacterIndex)
202 Вызывает DrawTime(9, InFrames)
```

<a id="sym-456664"></a>

## DECLARE_GPU_STAT

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Shared/MediaIOCoreTextureSampleBase.cpp, строка 18 · prototype

```
DECLARE_GPU_STAT(MediaIO_ColorConversion)
```

[Одноимённые определения макроса](macros.md#macro-318)

<a id="sym-456665"></a>

## FMediaIOCoreTextureSampleBase::FMediaIOCoreTextureSampleBase

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Shared/MediaIOCoreTextureSampleBase.cpp, строка 20 · function

```
FMediaIOCoreTextureSampleBase::FMediaIOCoreTextureSampleBase()
```

AST · строки 20–31

```
21 Инициализирует — : Duration(FTimespan::Zero()) , SampleFormat(EMediaTextureSampleFormat::Undefined) , Time(FTimespan::Zero()) , FrameNumber(0) , Stride(0) , Width(0) , Height(0) , bIsAwaitingForGPUTransfer(false) , SourceColorSettings()
30 Пустое тело функции.
```

<a id="sym-456666"></a>

## FMediaIOCoreTextureSampleBase::Initialize

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Shared/MediaIOCoreTextureSampleBase.cpp, строка 34 · function

```
bool FMediaIOCoreTextureSampleBase::Initialize(const void * InVideoBuffer,uint32 InBufferSize,uint32 InStride,uint32 InWidth,uint32 InHeight,EMediaTextureSampleFormat InSampleFormat,FTimespan InTime,const FFrameRate & InFrameRate,const TOptional<FTimecode> & InTimecode,TSharedPtr<FNativeMediaSourceColorSettings,ESPMode::ThreadSafe> InSourceColorSettings)
```

AST · строки 34–44

```
36 Вызывает FreeSample()
38 Если (!SetProperties(InStride, InWidth, InHeight, InSampleFormat, InTime, InFrameRate, InTimecode, InSourceColorSettings))
40   Возвращает false
43 Возвращает SetBuffer(InVideoBuffer, InBufferSize)
```

<a id="sym-456667"></a>

## FMediaIOCoreTextureSampleBase::Initialize

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Shared/MediaIOCoreTextureSampleBase.cpp, строка 47 · function

```
bool FMediaIOCoreTextureSampleBase::Initialize(const TArray<uint8> & InVideoBuffer,uint32 InStride,uint32 InWidth,uint32 InHeight,EMediaTextureSampleFormat InSampleFormat,FTimespan InTime,const FFrameRate & InFrameRate,const TOptional<FTimecode> & InTimecode,TSharedPtr<FNativeMediaSourceColorSettings,ESPMode::ThreadSafe> InSourceColorSettings)
```

AST · строки 47–57

```
49 Вызывает FreeSample()
51 Если (!SetProperties(InStride, InWidth, InHeight, InSampleFormat, InTime, InFrameRate, InTimecode, InSourceColorSettings))
53   Возвращает false
56 Возвращает SetBuffer(InVideoBuffer)
```

<a id="sym-456668"></a>

## FMediaIOCoreTextureSampleBase::Initialize

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Shared/MediaIOCoreTextureSampleBase.cpp, строка 60 · function

```
bool FMediaIOCoreTextureSampleBase::Initialize(TArray<uint8> && InVideoBuffer,uint32 InStride,uint32 InWidth,uint32 InHeight,EMediaTextureSampleFormat InSampleFormat,FTimespan InTime,const FFrameRate & InFrameRate,const TOptional<FTimecode> & InTimecode,TSharedPtr<FNativeMediaSourceColorSettings,ESPMode::ThreadSafe> InSourceColorSettings)
```

AST · строки 60–70

```
62 Вызывает FreeSample()
64 Если (!SetProperties(InStride, InWidth, InHeight, InSampleFormat, InTime, InFrameRate, InTimecode, InSourceColorSettings))
66   Возвращает false
69 Возвращает SetBuffer(MoveTemp(InVideoBuffer))
```

<a id="sym-456669"></a>

## FMediaIOCoreTextureSampleBase::SetBuffer

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Shared/MediaIOCoreTextureSampleBase.cpp, строка 73 · function

```
bool FMediaIOCoreTextureSampleBase::SetBuffer(const void * InVideoBuffer,uint32 InBufferSize)
```

AST · строки 73–84

```
75 Если (InVideoBuffer == nullptr)
77   Возвращает false
80 Вызывает Buffer.Reset(InBufferSize)
81 Вызывает Buffer.Append(reinterpret_cast<const uint8*>(InVideoBuffer), InBufferSize)
83 Возвращает true
```

<a id="sym-456670"></a>

## FMediaIOCoreTextureSampleBase::SetBuffer

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Shared/MediaIOCoreTextureSampleBase.cpp, строка 87 · function

```
bool FMediaIOCoreTextureSampleBase::SetBuffer(const TArray<uint8> & InVideoBuffer)
```

AST · строки 87–97

```
89 Если (InVideoBuffer.Num() == 0)
91   Возвращает false
94 Записывает в Buffer значение InVideoBuffer
96 Возвращает true
```

<a id="sym-456671"></a>

## FMediaIOCoreTextureSampleBase::SetBuffer

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Shared/MediaIOCoreTextureSampleBase.cpp, строка 99 · function

```
bool FMediaIOCoreTextureSampleBase::SetBuffer(TArray<uint8> && InVideoBuffer)
```

AST · строки 99–109

```
101 Если (InVideoBuffer.Num() == 0)
103   Возвращает false
106 Записывает в Buffer значение MoveTemp(InVideoBuffer)
108 Возвращает true
```

<a id="sym-456672"></a>

## FMediaIOCoreTextureSampleBase::SetProperties

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Shared/MediaIOCoreTextureSampleBase.cpp, строка 111 · function

```
bool FMediaIOCoreTextureSampleBase::SetProperties(uint32 InStride,uint32 InWidth,uint32 InHeight,EMediaTextureSampleFormat InSampleFormat,FTimespan InTime,const FFrameRate & InFrameRate,const TOptional<FTimecode> & InTimecode,TSharedPtr<FNativeMediaSourceColorSettings,ESPMode::ThreadSafe> InSourceColorSettings)
```

AST · строки 111–128

```
113 Если (InSampleFormat == EMediaTextureSampleFormat::Undefined)
115   Возвращает false
118 Записывает в Stride значение InStride
119 Записывает в Width значение InWidth
120 Записывает в Height значение InHeight
121 Записывает в SampleFormat значение InSampleFormat
122 Записывает в Time значение InTime
123 Записывает в Duration значение FTimespan(ETimespan::TicksPerSecond * InFrameRate.AsInterval())
124 Записывает в Timecode значение InTimecode
125 Записывает в SourceColorSettings значение InSourceColorSettings
127 Возвращает true
```

<a id="sym-456673"></a>

## FMediaIOCoreTextureSampleBase::InitializeWithEvenOddLine

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Shared/MediaIOCoreTextureSampleBase.cpp, строка 130 · function

```
bool FMediaIOCoreTextureSampleBase::InitializeWithEvenOddLine(bool bUseEvenLine,const void * InVideoBuffer,uint32 InBufferSize,uint32 InStride,uint32 InWidth,uint32 InHeight,EMediaTextureSampleFormat InSampleFormat,FTimespan InTime,const FFrameRate & InFrameRate,const TOptional<FTimecode> & InTimecode,TSharedPtr<FNativeMediaSourceColorSettings,ESPMode::ThreadSafe> InSourceColorSettings)
```

AST · строки 130–140

```
132 Вызывает FreeSample()
134 Если (!SetProperties(InStride, InWidth, InHeight/2, InSampleFormat, InTime, InFrameRate, InTimecode, InSourceColorSettings))
136   Возвращает false
139 Возвращает SetBufferWithEvenOddLine(bUseEvenLine, InVideoBuffer, InBufferSize, InStride, InHeight)
```

<a id="sym-456674"></a>

## FMediaIOCoreTextureSampleBase::SetBufferWithEvenOddLine

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Shared/MediaIOCoreTextureSampleBase.cpp, строка 142 · function

```
bool FMediaIOCoreTextureSampleBase::SetBufferWithEvenOddLine(bool bUseEvenLine,const void * InVideoBuffer,uint32 InBufferSize,uint32 InStride,uint32 InHeight)
```

AST · строки 142–153

```
144 Вызывает Buffer.Reset(InBufferSize / 2)
146 Цикл — for (uint32 IndexY = (bUseEvenLine ? 0 : 1); IndexY < InHeight; IndexY += 2)
148   Объявляет — const uint8* Source = reinterpret_cast<const uint8*>(InVideoBuffer) + (IndexY*InStride);
149   Вызывает Buffer.Append(Source, InStride)
152 Возвращает true
```

<a id="sym-456675"></a>

## FMediaIOCoreTextureSampleBase::SetColorConversionSettings

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Shared/MediaIOCoreTextureSampleBase.cpp, строка 155 · function

```
void FMediaIOCoreTextureSampleBase::SetColorConversionSettings(TSharedPtr<struct FOpenColorIOColorConversionSettings> InColorConversionSettings)
```

AST · строки 155–174

```
157 Записывает в ColorConversionSettings значение InColorConversionSettings
158 Если (IsInGameThread())
160   Вызывает CacheColorCoversionSettings_GameThread()
162 Иначе
164   Вызывает AsyncTask(ENamedThreads::GameThread, [WeakThis = AsWeak()]() { TSharedPtr<FMediaIOCoreTextureSampleBase> This = WeakThis.Pin(); if (This.IsValid()) { This->CacheColorCoversionSettings_GameThread(); } } )
```

<a id="sym-456676"></a>

## FMediaIOCoreTextureSampleBase::SetColorConversionSettings::__anonad6ffa5a0102

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Shared/MediaIOCoreTextureSampleBase.cpp, строка 165 · function

```
FMediaIOCoreTextureSampleBase::SetColorConversionSettings::__anonad6ffa5a0102()
```

Лямбда AST · строки 165–171

```
164 Захват лямбды — [WeakThis = AsWeak()]
166 Объявляет — TSharedPtr<FMediaIOCoreTextureSampleBase> This = WeakThis.Pin();
167 Если (This.IsValid())
169   Вызывает This->CacheColorCoversionSettings_GameThread()
```

<a id="sym-456677"></a>

## FMediaIOCoreTextureSampleBase::RequestBuffer

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Shared/MediaIOCoreTextureSampleBase.cpp, строка 176 · function

```
void * FMediaIOCoreTextureSampleBase::RequestBuffer(uint32 InBufferSize)
```

AST · строки 176–181

```
178 Вызывает FreeSample()
179 Вызывает Buffer.SetNumUninitialized(InBufferSize)
180 Возвращает Buffer.GetData()
```

<a id="sym-456678"></a>

## FMediaIOCoreTextureSampleBase::GetOrRequestBuffer

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Shared/MediaIOCoreTextureSampleBase.cpp, строка 183 · function

```
void * FMediaIOCoreTextureSampleBase::GetOrRequestBuffer(uint32 InBufferSize)
```

AST · строки 183–191

```
185 Если (Buffer.Num() != InBufferSize)
187   Вызывает RequestBuffer(InBufferSize)
190 Возвращает Buffer.GetData()
```

<a id="sym-456679"></a>

## FMediaIOCoreTextureSampleBase::GetPlayer

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Shared/MediaIOCoreTextureSampleBase.cpp, строка 193 · function

```
TSharedPtr<FMediaIOCorePlayerBase> FMediaIOCoreTextureSampleBase::GetPlayer() const
```

Возвращает результат Player.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 193–196

```
195 Возвращает Player.Pin()
```

<a id="sym-456680"></a>

## FMediaIOCoreTextureSampleBase::InitializeJITR

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Shared/MediaIOCoreTextureSampleBase.cpp, строка 198 · function

```
bool FMediaIOCoreTextureSampleBase::InitializeJITR(const FMediaIOCoreSampleJITRConfigurationArgs & Args)
```

AST · строки 198–218

```
200 Если (!Args.Player|| !Args.Converter)
202   Возвращает false
206 Записывает в Width значение Args.Width
207 Записывает в Height значение Args.Height
208 Записывает в Time значение Args.Time
209 Записывает в Timecode значение Args.Timecode
210 Записывает в FrameNumber значение GFrameNumber
211 Записывает в Duration значение FTimespan(ETimespan::TicksPerSecond * Args.FrameRate.AsInterval())
214 Записывает в Player значение Args.Player
215 Записывает в Converter значение Args.Converter
216 Записывает в EvaluationOffsetInSeconds значение Args.EvaluationOffsetInSeconds
217 Возвращает true
```

<a id="sym-456681"></a>

## FMediaIOCoreTextureSampleBase::CopyConfiguration

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Shared/MediaIOCoreTextureSampleBase.cpp, строка 220 · function

```
void FMediaIOCoreTextureSampleBase::CopyConfiguration(const TSharedPtr<FMediaIOCoreTextureSampleBase> & SourceSample)
```

AST · строки 220–247

```
222 Если (!SourceSample.IsValid())
224   Завершает вызов без значения
228 Записывает в Stride значение SourceSample->Stride
229 Записывает в Width значение SourceSample->Width
230 Записывает в Height значение SourceSample->Height
231 Записывает в SampleFormat значение SourceSample->SampleFormat
232 Записывает в Time значение SourceSample->Time
233 Записывает в Timecode значение SourceSample->Timecode
234 Записывает в SourceColorSettings значение SourceSample->SourceColorSettings
235 Записывает в ColorConversionSettings значение SourceSample->ColorConversionSettings
236 Записывает в CachedOCIOResources значение SourceSample->CachedOCIOResources
237 Записывает в Player значение SourceSample->Player
238 Записывает в Converter значение SourceSample->Converter
239 Записывает в FrameNumber значение SourceSample->FrameNumber.load()
240 Записывает в Duration значение SourceSample->Duration
241 Записывает в Texture значение SourceSample->Texture
243 Записывает в EvaluationOffsetInSeconds значение SourceSample->EvaluationOffsetInSeconds
246 Записывает в OriginalSample значение SourceSample
```

<a id="sym-456682"></a>

## FMediaIOCoreTextureSampleBase::Initialize

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Shared/MediaIOCoreTextureSampleBase.cpp, строка 251 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS bool FMediaIOCoreTextureSampleBase::Initialize(const void * InVideoBuffer,uint32 InBufferSize,uint32 InStride,uint32 InWidth,uint32 InHeight,EMediaTextureSampleFormat InSampleFormat,FTimespan InTime,const FFrameRate & InFrameRate,const TOptional<FTimecode> & InTimecode,const UE::MediaIOCore::FColorFormatArgs & InColorFormatArgs)
```

Возвращает результат Initialize с аргументами InVideoBuffer, InBufferSize, InStride, InWidth, InHeight, InSampleFormat, InTime, InFrameRate, InTimecode, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 251–254

```
253 Возвращает Initialize(InVideoBuffer, InBufferSize, InStride, InWidth, InHeight, InSampleFormat, InTime, InFrameRate, InTimecode, nullptr)
```

<a id="sym-456683"></a>

## FMediaIOCoreTextureSampleBase::Initialize

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Shared/MediaIOCoreTextureSampleBase.cpp, строка 256 · function

```
bool FMediaIOCoreTextureSampleBase::Initialize(const TArray<uint8> & InVideoBuffer,uint32 InStride,uint32 InWidth,uint32 InHeight,EMediaTextureSampleFormat InSampleFormat,FTimespan InTime,const FFrameRate & InFrameRate,const TOptional<FTimecode> & InTimecode,const UE::MediaIOCore::FColorFormatArgs & InColorFormatArgs)
```

Возвращает результат Initialize с аргументами InVideoBuffer, InStride, InWidth, InHeight, InSampleFormat, InTime, InFrameRate, InTimecode, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 256–259

```
258 Возвращает Initialize(InVideoBuffer, InStride, InWidth, InHeight, InSampleFormat, InTime, InFrameRate, InTimecode, nullptr)
```

<a id="sym-456684"></a>

## FMediaIOCoreTextureSampleBase::Initialize

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Shared/MediaIOCoreTextureSampleBase.cpp, строка 261 · function

```
bool FMediaIOCoreTextureSampleBase::Initialize(TArray<uint8> && InVideoBuffer,uint32 InStride,uint32 InWidth,uint32 InHeight,EMediaTextureSampleFormat InSampleFormat,FTimespan InTime,const FFrameRate & InFrameRate,const TOptional<FTimecode> & InTimecode,const UE::MediaIOCore::FColorFormatArgs & InColorFormatArgs)
```

Возвращает результат Initialize с аргументами InVideoBuffer, InStride, InWidth, InHeight, InSampleFormat, InTime, InFrameRate, InTimecode, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 261–264

```
263 Возвращает Initialize(InVideoBuffer, InStride, InWidth, InHeight, InSampleFormat, InTime, InFrameRate, InTimecode, nullptr)
```

<a id="sym-456685"></a>

## FMediaIOCoreTextureSampleBase::SetProperties

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Shared/MediaIOCoreTextureSampleBase.cpp, строка 266 · function

```
bool FMediaIOCoreTextureSampleBase::SetProperties(uint32 InStride,uint32 InWidth,uint32 InHeight,EMediaTextureSampleFormat InSampleFormat,FTimespan InTime,const FFrameRate & InFrameRate,const TOptional<FTimecode> & InTimecode,const UE::MediaIOCore::FColorFormatArgs & InColorFormatArgs)
```

Возвращает результат SetProperties с аргументами InStride, InWidth, InHeight, InSampleFormat, InTime, InFrameRate, InTimecode, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 266–269

```
268 Возвращает SetProperties(InStride, InWidth, InHeight, InSampleFormat, InTime, InFrameRate, InTimecode, nullptr)
```

<a id="sym-456686"></a>

## FMediaIOCoreTextureSampleBase::InitializeWithEvenOddLine

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Shared/MediaIOCoreTextureSampleBase.cpp, строка 271 · function

```
bool FMediaIOCoreTextureSampleBase::InitializeWithEvenOddLine(bool bUseEvenLine,const void * InVideoBuffer,uint32 InBufferSize,uint32 InStride,uint32 InWidth,uint32 InHeight,EMediaTextureSampleFormat InSampleFormat,FTimespan InTime,const FFrameRate & InFrameRate,const TOptional<FTimecode> & InTimecode,const UE::MediaIOCore::FColorFormatArgs & InColorFormatArgs)
```

Возвращает результат InitializeWithEvenOddLine с аргументами bUseEvenLine, InVideoBuffer, InBufferSize, InStride, InWidth, InHeight, InSampleFormat, InTime, InFrameRate, InTimecode, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 271–274

```
273 Возвращает InitializeWithEvenOddLine(bUseEvenLine, InVideoBuffer, InBufferSize, InStride, InWidth, InHeight, InSampleFormat, InTime, InFrameRate, InTimecode, nullptr)
```

<a id="sym-456687"></a>

## FMediaIOCoreTextureSampleBase::CacheColorCoversionSettings_GameThread

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Shared/MediaIOCoreTextureSampleBase.cpp, строка 277 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void FMediaIOCoreTextureSampleBase::CacheColorCoversionSettings_GameThread()
```

AST · строки 277–287

```
279 Если (ColorConversionSettings.IsValid() && ColorConversionSettings->IsValid())
281   Записывает в CachedOCIOResources значение MakeShared<FOpenColorIORenderPassResources>()
283   Объявляет — FOpenColorIORenderPassResources Resources = FOpenColorIORendering::GetRenderPassResources(*ColorConversionSettings, GMaxRHIFeatureLevel);
284   Записывает в CachedOCIOResources->ShaderResource значение Resources.ShaderResource
285   Записывает в CachedOCIOResources->TextureResources значение Resources.TextureResources
```

<a id="sym-456688"></a>

## FMediaIOCoreTextureSampleBase::ApplyColorConversion

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Shared/MediaIOCoreTextureSampleBase.cpp, строка 289 · function

```
bool FMediaIOCoreTextureSampleBase::ApplyColorConversion(FRHICommandListImmediate & RHICmdList,FTextureRHIRef & InSrcTexture,FTextureRHIRef & InDstTexture)
```

AST · строки 289–318

```
291 Если (CachedOCIOResources)
293   Объявляет — FRDGBuilder GraphBuilder(RHICmdList);
296   Вызывает RDG_EVENT_SCOPE_STAT(GraphBuilder, MediaIO_ColorConversion, "MediaIO_ColorConversion")
298   Объявляет — const FRDGTextureRef ColorConversionInput = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(InSrcTexture, TEXT("MediaTextureResourceColorConverisonInputRT")));
299   Объявляет — const FRDGTextureRef ColorConversionOutput = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(InDstTexture, TEXT("MediaTextureResourceColorConverisonOutputRT")));
301   Объявляет — constexpr float DefaultDisplayGamma = 1;
303   Вызывает FOpenColorIORendering::AddPass_RenderThread(GraphBuilder, FScreenPassViewInfo(), GMaxRHIFeatureLevel, FScreenPassTexture(ColorConversionInput), FScreenPassRenderTarget(ColorConversionOutput, ERenderTargetLoadAction::EClear), *CachedOCIOResources, DefaultDisplayGamma)
312   Вызывает GraphBuilder.Execute()
314   Возвращает true
317 Возвращает false
```

<a id="sym-456689"></a>

## FMediaIOCoreTextureSampleBase::GetMediaTextureSampleConverter

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Shared/MediaIOCoreTextureSampleBase.cpp, строка 321 · function

```
IMediaTextureSampleConverter * FMediaIOCoreTextureSampleBase::GetMediaTextureSampleConverter()
```

Возвращает результат Converter.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 321–324

```
323 Возвращает Converter.Get()
```

<a id="sym-456690"></a>

## FMediaIOCoreTextureSampleBase::GetTexture

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Shared/MediaIOCoreTextureSampleBase.cpp, строка 326 · function

```
FRHITexture * FMediaIOCoreTextureSampleBase::GetTexture() const
```

Возвращает результат Texture.GetReference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 326–329

```
328 Возвращает Texture.GetReference()
```

<a id="sym-456691"></a>

## FMediaIOCoreTextureSampleBase::GetMediaTextureSampleColorConverter

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Shared/MediaIOCoreTextureSampleBase.cpp, строка 331 · function

```
IMediaTextureSampleColorConverter * FMediaIOCoreTextureSampleBase::GetMediaTextureSampleColorConverter()
```

AST · строки 331–338

```
333 Если (ColorConversionSettings && ColorConversionSettings->IsValid())
335   Возвращает this
337 Возвращает nullptr
```

<a id="sym-456692"></a>

## FMediaIOCoreTextureSampleBase::SetTexture

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Shared/MediaIOCoreTextureSampleBase.cpp, строка 341 · function

```
void FMediaIOCoreTextureSampleBase::SetTexture(TRefCountPtr<FRHITexture> InRHITexture)
```

AST · строки 341–344

```
343 Записывает в Texture значение MoveTemp(InRHITexture)
```

<a id="sym-456693"></a>

## FMediaIOCoreTextureSampleBase::SetDestructionCallback

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Shared/MediaIOCoreTextureSampleBase.cpp, строка 346 · function

```
void FMediaIOCoreTextureSampleBase::SetDestructionCallback(TFunction<void (TRefCountPtr<FRHITexture>)> InDestructionCallback)
```

Выполняет присваивание DestructionCallback из InDestructionCallback. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 346–349

```
348 Записывает в DestructionCallback значение InDestructionCallback
```

<a id="sym-456694"></a>

## FMediaIOCoreTextureSampleBase::GetPixelFormat

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Shared/MediaIOCoreTextureSampleBase.cpp, строка 351 · function

```
EPixelFormat FMediaIOCoreTextureSampleBase::GetPixelFormat()
```

AST · строки 351–368

```
353 Выбор ветви — switch (GetFormat())
355   Ветка EMediaTextureSampleFormat::FloatRGBA
356     Возвращает PF_FloatRGBA
357   Ветка EMediaTextureSampleFormat::CharBGR10A2
359     Если (GetEncodingType() != UE::Color::EEncoding::Linear)
361       Возвращает PF_FloatRGB
363     Возвращает PF_FloatRGBA
365   Ветка default
366     Возвращает PF_B8G8R8A8
```

<a id="sym-456695"></a>

## FMediaIOCoreTextureSampleBase::ShutdownPoolable

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Shared/MediaIOCoreTextureSampleBase.cpp, строка 370 · function

```
void FMediaIOCoreTextureSampleBase::ShutdownPoolable()
```

AST · строки 370–378

```
372 Если (DestructionCallback)
374   Вызывает DestructionCallback(Texture)
377 Вызывает FreeSample()
```

<a id="sym-456696"></a>

## FMediaIOCoreTextureSampleBase::GetYUVToRGBMatrix

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Shared/MediaIOCoreTextureSampleBase.cpp, строка 380 · function

```
const FMatrix & FMediaIOCoreTextureSampleBase::GetYUVToRGBMatrix() const
```

Границы Ctags · строки 380–397

```
382 Объявляет — using namespace UE::Color;
384 Объявляет — const FColorSpace& SourceColorSpace = GetSourceColorSpace();
386 Если (SourceColorSpace.Equals(FColorSpace::GetSRGB()))
388   Возвращает MediaShaders::YuvToRgbRec709Scaled
391 Если (SourceColorSpace.Equals(UE::Color::FColorSpace::GetRec2020()))
393   Возвращает MediaShaders::YuvToRgbRec2020Scaled
396 Возвращает MediaShaders::YuvToRgbRec709Scaled
```

<a id="sym-456697"></a>

## FMediaIOCoreTextureSampleBase::IsOutputSrgb

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Shared/MediaIOCoreTextureSampleBase.cpp, строка 399 · function

```
bool FMediaIOCoreTextureSampleBase::IsOutputSrgb() const
```

AST · строки 399–417

```
401 Если (ColorConversionSettings && ColorConversionSettings->IsValid())
403   Возвращает false
406 Если (SourceColorSettings.IsValid())
408   Объявляет — const UE::Color::EEncoding EncodingOverride = SourceColorSettings->GetEncodingOverride();
410   Если (EncodingOverride != UE::Color::EEncoding::None)
412     Возвращает EncodingOverride == UE::Color::EEncoding::sRGB
416 Возвращает false
```

<a id="sym-456698"></a>

## FMediaIOCoreTextureSampleBase::GetSourceColorSpace

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Shared/MediaIOCoreTextureSampleBase.cpp, строка 419 · function

```
const UE::Color::FColorSpace & FMediaIOCoreTextureSampleBase::GetSourceColorSpace() const
```

Границы Ctags · строки 419–427

```
421 Если (SourceColorSettings.IsValid())
423   Возвращает SourceColorSettings->GetColorSpaceOverride(UE::Color::FColorSpace::GetSRGB())
426 Возвращает IMediaTextureSample::GetSourceColorSpace()
```

<a id="sym-456699"></a>

## FMediaIOCoreTextureSampleBase::HasEncodingOverride

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Shared/MediaIOCoreTextureSampleBase.cpp, строка 429 · function

```
bool FMediaIOCoreTextureSampleBase::HasEncodingOverride() const
```

AST · строки 429–432

```
431 Возвращает SourceColorSettings.IsValid() ? SourceColorSettings->HasEncodingOverride() : false
```

<a id="sym-456700"></a>

## FMediaIOCoreTextureSampleBase::HasColorSpaceOverride

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Shared/MediaIOCoreTextureSampleBase.cpp, строка 434 · function

```
bool FMediaIOCoreTextureSampleBase::HasColorSpaceOverride() const
```

AST · строки 434–437

```
436 Возвращает SourceColorSettings.IsValid() ? SourceColorSettings->HasColorSpaceOverride() : false
```

<a id="sym-456701"></a>

## FMediaIOCoreTextureSampleBase::GetEncodingType

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Shared/MediaIOCoreTextureSampleBase.cpp, строка 439 · function

```
UE::Color::EEncoding FMediaIOCoreTextureSampleBase::GetEncodingType() const
```

AST · строки 439–457

```
441 Если (ColorConversionSettings && ColorConversionSettings->IsValid())
443   Возвращает UE::Color::EEncoding::Linear
446 Если (SourceColorSettings.IsValid())
448   Объявляет — const UE::Color::EEncoding EncodingOverride = SourceColorSettings->GetEncodingOverride();
450   Если (EncodingOverride != UE::Color::EEncoding::None)
452     Возвращает EncodingOverride
456 Возвращает IMediaTextureSample::GetEncodingType()
```

<a id="sym-456702"></a>

## FMediaIOCoreTextureSampleBase::GetChromaticAdapationMethod

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Shared/MediaIOCoreTextureSampleBase.cpp, строка 459 · function

```
UE::Color::EChromaticAdaptationMethod FMediaIOCoreTextureSampleBase::GetChromaticAdapationMethod() const
```

AST · строки 459–467

```
461 Если (SourceColorSettings.IsValid())
463   Возвращает SourceColorSettings->GetChromaticAdaptationMethod()
466 Возвращает IMediaTextureSample::GetChromaticAdapationMethod()
```

<a id="sym-456703"></a>

## FMediaIOCoreTextureSampleBase::GetHDRNitsNormalizationFactor

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Shared/MediaIOCoreTextureSampleBase.cpp, строка 469 · function

```
float FMediaIOCoreTextureSampleBase::GetHDRNitsNormalizationFactor() const
```

AST · строки 469–497

```
472 Если (ColorConversionSettings && ColorConversionSettings->IsValid())
474   Возвращает 1.0f
477 Объявляет — const UE::Color::EEncoding CurrentEncoding = GetEncodingType();
481 Если (SourceColorSettings.IsValid())
483   Объявляет — const UE::Color::EReferenceWhite UserReferenceWhite = SourceColorSettings->GetReferenceWhiteOverride();
484   Если (UserReferenceWhite != UE::Color::EReferenceWhite::None)
486     Возвращает UE::Color::GetReferenceWhiteLinearScale(CurrentEncoding, UserReferenceWhite)
491 Если (CurrentEncoding == UE::Color::EEncoding::ST2084 || CurrentEncoding == UE::Color::EEncoding::HLG)
493   Возвращает UE::Color::GetReferenceWhiteLinearScale(CurrentEncoding, UE::Color::EReferenceWhite::BT2408)
496 Возвращает 1.0f
```

<a id="sym-456704"></a>

## FMediaIOCoreTextureSampleBase::GetColorSpaceType

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Shared/MediaIOCoreTextureSampleBase.cpp, строка 500 · function

```
UE::Color::EColorSpace FMediaIOCoreTextureSampleBase::GetColorSpaceType() const
```

AST · строки 500–503

```
502 Возвращает UE::Color::EColorSpace::None
```

<a id="sym-456705"></a>

## FMediaIOCoreWaitVSyncThread::FMediaIOCoreWaitVSyncThread

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Shared/MediaIOCoreWaitVsyncThread.cpp, строка 13 · function

```
FMediaIOCoreWaitVSyncThread::FMediaIOCoreWaitVSyncThread(TSharedPtr<IMediaIOCoreHardwareSync> InHardwareSync)
```

AST · строки 13–20

```
14 Инициализирует — : HardwareSync(InHardwareSync) , bWaitingForSignal(false) , bAlive(false)
18 Объявляет — const bool bIsManualReset = false;
19 Записывает в WaitVSync значение FPlatformProcess::GetSynchEventFromPool(bIsManualReset)
```

<a id="sym-456706"></a>

## FMediaIOCoreWaitVSyncThread::Init

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Shared/MediaIOCoreWaitVsyncThread.cpp, строка 22 · function

```
bool FMediaIOCoreWaitVSyncThread::Init()
```

AST · строки 22–26

```
24 Вызывает bAlive.Store(true)
25 Возвращает true
```

<a id="sym-456707"></a>

## FMediaIOCoreWaitVSyncThread::Run

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Shared/MediaIOCoreWaitVsyncThread.cpp, строка 28 · function

```
uint32 FMediaIOCoreWaitVSyncThread::Run()
```

AST · строки 28–44

```
30 Цикл с условием — while (!IsEngineExitRequested() && bAlive.Load() && HardwareSync->IsValid())
33   Вызывает HardwareSync->WaitVSync()
35   Если (!bWaitingForSignal.Load() && bAlive)
37     Вызывает UE_LOGF(LogMediaIOCore, Error, "The Engine couldn't run fast enough to keep up with the VSync.")
40   Вызывает WaitVSync->Trigger()
43 Возвращает 0
```

<a id="sym-456708"></a>

## FMediaIOCoreWaitVSyncThread::Stop

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Shared/MediaIOCoreWaitVsyncThread.cpp, строка 46 · function

```
void FMediaIOCoreWaitVSyncThread::Stop()
```

Передаёт управление bAlive.Store с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 46–49

```
48 Вызывает bAlive.Store(false)
```

<a id="sym-456709"></a>

## FMediaIOCoreWaitVSyncThread::Exit

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Shared/MediaIOCoreWaitVsyncThread.cpp, строка 51 · function

```
void FMediaIOCoreWaitVSyncThread::Exit()
```

Передаёт управление FPlatformProcess::ReturnSynchEventToPool с аргументами WaitVSync. Сам вызов записан как отдельная инструкция.

AST · строки 51–54

```
53 Вызывает FPlatformProcess::ReturnSynchEventToPool(WaitVSync)
```

<a id="sym-456710"></a>

## FMediaIOCoreWaitVSyncThread::Wait_GameOrRenderThread

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Shared/MediaIOCoreWaitVsyncThread.cpp, строка 56 · function

```
bool FMediaIOCoreWaitVSyncThread::Wait_GameOrRenderThread()
```

AST · строки 56–80

```
58 Объявляет — bool bResult = true;
59 Если (bAlive.Load())
61   Вызывает bWaitingForSignal.Store(true)
63   Объявляет — int32 WaitTime = 100;
64   Записывает в bResult значение WaitVSync->Wait(WaitTime)
67   Если (bAlive.Load())
69     Вызывает WaitVSync->Reset()
71     Вызывает bWaitingForSignal.Store(false)
72     Если (!bResult)
74       Вызывает UE_LOGF(LogMediaIOCore, Error, "Lost VSync signal.")
79 Возвращает bResult
```

<a id="sym-456711"></a>

## UE::MediaIOTests::CreateBuffer

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Tests/MediaIODeinterlacerTests.cpp, строка 13 · function

```
TArray<uint8> UE::MediaIOTests::CreateBuffer()
```

AST · строки 13–36

```
15 Объявляет — TArray<uint8> Buffer;
16 Вызывает Buffer.Reserve(1080 * 1920)
18 Цикл — for (uint32 YIndex = 0; YIndex < 1080; YIndex++)
20   Цикл — for (uint32 XIndex = 0; XIndex < 1920; XIndex++)
22     Объявляет — uint8 Value = FIRST_LINE_VALUE;
23     Если ((YIndex % 2) != 0)
25       Записывает в Value значение SECOND_LINE_VALUE
28     Цикл — for (uint32 RGBAIndex = 0; RGBAIndex < 4; RGBAIndex++)
30       Вызывает Buffer.Add(Value)
35 Возвращает Buffer
```

<a id="sym-456712"></a>

## UE::MediaIOTests::MakeFrameInfo

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Tests/MediaIODeinterlacerTests.cpp, строка 47 · function

```
UE::MediaIOCore::FVideoFrame UE::MediaIOTests::MakeFrameInfo(const TArray<uint8> & Buffer)
```

AST · строки 47–62

```
49 Возвращает UE::MediaIOCore::FVideoFrame { Buffer.GetData(), (uint32)Buffer.Num(), TestStride, TestWidth, TestHeight, EMediaTextureSampleFormat::CharBGRA, FTimespan::FromSeconds(0), TestFrameRate, TestTimecode, nullptr }
```

<a id="sym-456713"></a>

## UE::MediaIOTests::TestBobDeinterlace

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Tests/MediaIODeinterlacerTests.cpp, строка 64 · function

```
void UE::MediaIOTests::TestBobDeinterlace(FAutomationTestBase & Test)
```

AST · строки 64–87

```
66 Объявляет — TArray<uint8> Buffer = CreateBuffer();
67 Объявляет — UE::MediaIOCore::FVideoFrame FrameInfo = MakeFrameInfo(Buffer);
69 Объявляет — UE::MediaIOCore::FBobDeinterlacer Deinterlacer(UE::MediaIOCore::FDeinterlacer::FOnAcquireSample_AnyThread::CreateLambda([](){ return MakeShared<FMediaIOCoreTextureSampleBase>(); }), EMediaIOInterlaceFieldOrder::TopFieldFirst);
70 Объявляет — TArray<TSharedRef<FMediaIOCoreTextureSampleBase>> DeinterlacedSamples = Deinterlacer.Deinterlace(FrameInfo);
72 Вызывает Test.TestEqual(TEXT("Samples were created"), DeinterlacedSamples.Num(), 2)
73 Вызывает Test.TestEqual(TEXT("First sample is full height"), DeinterlacedSamples[0]->GetDim().Y, (int32)TestHeight)
74 Вызывает Test.TestEqual(TEXT("Second sample is full height"), DeinterlacedSamples[1]->GetDim().Y, (int32)TestHeight)
76 Объявляет — uint8* Buffer1 = (uint8*)DeinterlacedSamples[0]->GetBuffer();
77 Объявляет — uint8* Buffer2 = (uint8*)DeinterlacedSamples[1]->GetBuffer();
79 Вызывает Test.TestEqual(TEXT("First sample first line is correct"), *Buffer1, FIRST_LINE_VALUE)
80 Вызывает Test.TestEqual(TEXT("First sample Second line is correct"), *(Buffer1 + TestStride), FIRST_LINE_VALUE)
82 Вызывает Test.TestEqual(TEXT("Second sample first line is correct"), *Buffer2, SECOND_LINE_VALUE)
83 Вызывает Test.TestEqual(TEXT("Second sample Second line is correct"), *(Buffer2 + TestStride), SECOND_LINE_VALUE)
86 Вызывает Test.TestTrue(TEXT("Odd sample Time is offset from Even"), DeinterlacedSamples[1]->GetTime().Time > DeinterlacedSamples[0]->GetTime().Time)
```

<a id="sym-456714"></a>

## UE::MediaIOTests::TestBobDeinterlace::__anon656806240102

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Tests/MediaIODeinterlacerTests.cpp, строка 69 · function

```
UE::MediaIOTests::TestBobDeinterlace::__anon656806240102()
```

Лямбда AST · строки 69–69

```
69 Захват лямбды — []
69 Возвращает MakeShared<FMediaIOCoreTextureSampleBase>()
```

<a id="sym-456715"></a>

## UE::MediaIOTests::TestBlendDeinterlace

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Tests/MediaIODeinterlacerTests.cpp, строка 89 · function

```
void UE::MediaIOTests::TestBlendDeinterlace(FAutomationTestBase & Test)
```

AST · строки 89–105

```
91 Объявляет — TArray<uint8> Buffer = CreateBuffer();
92 Объявляет — UE::MediaIOCore::FVideoFrame FrameInfo = MakeFrameInfo(Buffer);
94 Объявляет — UE::MediaIOCore::FBlendDeinterlacer Deinterlacer(UE::MediaIOCore::FDeinterlacer::FOnAcquireSample_AnyThread::CreateLambda([]() { return MakeShared<FMediaIOCoreTextureSampleBase>(); }), EMediaIOInterlaceFieldOrder::TopFieldFirst);
95 Объявляет — TArray<TSharedRef<FMediaIOCoreTextureSampleBase>> DeinterlacedSamples = Deinterlacer.Deinterlace(FrameInfo);
97 Вызывает Test.TestEqual(TEXT("One Sample was created"), DeinterlacedSamples.Num(), 1)
98 Вызывает Test.TestEqual(TEXT("Sample is full height"), DeinterlacedSamples[0]->GetDim().Y, (int32)TestHeight)
100 Объявляет — uint8* OutBuffer = (uint8*)DeinterlacedSamples[0]->GetBuffer();
101 Объявляет — const uint8 Averaged = (uint8)FMath::DivideAndRoundUp(FIRST_LINE_VALUE + SECOND_LINE_VALUE, 2);
103 Вызывает Test.TestEqual(TEXT("Y=0 is averaged across fields"), *OutBuffer, Averaged)
104 Вызывает Test.TestEqual(TEXT("Y=1 mirrors Y=0 (line-doubled blend)"), *(OutBuffer + TestStride), Averaged)
```

<a id="sym-456716"></a>

## UE::MediaIOTests::TestBlendDeinterlace::__anon656806240202

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Tests/MediaIODeinterlacerTests.cpp, строка 94 · function

```
UE::MediaIOTests::TestBlendDeinterlace::__anon656806240202()
```

Лямбда AST · строки 94–94

```
94 Захват лямбды — []
94 Возвращает MakeShared<FMediaIOCoreTextureSampleBase>()
```

<a id="sym-456717"></a>

## UE::MediaIOTests::TestDiscardDeinterlace

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Tests/MediaIODeinterlacerTests.cpp, строка 107 · function

```
void UE::MediaIOTests::TestDiscardDeinterlace(FAutomationTestBase & Test)
```

AST · строки 107–121

```
109 Объявляет — TArray<uint8> Buffer = CreateBuffer();
110 Объявляет — UE::MediaIOCore::FVideoFrame FrameInfo = MakeFrameInfo(Buffer);
112 Объявляет — UE::MediaIOCore::FDiscardDeinterlacer Deinterlacer(UE::MediaIOCore::FDeinterlacer::FOnAcquireSample_AnyThread::CreateLambda([]() { return MakeShared<FMediaIOCoreTextureSampleBase>(); }), EMediaIOInterlaceFieldOrder::TopFieldFirst);
113 Объявляет — TArray<TSharedRef<FMediaIOCoreTextureSampleBase>> DeinterlacedSamples = Deinterlacer.Deinterlace(FrameInfo);
115 Вызывает Test.TestEqual(TEXT("One sample was created"), DeinterlacedSamples.Num(), 1)
116 Вызывает Test.TestEqual(TEXT("Sample is full height"), DeinterlacedSamples[0]->GetDim().Y, (int32)TestHeight)
118 Объявляет — uint8* Buffer1 = (uint8*)DeinterlacedSamples[0]->GetBuffer();
119 Вызывает Test.TestEqual(TEXT("First sample first line is correct"), *Buffer1, FIRST_LINE_VALUE)
120 Вызывает Test.TestEqual(TEXT("First sample Second line is correct"), *(Buffer1 + TestStride), FIRST_LINE_VALUE)
```

<a id="sym-456718"></a>

## UE::MediaIOTests::TestDiscardDeinterlace::__anon656806240302

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Tests/MediaIODeinterlacerTests.cpp, строка 112 · function

```
UE::MediaIOTests::TestDiscardDeinterlace::__anon656806240302()
```

Лямбда AST · строки 112–112

```
112 Захват лямбды — []
112 Возвращает MakeShared<FMediaIOCoreTextureSampleBase>()
```

<a id="sym-456719"></a>

## UE::MediaIOTests::TestDiscardDeinterlaceBottomFieldOrder

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Tests/MediaIODeinterlacerTests.cpp, строка 123 · function

```
void UE::MediaIOTests::TestDiscardDeinterlaceBottomFieldOrder(FAutomationTestBase & Test)
```

AST · строки 123–137

```
125 Объявляет — TArray<uint8> Buffer = CreateBuffer();
126 Объявляет — UE::MediaIOCore::FVideoFrame FrameInfo = MakeFrameInfo(Buffer);
128 Объявляет — UE::MediaIOCore::FDiscardDeinterlacer Deinterlacer(UE::MediaIOCore::FDeinterlacer::FOnAcquireSample_AnyThread::CreateLambda([]() { return MakeShared<FMediaIOCoreTextureSampleBase>(); }), EMediaIOInterlaceFieldOrder::BottomFieldFirst);
129 Объявляет — TArray<TSharedRef<FMediaIOCoreTextureSampleBase>> DeinterlacedSamples = Deinterlacer.Deinterlace(FrameInfo);
131 Вызывает Test.TestEqual(TEXT("One sample was created"), DeinterlacedSamples.Num(), 1)
132 Вызывает Test.TestEqual(TEXT("Sample is full height"), DeinterlacedSamples[0]->GetDim().Y, (int32)TestHeight)
134 Объявляет — uint8* Buffer1 = (uint8*)DeinterlacedSamples[0]->GetBuffer();
135 Вызывает Test.TestEqual(TEXT("First sample first line is correct"), *Buffer1, SECOND_LINE_VALUE)
136 Вызывает Test.TestEqual(TEXT("First sample Second line is correct"), *(Buffer1 + TestStride), SECOND_LINE_VALUE)
```

<a id="sym-456720"></a>

## UE::MediaIOTests::TestDiscardDeinterlaceBottomFieldOrder::__anon656806240402

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Tests/MediaIODeinterlacerTests.cpp, строка 128 · function

```
UE::MediaIOTests::TestDiscardDeinterlaceBottomFieldOrder::__anon656806240402()
```

Лямбда AST · строки 128–128

```
128 Захват лямбды — []
128 Возвращает MakeShared<FMediaIOCoreTextureSampleBase>()
```

<a id="sym-456721"></a>

## FMediaIODeinterlacerTests::Define

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Tests/MediaIODeinterlacerTests.cpp, строка 141 · function

```
DEFINE_SPEC (FMediaIODeinterlacerTests,"Plugins.MediaIO.Deinterlace",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)void FMediaIODeinterlacerTests::Define()
```

AST · строки 141–162

```
143 Вызывает It("BobDeinterlace", [this]() { UE::MediaIOTests::TestBobDeinterlace(*this); })
148 Вызывает It("BlendDeinterlace", [this]() { UE::MediaIOTests::TestBlendDeinterlace(*this); })
153 Вызывает It("DiscardDeinterlace", [this]() { UE::MediaIOTests::TestDiscardDeinterlace(*this); })
158 Вызывает It("DiscardDeinterlaceBottomFieldOrder", [this]() { UE::MediaIOTests::TestDiscardDeinterlaceBottomFieldOrder(*this); })
```

<a id="sym-456722"></a>

## FMediaIODeinterlacerTests::Define::__anon656806240502

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Tests/MediaIODeinterlacerTests.cpp, строка 144 · function

```
FMediaIODeinterlacerTests::Define::__anon656806240502()
```

Лямбда AST · строки 144–146

```
143 Захват лямбды — [this]
145 Вызывает UE::MediaIOTests::TestBobDeinterlace(*this)
```

<a id="sym-456723"></a>

## FMediaIODeinterlacerTests::Define::__anon656806240602

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Tests/MediaIODeinterlacerTests.cpp, строка 149 · function

```
FMediaIODeinterlacerTests::Define::__anon656806240602()
```

Лямбда AST · строки 149–151

```
148 Захват лямбды — [this]
150 Вызывает UE::MediaIOTests::TestBlendDeinterlace(*this)
```

<a id="sym-456724"></a>

## FMediaIODeinterlacerTests::Define::__anon656806240702

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Tests/MediaIODeinterlacerTests.cpp, строка 154 · function

```
FMediaIODeinterlacerTests::Define::__anon656806240702()
```

Лямбда AST · строки 154–156

```
153 Захват лямбды — [this]
155 Вызывает UE::MediaIOTests::TestDiscardDeinterlace(*this)
```

<a id="sym-456725"></a>

## FMediaIODeinterlacerTests::Define::__anon656806240802

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Private/Tests/MediaIODeinterlacerTests.cpp, строка 159 · function

```
FMediaIODeinterlacerTests::Define::__anon656806240802()
```

Лямбда AST · строки 159–161

```
158 Захват лямбды — [this]
160 Вызывает UE::MediaIOTests::TestDiscardDeinterlaceBottomFieldOrder(*this)
```

<a id="sym-456726"></a>

## UCaptureCardMediaSource::UCaptureCardMediaSource

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/CaptureCardMediaSource.h, строка 69 · prototype

```
UE_API UCaptureCardMediaSource::UCaptureCardMediaSource()
```

[Разбор связанной реализации](symbols-0457.md#sym-456054)

<a id="sym-456727"></a>

## UCaptureCardMediaSource::GetMediaOption

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/CaptureCardMediaSource.h, строка 119 · prototype

```
UE_API FString UCaptureCardMediaSource::GetMediaOption(const FName & Key,const FString & DefaultValue) const
```

[Разбор связанной реализации](symbols-0457.md#sym-456057)

<a id="sym-456728"></a>

## UCaptureCardMediaSource::GetMediaOption

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/CaptureCardMediaSource.h, строка 120 · prototype

```
UE_API int64 UCaptureCardMediaSource::GetMediaOption(const FName & Key,int64 DefaultValue) const
```

[Разбор связанной реализации](symbols-0457.md#sym-456055)

<a id="sym-456729"></a>

## UCaptureCardMediaSource::GetMediaOption

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/CaptureCardMediaSource.h, строка 121 · prototype

```
UE_API bool UCaptureCardMediaSource::GetMediaOption(const FName & Key,bool bDefaultValue) const
```

[Разбор связанной реализации](symbols-0457.md#sym-456058)

<a id="sym-456730"></a>

## UCaptureCardMediaSource::GetMediaOption

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/CaptureCardMediaSource.h, строка 122 · prototype

```
UE_API TSharedPtr<FDataContainer,ESPMode::ThreadSafe> UCaptureCardMediaSource::GetMediaOption(const FName & Key,const TSharedPtr<FDataContainer,ESPMode::ThreadSafe> & DefaultValue) const
```

Реализация для этой записи пока не установлена.

<a id="sym-456731"></a>

## UCaptureCardMediaSource::HasMediaOption

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/CaptureCardMediaSource.h, строка 123 · prototype

```
UE_API bool UCaptureCardMediaSource::HasMediaOption(const FName & Key) const
```

[Разбор связанной реализации](symbols-0457.md#sym-456059)

<a id="sym-456732"></a>

## UCaptureCardMediaSource::Serialize

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/CaptureCardMediaSource.h, строка 126 · prototype

```
UE_API void UCaptureCardMediaSource::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0457.md#sym-456060)

<a id="sym-456733"></a>

## UCaptureCardMediaSource::PostLoad

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/CaptureCardMediaSource.h, строка 127 · prototype

```
UE_API void UCaptureCardMediaSource::PostLoad()
```

[Разбор связанной реализации](symbols-0457.md#sym-456061)

<a id="sym-456734"></a>

## UCaptureCardMediaSource::CanEditChange

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/CaptureCardMediaSource.h, строка 129 · prototype

```
UE_API bool UCaptureCardMediaSource::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0457.md#sym-456062)

<a id="sym-456735"></a>

## UCaptureCardMediaSource::PostEditChangeChainProperty

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/CaptureCardMediaSource.h, строка 130 · prototype

```
UE_API void UCaptureCardMediaSource::PostEditChangeChainProperty(struct FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0457.md#sym-456063)

<a id="sym-456736"></a>

## UCaptureCardMediaSource::SetLastDetectedConfiguration

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/CaptureCardMediaSource.h, строка 137 · prototype

```
UE_API void UCaptureCardMediaSource::SetLastDetectedConfiguration(const FMediaIOConfiguration & InConfiguration)
```

[Разбор связанной реализации](symbols-0457.md#sym-456064)

Комментарий исходника

```
Cache the configuration the player auto-detected from the live signal so the editor's
Media Profile info panel can show the actual format instead of the stored default.
Game-thread only.
```

<a id="sym-456737"></a>

## UCaptureCardMediaSource::ClearLastDetectedConfiguration

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/CaptureCardMediaSource.h, строка 144 · prototype

```
UE_API void UCaptureCardMediaSource::ClearLastDetectedConfiguration()
```

[Разбор связанной реализации](symbols-0457.md#sym-456065)

Комментарий исходника

```
Drop the cached detected configuration. Called from a player's Close path so the panel
reverts to "Auto (no signal)" instead of showing stale R/F/S after disconnect.
Game-thread only.
```

<a id="sym-456738"></a>

## UCaptureCardMediaSource::HasLastDetectedConfiguration

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/CaptureCardMediaSource.h, строка 146 · function

```
bool UCaptureCardMediaSource::HasLastDetectedConfiguration() const
```

AST · строки 146–146

```
146 Возвращает bHasLastDetectedConfiguration
```

<a id="sym-456739"></a>

## UCaptureCardMediaSource::GetLastDetectedConfiguration

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/CaptureCardMediaSource.h, строка 147 · function

```
const FMediaIOConfiguration & UCaptureCardMediaSource::GetLastDetectedConfiguration() const
```

Границы Ctags · строки 147–147

```
147 Возвращает LastDetectedConfiguration
```

<a id="sym-456740"></a>

## UCaptureCardMediaSource::OnLastDetectedConfigurationChanged

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/CaptureCardMediaSource.h, строка 150 · function

```
FSimpleMulticastDelegate & UCaptureCardMediaSource::OnLastDetectedConfigurationChanged()
```

Границы Ctags · строки 150–150

```
150 Возвращает LastDetectedConfigurationChanged
```

<a id="sym-456741"></a>

## UFileMediaCapture::OnFrameCaptured_RenderingThread

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/FileMediaCapture.h, строка 21 · prototype

```
UE_API void UFileMediaCapture::OnFrameCaptured_RenderingThread(const FCaptureBaseData & InBaseData,TSharedPtr<FMediaCaptureUserData,ESPMode::ThreadSafe> InUserData,void * InBuffer,int32 Width,int32 Height,int32 BytesPerRow)
```

[Разбор связанной реализации](symbols-0457.md#sym-456067)

<a id="sym-456742"></a>

## UFileMediaCapture::InitializeCapture

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/FileMediaCapture.h, строка 22 · prototype

```
UE_API bool UFileMediaCapture::InitializeCapture()
```

[Разбор связанной реализации](symbols-0457.md#sym-456068)

<a id="sym-456743"></a>

## UFileMediaCapture::CacheMediaOutputValues

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/FileMediaCapture.h, строка 25 · prototype

```
UE_API void UFileMediaCapture::CacheMediaOutputValues()
```

[Разбор связанной реализации](symbols-0457.md#sym-456069)

<a id="sym-456744"></a>

## UFileMediaOutput::UFileMediaOutput

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/FileMediaOutput.h, строка 35 · prototype

```
UE_API UFileMediaOutput::UFileMediaOutput()
```

[Разбор связанной реализации](symbols-0457.md#sym-456071)

<a id="sym-456745"></a>

## UFileMediaOutput::Validate

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/FileMediaOutput.h, строка 72 · prototype

```
UE_API bool UFileMediaOutput::Validate(FString & FailureReason) const
```

[Разбор связанной реализации](symbols-0457.md#sym-456072)

<a id="sym-456746"></a>

## UFileMediaOutput::GetRequestedSize

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/FileMediaOutput.h, строка 73 · prototype

```
UE_API FIntPoint UFileMediaOutput::GetRequestedSize() const
```

[Разбор связанной реализации](symbols-0457.md#sym-456073)

<a id="sym-456747"></a>

## UFileMediaOutput::GetRequestedPixelFormat

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/FileMediaOutput.h, строка 74 · prototype

```
UE_API EPixelFormat UFileMediaOutput::GetRequestedPixelFormat() const
```

[Разбор связанной реализации](symbols-0457.md#sym-456074)

<a id="sym-456748"></a>

## UFileMediaOutput::GetConversionOperation

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/FileMediaOutput.h, строка 75 · prototype

```
UE_API EMediaCaptureConversionOperation UFileMediaOutput::GetConversionOperation(EMediaCaptureSourceType InSourceType) const
```

[Разбор связанной реализации](symbols-0457.md#sym-456075)

<a id="sym-456749"></a>

## UFileMediaOutput::GetDescriptionString

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/FileMediaOutput.h, строка 78 · prototype

```
FString UFileMediaOutput::GetDescriptionString() const
```

[Разбор связанной реализации](symbols-0457.md#sym-456076)

<a id="sym-456750"></a>

## UFileMediaOutput::GetDetailsPanelInfoElements

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/FileMediaOutput.h, строка 79 · prototype

```
void UFileMediaOutput::GetDetailsPanelInfoElements(TArray<FInfoElement> & OutInfoElements) const
```

[Разбор связанной реализации](symbols-0457.md#sym-456077)

<a id="sym-456751"></a>

## UFileMediaOutput::CreateMediaCaptureImpl

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/FileMediaOutput.h, строка 83 · prototype

```
UE_API UMediaCapture * UFileMediaOutput::CreateMediaCaptureImpl()
```

[Разбор связанной реализации](symbols-0457.md#sym-456078)

<a id="sym-456752"></a>

## IMediaIOCoreDeviceProvider::GetFName

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/IMediaIOCoreDeviceProvider.h, строка 15 · prototype

```
FName IMediaIOCoreDeviceProvider::GetFName()
```

Явное объявление · строки 15–15

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-456753"></a>

## IMediaIOCoreDeviceProvider::GetConnections

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/IMediaIOCoreDeviceProvider.h, строка 17 · prototype

```
TArray<FMediaIOConnection> IMediaIOCoreDeviceProvider::GetConnections() const
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-456754"></a>

## IMediaIOCoreDeviceProvider::GetConfigurations

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/IMediaIOCoreDeviceProvider.h, строка 18 · prototype

```
TArray<FMediaIOConfiguration> IMediaIOCoreDeviceProvider::GetConfigurations() const
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-456755"></a>

## IMediaIOCoreDeviceProvider::GetConfigurations

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/IMediaIOCoreDeviceProvider.h, строка 19 · prototype

```
TArray<FMediaIOConfiguration> IMediaIOCoreDeviceProvider::GetConfigurations(bool bAllowInput,bool bAllowOutput) const
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-456756"></a>

## IMediaIOCoreDeviceProvider::GetDevices

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/IMediaIOCoreDeviceProvider.h, строка 20 · prototype

```
TArray<FMediaIODevice> IMediaIOCoreDeviceProvider::GetDevices() const
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-456757"></a>

## IMediaIOCoreDeviceProvider::GetModes

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/IMediaIOCoreDeviceProvider.h, строка 21 · prototype

```
TArray<FMediaIOMode> IMediaIOCoreDeviceProvider::GetModes(const FMediaIODevice & InDevice,bool bInOutput) const
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-456758"></a>

## IMediaIOCoreDeviceProvider::GetInputConfigurations

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/IMediaIOCoreDeviceProvider.h, строка 22 · prototype

```
TArray<FMediaIOInputConfiguration> IMediaIOCoreDeviceProvider::GetInputConfigurations() const
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-456759"></a>

## IMediaIOCoreDeviceProvider::GetOutputConfigurations

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/IMediaIOCoreDeviceProvider.h, строка 23 · prototype

```
TArray<FMediaIOOutputConfiguration> IMediaIOCoreDeviceProvider::GetOutputConfigurations() const
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-456760"></a>

## IMediaIOCoreDeviceProvider::GetTimecodeConfigurations

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/IMediaIOCoreDeviceProvider.h, строка 24 · prototype

```
TArray<FMediaIOVideoTimecodeConfiguration> IMediaIOCoreDeviceProvider::GetTimecodeConfigurations() const
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-456761"></a>

## IMediaIOCoreDeviceProvider::GetDefaultConfiguration

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/IMediaIOCoreDeviceProvider.h, строка 26 · prototype

```
FMediaIOConfiguration IMediaIOCoreDeviceProvider::GetDefaultConfiguration() const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-456762"></a>

## IMediaIOCoreDeviceProvider::GetDefaultMode

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/IMediaIOCoreDeviceProvider.h, строка 27 · prototype

```
FMediaIOMode IMediaIOCoreDeviceProvider::GetDefaultMode() const
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-456763"></a>

## IMediaIOCoreDeviceProvider::GetDefaultInputConfiguration

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/IMediaIOCoreDeviceProvider.h, строка 28 · prototype

```
FMediaIOInputConfiguration IMediaIOCoreDeviceProvider::GetDefaultInputConfiguration() const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-456764"></a>

## IMediaIOCoreDeviceProvider::GetDefaultOutputConfiguration

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/IMediaIOCoreDeviceProvider.h, строка 29 · prototype

```
FMediaIOOutputConfiguration IMediaIOCoreDeviceProvider::GetDefaultOutputConfiguration() const
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-456765"></a>

## IMediaIOCoreDeviceProvider::GetDefaultTimecodeConfiguration

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/IMediaIOCoreDeviceProvider.h, строка 30 · prototype

```
FMediaIOVideoTimecodeConfiguration IMediaIOCoreDeviceProvider::GetDefaultTimecodeConfiguration() const
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-456766"></a>

## IMediaIOCoreDeviceProvider::CreateMediaSource

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/IMediaIOCoreDeviceProvider.h, строка 32 · function

```
UMediaSource * IMediaIOCoreDeviceProvider::CreateMediaSource(const FMediaIOConfiguration & InConfiguration,UObject * Outer) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 32–33

```
33 Возвращает nullptr
```

<a id="sym-456767"></a>

## IMediaIOCoreDeviceProvider::ToText

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/IMediaIOCoreDeviceProvider.h, строка 35 · prototype

```
UE_API FText IMediaIOCoreDeviceProvider::ToText(const FMediaIOConfiguration & InConfiguration,bool bInIsAutoDetected=false) const
```

[Разбор связанной реализации](symbols-0457.md#sym-456406)

<a id="sym-456768"></a>

## IMediaIOCoreDeviceProvider::ToText

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/IMediaIOCoreDeviceProvider.h, строка 36 · prototype

```
UE_API FText IMediaIOCoreDeviceProvider::ToText(const FMediaIOConnection & InConnection) const
```

[Разбор связанной реализации](symbols-0457.md#sym-456407)

<a id="sym-456769"></a>

## IMediaIOCoreDeviceProvider::ToText

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/IMediaIOCoreDeviceProvider.h, строка 37 · prototype

```
UE_API FText IMediaIOCoreDeviceProvider::ToText(const FMediaIODevice & InDevice) const
```

[Разбор связанной реализации](symbols-0457.md#sym-456408)

<a id="sym-456770"></a>

## IMediaIOCoreDeviceProvider::ToText

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/IMediaIOCoreDeviceProvider.h, строка 38 · prototype

```
UE_API FText IMediaIOCoreDeviceProvider::ToText(const FMediaIOMode & InMode) const
```

[Разбор связанной реализации](symbols-0457.md#sym-456409)

<a id="sym-456771"></a>

## IMediaIOCoreDeviceProvider::ToText

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/IMediaIOCoreDeviceProvider.h, строка 39 · prototype

```
UE_API FText IMediaIOCoreDeviceProvider::ToText(const FMediaIOInputConfiguration & InMode) const
```

[Разбор связанной реализации](symbols-0457.md#sym-456410)

<a id="sym-456772"></a>

## IMediaIOCoreDeviceProvider::ToText

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/IMediaIOCoreDeviceProvider.h, строка 40 · prototype

```
UE_API FText IMediaIOCoreDeviceProvider::ToText(const FMediaIOOutputConfiguration & InMode) const
```

[Разбор связанной реализации](symbols-0457.md#sym-456411)

<a id="sym-456773"></a>

## IMediaIOCoreDeviceProvider::GetTransportName

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/IMediaIOCoreDeviceProvider.h, строка 42 · prototype

```
UE_API FText IMediaIOCoreDeviceProvider::GetTransportName(EMediaIOTransportType InLinkType,EMediaIOQuadLinkTransportType InQuadLinkType)
```

[Разбор связанной реализации](symbols-0457.md#sym-456405)

<a id="sym-456774"></a>

## IMediaIOCoreDeviceProvider::ShowInputTransportInSelector

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/IMediaIOCoreDeviceProvider.h, строка 45 · function

```
bool IMediaIOCoreDeviceProvider::ShowInputTransportInSelector() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 45–45

```
45 Возвращает true
```

<a id="sym-456775"></a>

## IMediaIOCoreDeviceProvider::ShowOutputTransportInSelector

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/IMediaIOCoreDeviceProvider.h, строка 46 · function

```
bool IMediaIOCoreDeviceProvider::ShowOutputTransportInSelector() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 46–46

```
46 Возвращает true
```

<a id="sym-456776"></a>

## IMediaIOCoreDeviceProvider::ShowInputKeyInSelector

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/IMediaIOCoreDeviceProvider.h, строка 47 · function

```
bool IMediaIOCoreDeviceProvider::ShowInputKeyInSelector() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 47–47

```
47 Возвращает true
```

<a id="sym-456777"></a>

## IMediaIOCoreDeviceProvider::ShowOutputKeyInSelector

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/IMediaIOCoreDeviceProvider.h, строка 48 · function

```
bool IMediaIOCoreDeviceProvider::ShowOutputKeyInSelector() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 48–48

```
48 Возвращает true
```

<a id="sym-456778"></a>

## IMediaIOCoreDeviceProvider::ShowReferenceInSelector

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/IMediaIOCoreDeviceProvider.h, строка 49 · function

```
bool IMediaIOCoreDeviceProvider::ShowReferenceInSelector() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 49–49

```
49 Возвращает true
```

<a id="sym-456779"></a>

## IMediaIOCoreHardwareSync::IsValid

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/IMediaIOCoreHardwareSync.h, строка 13 · prototype

```
bool IMediaIOCoreHardwareSync::IsValid() const
```

Явное объявление · строки 13–13

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-456780"></a>

## IMediaIOCoreHardwareSync::WaitVSync

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/IMediaIOCoreHardwareSync.h, строка 16 · prototype

```
bool IMediaIOCoreHardwareSync::WaitVSync()
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-456781"></a>

## IMediaIOCoreHardwareSync::~IMediaIOCoreHardwareSync

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/IMediaIOCoreHardwareSync.h, строка 20 · prototype

```
IMediaIOCoreHardwareSync::~IMediaIOCoreHardwareSync()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-456782"></a>

## IMediaIOCoreModule::IsAvailable

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/IMediaIOCoreModule.h, строка 19 · prototype

```
UE_API bool IMediaIOCoreModule::IsAvailable()
```

[Разбор связанной реализации](symbols-0457.md#sym-456431)

<a id="sym-456783"></a>

## IMediaIOCoreModule::Get

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/IMediaIOCoreModule.h, строка 20 · prototype

```
UE_API IMediaIOCoreModule & IMediaIOCoreModule::Get()
```

[Разбор связанной реализации](symbols-0457.md#sym-456432)

<a id="sym-456784"></a>

## IMediaIOCoreModule::RegisterDeviceProvider

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/IMediaIOCoreModule.h, строка 23 · prototype

```
void IMediaIOCoreModule::RegisterDeviceProvider(IMediaIOCoreDeviceProvider * InProvider)
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-456785"></a>

## IMediaIOCoreModule::UnregisterDeviceProvider

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/IMediaIOCoreModule.h, строка 24 · prototype

```
void IMediaIOCoreModule::UnregisterDeviceProvider(IMediaIOCoreDeviceProvider * InProvider)
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-456786"></a>

## IMediaIOCoreModule::GetDeviceProvider

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/IMediaIOCoreModule.h, строка 25 · prototype

```
IMediaIOCoreDeviceProvider * IMediaIOCoreModule::GetDeviceProvider(FName InProviderName)
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-456787"></a>

## IMediaIOCoreModule::GetDeviceProviders

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/IMediaIOCoreModule.h, строка 26 · prototype

```
TConstArrayView<IMediaIOCoreDeviceProvider * > IMediaIOCoreModule::GetDeviceProviders() const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-456788"></a>

## FMediaCaptureOptions::FMediaCaptureOptions

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 181 · prototype

```
UE_API FMediaCaptureOptions::FMediaCaptureOptions()
```

[Разбор связанной реализации](symbols-0457.md#sym-456085)

<a id="sym-456789"></a>

## FMediaCaptureOptions::PostSerialize

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 184 · prototype

```
UE_API void FMediaCaptureOptions::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-0457.md#sym-456086)

<a id="sym-456790"></a>

## FMediaCaptureOptions::GetColorConversionSettingsString

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 187 · prototype

```
UE_API FString FMediaCaptureOptions::GetColorConversionSettingsString() const
```

[Разбор связанной реализации](symbols-0457.md#sym-456087)

Комментарий исходника

```
Gets the string version of ColorConversionSettings
```

<a id="sym-456791"></a>

## FMediaCaptureTransform::GetRotationValue

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 294 · prototype

```
UE_API float FMediaCaptureTransform::GetRotationValue(bool bInDegrees=false) const
```

[Разбор связанной реализации](symbols-0457.md#sym-456088)

<a id="sym-456792"></a>

## FMediaCaptureTransform::GetScaleValue

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 295 · prototype

```
UE_API FVector2f FMediaCaptureTransform::GetScaleValue() const
```

[Разбор связанной реализации](symbols-0457.md#sym-456089)

<a id="sym-456793"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 300 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FMediaCaptureStateChangedSignature)
```

Явное объявление · строки 300–300

```
Объявляет многоадресный делегат. Аргументы объявления — (FMediaCaptureStateChangedSignature). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-456794"></a>

## DECLARE_MULTICAST_DELEGATE

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 301 · prototype

```
DECLARE_MULTICAST_DELEGATE(FMediaCaptureStateChangedSignatureNative)
```

Явное объявление · строки 301–301

```
Объявляет многоадресный делегат. Аргументы объявления — (FMediaCaptureStateChangedSignatureNative). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-456795"></a>

## UMediaCapture::UMediaCapture

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 316 · prototype

```
UE_API UMediaCapture::UMediaCapture()
```

[Разбор связанной реализации](symbols-0457.md#sym-456090)

<a id="sym-456796"></a>

## UMediaCapture::~UMediaCapture

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 319 · prototype

```
UE_API UMediaCapture::~UMediaCapture()
```

[Разбор связанной реализации](symbols-0457.md#sym-456091)

Комментарий исходника

```
Default constructor / destructor to use forward declared uniqueptr
```

<a id="sym-456797"></a>

## UMediaCapture::CaptureSceneViewport

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 329 · prototype

```
UE_API bool UMediaCapture::CaptureSceneViewport(TSharedPtr<FSceneViewport> & SceneViewport,FMediaCaptureOptions CaptureOptions)
```

[Разбор связанной реализации](symbols-0457.md#sym-456096)

Комментарий исходника

```
Stop the actual capture if there is one.
Then start the capture of a SceneViewport.
If the SceneViewport is destroyed, the capture will stop.
The SceneViewport needs to be of the same size and have the same pixel format as requested by the media output.
@note make sure the size of the SceneViewport doesn't change during capture.
@return True if the capture was successfully started
```

<a id="sym-456798"></a>

## UMediaCapture::CaptureRHITexture

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 337 · prototype

```
UE_API bool UMediaCapture::CaptureRHITexture(const FRHICaptureResourceDescription & ResourceDescription,FMediaCaptureOptions CaptureOptions)
```

[Разбор связанной реализации](symbols-0457.md#sym-456097)

Комментарий исходника

```
Stop the actual capture if there is one.
Then start a capture for a RHI resource.
@note For this to work, it is expected that CaptureImmediate_RenderThread is called periodically with the resource to capture.
@return True if the capture was successfully initialize
```

<a id="sym-456799"></a>

## UMediaCapture::CaptureActiveSceneViewport

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 348 · prototype

```
UE_API bool UMediaCapture::CaptureActiveSceneViewport(FMediaCaptureOptions CaptureOptions)
```

[Разбор связанной реализации](symbols-0457.md#sym-456095)

Комментарий исходника

```
Stop the current capture if there is one.
Then find and capture every frame from active SceneViewport.
It can only find a SceneViewport when you play in Standalone or in "New Editor Window PIE".
If the active SceneViewport is destroyed, the capture will stop.
The SceneViewport needs to be of the same size and have the same pixel format as requested by the media output.
@return True if the capture was successfully started
```

<a id="sym-456800"></a>

## UMediaCapture::CaptureTextureRenderTarget2D

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 357 · prototype

```
UE_API bool UMediaCapture::CaptureTextureRenderTarget2D(UTextureRenderTarget2D * RenderTarget,FMediaCaptureOptions CaptureOptions)
```

[Разбор связанной реализации](symbols-0457.md#sym-456098)

Комментарий исходника

```
Stop the actual capture if there is one.
Then capture every frame for a TextureRenderTarget2D.
The TextureRenderTarget2D needs to be of the same size and have the same pixel format as requested by the media output.
@return True if the capture was successfully started
```

<a id="sym-456801"></a>

## UMediaCapture::CaptureMediaTexture

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 366 · prototype

```
UE_API bool UMediaCapture::CaptureMediaTexture(UMediaTexture * InMediaTexture,FMediaCaptureOptions CaptureOptions,float Rotation,const FVector2f & Scale)
```

[Разбор связанной реализации](symbols-0457.md#sym-456099)

Комментарий исходника

```
Stop the actual capture if there is one.
Then capture every frame for a MediaTexture.
The MediaTexture needs to be of the same size and have the same pixel format as requested by the media output.
@return True if the capture was successfully started
```

<a id="sym-456802"></a>

## UMediaCapture::UpdateSceneViewport

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 375 · prototype

```
UE_API bool UMediaCapture::UpdateSceneViewport(TSharedPtr<FSceneViewport> & SceneViewport)
```

[Разбор связанной реализации](symbols-0457.md#sym-456113)

Комментарий исходника

```
Update the current capture with a SceneViewport.
If the SceneViewport is destroyed, the capture will stop.
The SceneViewport needs to be of the same size and have the same pixel format as requested by the media output.
@note make sure the size of the SceneViewport doesn't change during capture.
@return Return true if the capture was successfully updated. If false is returned, the capture was stopped.
```

<a id="sym-456803"></a>

## UMediaCapture::UpdateTextureRenderTarget2D

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 383 · prototype

```
UE_API bool UMediaCapture::UpdateTextureRenderTarget2D(UTextureRenderTarget2D * RenderTarget)
```

[Разбор связанной реализации](symbols-0457.md#sym-456114)

Комментарий исходника

```
Update the current capture with every frame for a TextureRenderTarget2D.
The TextureRenderTarget2D needs to be of the same size and have the same pixel format as requested by the media output.
@return Return true if the capture was successfully updated. If false is returned, the capture was stopped.
```

<a id="sym-456804"></a>

## UMediaCapture::TryCaptureImmediate_RenderThread

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 389 · prototype

```
UE_API bool UMediaCapture::TryCaptureImmediate_RenderThread(FRDGBuilder & GraphBuilder,FRHITexture * InSourceTexture,FIntRect SourceViewRect=FIntRect (0,0,0,0))
```

[Разбор связанной реализации](symbols-0457.md#sym-456124)

Комментарий исходника

```
Captures a resource immediately from the render thread. Used in RHI_RESOURCE capture mode 
@return Return true if the capture was successfully processed.
```

<a id="sym-456805"></a>

## UMediaCapture::TryCaptureImmediate_RenderThread

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 390 · prototype

```
UE_API bool UMediaCapture::TryCaptureImmediate_RenderThread(FRDGBuilder & GraphBuilder,FRDGTextureRef InSourceTextureRef,FIntRect SourceViewRect=FIntRect (0,0,0,0))
```

[Разбор связанной реализации](symbols-0457.md#sym-456126)

<a id="sym-456806"></a>

## UMediaCapture::CaptureImmediate_RenderThread

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 393 · prototype

```
UE_API void UMediaCapture::CaptureImmediate_RenderThread(FRDGBuilder & GraphBuilder,FRHITexture * InSourceTexture,FIntRect SourceViewRect=FIntRect (0,0,0,0))
```

[Разбор связанной реализации](symbols-0457.md#sym-456123)

<a id="sym-456807"></a>

## UMediaCapture::CaptureImmediate_RenderThread

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 396 · prototype

```
UE_API void UMediaCapture::CaptureImmediate_RenderThread(FRDGBuilder & GraphBuilder,FRDGTextureRef InSourceTextureRef,FIntRect SourceViewRect=FIntRect (0,0,0,0))
```

[Разбор связанной реализации](symbols-0457.md#sym-456125)

<a id="sym-456808"></a>

## UMediaCapture::StopCapture

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 403 · prototype

```
UE_API void UMediaCapture::StopCapture(bool bAllowPendingFrameToBeProcess)
```

[Разбор связанной реализации](symbols-0457.md#sym-456115)

Комментарий исходника

```
Stop the previous requested capture.
@param bAllowPendingFrameToBeProcess	Keep copying the pending frames asynchronously or stop immediately without copying the pending frames.
```

<a id="sym-456809"></a>

## UMediaCapture::StopCapture_Callback

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 410 · prototype

```
UE_API void UMediaCapture::StopCapture_Callback(bool bAllowPendingFrameToBeProcess,FSimpleDelegate Callback)
```

[Разбор связанной реализации](symbols-0457.md#sym-456116)

Комментарий исходника

```
Implementation of StopCapture that allows providing a callback that's invoked when the capture has completely stopped.
Some capture implementations (ie. Aja), need a few frames to completely stop the capture, so this method can be used
to act when the underlying SDK is done shutting down.
```

<a id="sym-456810"></a>

## UMediaCapture::GetState

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 414 · function

```
EMediaCaptureState UMediaCapture::GetState() const
```

AST · строки 414–414

```
414 Возвращает MediaState
```

<a id="sym-456811"></a>

## UMediaCapture::SetMediaOutput

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 418 · prototype

```
UE_API void UMediaCapture::SetMediaOutput(UMediaOutput * InMediaOutput)
```

[Разбор связанной реализации](symbols-0457.md#sym-456121)

Комментарий исходника

```
Set the media output. Can only be set when the capture is stopped.
```

<a id="sym-456812"></a>

## UMediaCapture::SetCaptureAudioDevice

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 421 · prototype

```
UE_API bool UMediaCapture::SetCaptureAudioDevice(const FAudioDeviceHandle & InAudioDeviceHandle)
```

[Разбор связанной реализации](symbols-0457.md#sym-456122)

Комментарий исходника

```
Set the audio device to capture.
```

<a id="sym-456813"></a>

## UMediaCapture::GetCaptureAudioDevice

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 424 · function

```
const FAudioDeviceHandle & UMediaCapture::GetCaptureAudioDevice() const
```

Границы Ctags · строки 424–424

```
424 Возвращает AudioDeviceHandle
```

<a id="sym-456814"></a>

## UMediaCapture::GetDesiredSize

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 428 · function

```
FIntPoint UMediaCapture::GetDesiredSize() const
```

AST · строки 428–428

```
428 Возвращает DesiredSize
```

<a id="sym-456815"></a>

## UMediaCapture::GetDesiredPixelFormat

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 432 · function

```
EPixelFormat UMediaCapture::GetDesiredPixelFormat() const
```

AST · строки 432–432

```
432 Возвращает DesiredPixelFormat
```

<a id="sym-456816"></a>

## UMediaCapture::GetDesiredCaptureOptions

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 435 · function

```
const FMediaCaptureOptions & UMediaCapture::GetDesiredCaptureOptions() const
```

Границы Ctags · строки 435–435

```
435 Возвращает DesiredCaptureOptions
```

<a id="sym-456817"></a>

## UMediaCapture::HasFinishedProcessing

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 438 · prototype

```
UE_API bool UMediaCapture::HasFinishedProcessing() const
```

[Разбор связанной реализации](symbols-0457.md#sym-456146)

Комментарий исходника

```
Check whether this capture has any processing left to do.
```

<a id="sym-456818"></a>

## UMediaCapture::SetValidSourceGPUMask

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 445 · prototype

```
UE_API void UMediaCapture::SetValidSourceGPUMask(FRHIGPUMask GPUMask)
```

[Разбор связанной реализации](symbols-0457.md#sym-456147)

Комментарий исходника

```
Set the valid GPU mask of the source buffer/texture being captured. Can be called from any thread.
```

<a id="sym-456819"></a>

## UMediaCapture::IsOutputSynchronizationSupported

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 457 · function

```
bool UMediaCapture::IsOutputSynchronizationSupported() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 457–457

```
457 Возвращает false
```

<a id="sym-456820"></a>

## UMediaCapture::SetFixedViewportSize

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 467 · prototype

```
UE_API void UMediaCapture::SetFixedViewportSize(TSharedPtr<FSceneViewport> InSceneViewport,FIntPoint InSize)
```

[Разбор связанной реализации](symbols-0457.md#sym-456136)

<a id="sym-456821"></a>

## UMediaCapture::ResetFixedViewportSize

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 468 · prototype

```
UE_API void UMediaCapture::ResetFixedViewportSize(TSharedPtr<FSceneViewport> InViewport,bool bInFlushRenderingCommands)
```

[Разбор связанной реализации](symbols-0457.md#sym-456137)

<a id="sym-456822"></a>

## UMediaCapture::PostInitializeCaptureViewport

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 471 · function

```
bool UMediaCapture::PostInitializeCaptureViewport(TSharedPtr<FSceneViewport> & InSceneViewport)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 471–471

```
471 Возвращает true
```

<a id="sym-456823"></a>

## UMediaCapture::PostInitializeCaptureRenderTarget

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 474 · function

```
bool UMediaCapture::PostInitializeCaptureRenderTarget(UTextureRenderTarget2D * InRenderTarget)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 474–474

```
474 Возвращает true
```

<a id="sym-456824"></a>

## UMediaCapture::PostInitializeCaptureRHIResource

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 477 · function

```
bool UMediaCapture::PostInitializeCaptureRHIResource(const FRHICaptureResourceDescription & InResourceDescription)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 477–477

```
477 Возвращает true
```

<a id="sym-456825"></a>

## UMediaCapture::PostInitializeCaptureMediaTexture

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 480 · function

```
bool UMediaCapture::PostInitializeCaptureMediaTexture(UMediaTexture * InMediaTexture)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 480–480

```
480 Возвращает true
```

<a id="sym-456826"></a>

## UMediaCapture::UpdateSceneViewportImpl

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 482 · function

```
bool UMediaCapture::UpdateSceneViewportImpl(TSharedPtr<FSceneViewport> & InSceneViewport)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 482–482

```
482 Возвращает true
```

<a id="sym-456827"></a>

## UMediaCapture::UpdateRenderTargetImpl

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 483 · function

```
bool UMediaCapture::UpdateRenderTargetImpl(UTextureRenderTarget2D * InRenderTarget)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 483–483

```
483 Возвращает true
```

<a id="sym-456828"></a>

## UMediaCapture::UpdateMediaTextureImpl

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 484 · function

```
bool UMediaCapture::UpdateMediaTextureImpl(UMediaTexture * InMediaTexture)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 484–484

```
484 Возвращает true
```

<a id="sym-456829"></a>

## UMediaCapture::UpdateAudioDeviceImpl

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 485 · function

```
bool UMediaCapture::UpdateAudioDeviceImpl(const FAudioDeviceHandle & InAudioDeviceHandle)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 485–485

```
485 Возвращает true
```

<a id="sym-456830"></a>

## UMediaCapture::GetRGBToYUVConversionMatrix

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 491 · prototype

```
UE_API const FMatrix & UMediaCapture::GetRGBToYUVConversionMatrix() const
```

[Разбор связанной реализации](symbols-0457.md#sym-456138)

Комментарий исходника

```
Get the RGB to YUV Conversion Matrix, should be overriden for media outputs that support different color gamuts (ie. BT 2020).
Will default to returning the RGBToYUV Rec709 matrix.
```

<a id="sym-456831"></a>

## UMediaCapture::GetSupportedRgbaSwizzleFormats

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 493 · prototype

```
UE_API const TSet<EPixelFormat> & UMediaCapture::GetSupportedRgbaSwizzleFormats()
```

[Разбор связанной реализации](symbols-0457.md#sym-456092)

<a id="sym-456832"></a>

## UMediaCapture::GetMediaOutputName

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 496 · function

```
FString UMediaCapture::GetMediaOutputName() const
```

AST · строки 496–499

```
498 Возвращает MediaOutputName
```

<a id="sym-456833"></a>

## UMediaCapture::BeginDestroy

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 503 · prototype

```
UE_API void UMediaCapture::BeginDestroy()
```

[Разбор связанной реализации](symbols-0457.md#sym-456093)

Комментарий исходника

```
~ UObject interface
```

<a id="sym-456834"></a>

## UMediaCapture::GetDesc

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 504 · prototype

```
UE_API FString UMediaCapture::GetDesc()
```

[Разбор связанной реализации](symbols-0457.md#sym-456094)

<a id="sym-456835"></a>

## UMediaCapture::IsReadyToOutput

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 508 · function

```
bool UMediaCapture::IsReadyToOutput() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 508–508

```
508 Возвращает true
```

<a id="sym-456836"></a>

## UMediaCapture::ValidateMediaOutput

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 511 · prototype

```
UE_API bool UMediaCapture::ValidateMediaOutput() const
```

[Разбор связанной реализации](symbols-0457.md#sym-456154)

Комментарий исходника

```
~ UMediaCapture interface
```

<a id="sym-456837"></a>

## UMediaCapture::CaptureSceneViewportImpl

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 514 · prototype

```
UE_API bool UMediaCapture::CaptureSceneViewportImpl(TSharedPtr<FSceneViewport> & InSceneViewport)
```

[Разбор связанной реализации](symbols-0457.md#sym-456155)

<a id="sym-456838"></a>

## UMediaCapture::CaptureRenderTargetImpl

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 517 · prototype

```
UE_API bool UMediaCapture::CaptureRenderTargetImpl(UTextureRenderTarget2D * InRenderTarget)
```

[Разбор связанной реализации](symbols-0457.md#sym-456156)

<a id="sym-456839"></a>

## UMediaCapture::InitializeCapture

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 520 · prototype

```
bool UMediaCapture::InitializeCapture()
```

Явное объявление · строки 520–520

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-456840"></a>

## UMediaCapture::StopCaptureImpl

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 522 · function

```
void UMediaCapture::StopCaptureImpl(bool bAllowPendingFrameToBeProcess)
```

AST · строки 522–522

```
522 Пустое тело функции.
```

<a id="sym-456841"></a>

## UMediaCapture::SupportsStopCapture_Future

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 525 · function

```
bool UMediaCapture::SupportsStopCapture_Future() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 525–525

```
525 Возвращает false
```

<a id="sym-456842"></a>

## UMediaCapture::StopCapture_Future

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 532 · function

```
TFuture<void> UMediaCapture::StopCapture_Future()
```

AST · строки 532–536

```
534 Вызывает ensureMsgf(false, TEXT("Attempted to call StopCapture_Future without checking if the implementation supports it via SupportsStopCapture_Future."))
535 Возвращает MakeFulfilledPromise<void>().GetFuture()
```

<a id="sym-456843"></a>

## UMediaCapture::PostCaptureCleanupImpl

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 542 · function

```
void UMediaCapture::PostCaptureCleanupImpl()
```

AST · строки 542–544

```
543 Пустое тело функции.
```

<a id="sym-456844"></a>

## UMediaCapture::LockDMATexture_RenderThread

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 547 · function

```
void UMediaCapture::LockDMATexture_RenderThread(FTextureRHIRef InTexture)
```

AST · строки 547–547

```
547 Пустое тело функции.
```

<a id="sym-456845"></a>

## UMediaCapture::UnlockDMATexture_RenderThread

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 548 · function

```
void UMediaCapture::UnlockDMATexture_RenderThread(FTextureRHIRef InTexture)
```

AST · строки 548–548

```
548 Пустое тело функции.
```

<a id="sym-456846"></a>

## UMediaCapture::SupportsAnyThreadCapture

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 551 · function

```
bool UMediaCapture::SupportsAnyThreadCapture() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 551–554

```
553 Возвращает false
```

<a id="sym-456847"></a>

## UMediaCapture::SupportsAutoRestart

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 557 · function

```
bool UMediaCapture::SupportsAutoRestart() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 557–560

```
559 Возвращает false
```

<a id="sym-456848"></a>

## UMediaCapture::GetCaptureFrameUserData_GameThread

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 579 · function

```
TSharedPtr<FMediaCaptureUserData,ESPMode::ThreadSafe> UMediaCapture::GetCaptureFrameUserData_GameThread()
```

AST · строки 579–579

```
579 Возвращает TSharedPtr<FMediaCaptureUserData, ESPMode::ThreadSafe>()
```

<a id="sym-456849"></a>

## UMediaCapture::ShouldCaptureRHITexture

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 582 · function

```
bool UMediaCapture::ShouldCaptureRHITexture() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 582–582

```
582 Возвращает false
```

<a id="sym-456850"></a>

## UMediaCapture::ShouldCaptureRHIResource

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 585 · function

```
bool UMediaCapture::ShouldCaptureRHIResource() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 585–585

```
585 Возвращает false
```

<a id="sym-456851"></a>

## UMediaCapture::ShouldCaptureThisFrame

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 588 · function

```
bool UMediaCapture::ShouldCaptureThisFrame(const FCaptureBaseData & InBaseData) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 588–588

```
588 Возвращает true
```

<a id="sym-456852"></a>

## UMediaCapture::BeforeFrameCaptured_RenderingThread

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 591 · function

```
void UMediaCapture::BeforeFrameCaptured_RenderingThread(const FCaptureBaseData & InBaseData,TSharedPtr<FMediaCaptureUserData,ESPMode::ThreadSafe> InUserData,FTextureRHIRef InTexture)
```

AST · строки 591–591

```
591 Пустое тело функции.
```

<a id="sym-456853"></a>

## UMediaCapture::BeforeFrameCaptured_RenderingThread

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 594 · function

```
void UMediaCapture::BeforeFrameCaptured_RenderingThread(const FCaptureBaseData & InBaseData,TSharedPtr<FMediaCaptureUserData,ESPMode::ThreadSafe> InUserData,FBufferRHIRef InBuffer)
```

AST · строки 594–594

```
594 Пустое тело функции.
```

<a id="sym-456854"></a>

## UMediaCapture::OnFrameCaptured_RenderingThread

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 601 · function

```
void UMediaCapture::OnFrameCaptured_RenderingThread(const FCaptureBaseData & InBaseData,TSharedPtr<FMediaCaptureUserData,ESPMode::ThreadSafe> InUserData,void * InBuffer,int32 Width,int32 Height,int32 BytesPerRow)
```

AST · строки 601–601

```
601 Пустое тело функции.
```

<a id="sym-456855"></a>

## UMediaCapture::OnFrameCaptured_AnyThread

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 619 · function

```
void UMediaCapture::OnFrameCaptured_AnyThread(const FCaptureBaseData & InBaseData,TSharedPtr<FMediaCaptureUserData,ESPMode::ThreadSafe> InUserData,const FMediaCaptureResourceData & InResourceData)
```

AST · строки 619–619

```
619 Пустое тело функции.
```

<a id="sym-456856"></a>

## UMediaCapture::OnRHITextureCaptured_RenderingThread

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 622 · function

```
void UMediaCapture::OnRHITextureCaptured_RenderingThread(const FCaptureBaseData & InBaseData,TSharedPtr<FMediaCaptureUserData,ESPMode::ThreadSafe> InUserData,FTextureRHIRef InTexture)
```

AST · строки 622–622

```
622 Пустое тело функции.
```

<a id="sym-456857"></a>

## UMediaCapture::OnRHIResourceCaptured_RenderingThread

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 629 · function

```
void UMediaCapture::OnRHIResourceCaptured_RenderingThread(FRHICommandListImmediate & RHICmdList,const FCaptureBaseData & InBaseData,TSharedPtr<FMediaCaptureUserData,ESPMode::ThreadSafe> InUserData,FTextureRHIRef InTexture)
```

AST · строки 629–629

```
629 Пустое тело функции.
```

<a id="sym-456858"></a>

## UMediaCapture::OnRHIResourceCaptured_RenderingThread

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 630 · function

```
void UMediaCapture::OnRHIResourceCaptured_RenderingThread(FRHICommandListImmediate & RHICmdList,const FCaptureBaseData & InBaseData,TSharedPtr<FMediaCaptureUserData,ESPMode::ThreadSafe> InUserData,FBufferRHIRef InBuffer)
```

AST · строки 630–630

```
630 Пустое тело функции.
```

<a id="sym-456859"></a>

## UMediaCapture::OnRHIResourceCaptured_AnyThread

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 636 · function

```
void UMediaCapture::OnRHIResourceCaptured_AnyThread(const FCaptureBaseData & InBaseData,TSharedPtr<FMediaCaptureUserData,ESPMode::ThreadSafe> InUserData,FTextureRHIRef InTexture)
```

AST · строки 636–636

```
636 Пустое тело функции.
```

<a id="sym-456860"></a>

## UMediaCapture::OnRHIResourceCaptured_AnyThread

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 637 · function

```
void UMediaCapture::OnRHIResourceCaptured_AnyThread(const FCaptureBaseData & InBaseData,TSharedPtr<FMediaCaptureUserData,ESPMode::ThreadSafe> InUserData,FBufferRHIRef InBuffer)
```

AST · строки 637–637

```
637 Пустое тело функции.
```

<a id="sym-456861"></a>

## UMediaCapture::OnCustomCapture_RenderingThread

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 646 · function

```
void UMediaCapture::OnCustomCapture_RenderingThread(FRDGBuilder & GraphBuilder,const FCaptureBaseData & InBaseData,TSharedPtr<FMediaCaptureUserData,ESPMode::ThreadSafe> InUserData,FRDGTextureRef InSourceTexture,FRDGTextureRef OutputTexture,const FRHICopyTextureInfo & CopyInfo,FVector2D CropU,FVector2D CropV)
```

AST · строки 646–648

```
647 Пустое тело функции.
```

<a id="sym-456862"></a>

## UMediaCapture::OnCustomCapture_RenderingThread

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 657 · function

```
void UMediaCapture::OnCustomCapture_RenderingThread(FRDGBuilder & GraphBuilder,const FCaptureBaseData & InBaseData,TSharedPtr<FMediaCaptureUserData,ESPMode::ThreadSafe> InUserData,FRDGTextureRef InSourceTexture,FRDGBufferRef OutputBuffer,const FRHICopyTextureInfo & CopyInfo,FVector2D CropU,FVector2D CropV)
```

AST · строки 657–659

```
658 Пустое тело функции.
```

<a id="sym-456863"></a>

## UMediaCapture::GetCustomOutputSize

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 662 · function

```
FIntPoint UMediaCapture::GetCustomOutputSize(const FIntPoint & InSize) const
```

AST · строки 662–665

```
664 Возвращает InSize
```

<a id="sym-456864"></a>

## UMediaCapture::GetCustomOutputPixelFormat

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 668 · function

```
EPixelFormat UMediaCapture::GetCustomOutputPixelFormat(const EPixelFormat & InPixelFormat) const
```

AST · строки 668–671

```
670 Возвращает InPixelFormat
```

<a id="sym-456865"></a>

## UMediaCapture::GetCustomOutputResourceType

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 674 · function

```
EMediaCaptureResourceType UMediaCapture::GetCustomOutputResourceType() const
```

AST · строки 674–677

```
676 Возвращает DesiredOutputResourceType
```

<a id="sym-456866"></a>

## UMediaCapture::GetCustomBufferDescription

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 680 · function

```
FRDGBufferDesc UMediaCapture::GetCustomBufferDescription(const FIntPoint & InDesiredSize) const
```

AST · строки 680–683

```
682 Возвращает DesiredOutputBufferDescription
```

<a id="sym-456867"></a>

## UMediaCapture::GetOutputTextureFlags

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 689 · function

```
ETextureCreateFlags UMediaCapture::GetOutputTextureFlags() const
```

AST · строки 689–692

```
691 Возвращает TexCreate_Shared | TexCreate_RenderTargetable | TexCreate_UAV
```

<a id="sym-456868"></a>

## UMediaCapture::WaitForGPU

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 695 · function

```
void UMediaCapture::WaitForGPU(FRHITexture * InRHITexture)
```

Границы Ctags · строки 695–695

```
695 Пустое тело функции.
```

<a id="sym-456869"></a>

## UMediaCapture::GetTextureRenderTarget

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 698 · prototype

```
UE_API UTextureRenderTarget2D * UMediaCapture::GetTextureRenderTarget() const
```

[Разбор связанной реализации](symbols-0457.md#sym-456128)

<a id="sym-456870"></a>

## UMediaCapture::GetCapturingSceneViewport

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 699 · prototype

```
UE_API TSharedPtr<FSceneViewport> UMediaCapture::GetCapturingSceneViewport() const
```

[Разбор связанной реализации](symbols-0457.md#sym-456129)

<a id="sym-456871"></a>

## UMediaCapture::GetCaptureSourceType

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 700 · prototype

```
UE_API FString UMediaCapture::GetCaptureSourceType() const
```

[Разбор связанной реализации](symbols-0457.md#sym-456130)

<a id="sym-456872"></a>

## UMediaCapture::SetState

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 701 · prototype

```
UE_API void UMediaCapture::SetState(EMediaCaptureState InNewState)
```

[Разбор связанной реализации](symbols-0457.md#sym-456131)

<a id="sym-456873"></a>

## UMediaCapture::RestartCapture

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 702 · prototype

```
UE_API void UMediaCapture::RestartCapture()
```

[Разбор связанной реализации](symbols-0457.md#sym-456133)

<a id="sym-456874"></a>

## UMediaCapture::GetConversionOperation

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 703 · function

```
EMediaCaptureConversionOperation UMediaCapture::GetConversionOperation() const
```

AST · строки 703–703

```
703 Возвращает ConversionOperation
```

<a id="sym-456875"></a>

## UMediaCapture::UseExperimentalScheduling

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 709 · prototype

```
UE_API bool UMediaCapture::UseExperimentalScheduling() const
```

[Разбор связанной реализации](symbols-0457.md#sym-456109)

Комментарий исходника

```
Whether capture should be done using experimental scheduling.
Experimental scheduling means that readback is started on the render thread but we don't block on the game thread if it hasn't been completed by the next frame.
```

<a id="sym-456876"></a>

## UMediaCapture::GetAnalyticsEventPrefix

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 713 · function

```
UE_API FString UMediaCapture::GetAnalyticsEventPrefix() const
```

Возвращает результат TEXT с аргументами "MediaFramework.MediaCapture". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 713–713

```
713 Возвращает TEXT("MediaFramework.MediaCapture")
```

<a id="sym-456877"></a>

## UMediaCapture::GetAnalyticsEventAttributes

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 716 · prototype

```
UE_API void UMediaCapture::GetAnalyticsEventAttributes(const FString & EventName,TArray<FAnalyticsEventAttribute> & InOutAttributes) const
```

[Разбор связанной реализации](symbols-0457.md#sym-456110)

Комментарий исходника

```
Allows media captures to add additional analytics event attributes to an analytics event being recorded
```

<a id="sym-456878"></a>

## UMediaCapture::RecordCaptureStartedEvent

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 719 · prototype

```
UE_API void UMediaCapture::RecordCaptureStartedEvent() const
```

[Разбор связанной реализации](symbols-0457.md#sym-456111)

Комментарий исходника

```
Records a new event to engine analytics to indicate the capture has been started
```

<a id="sym-456879"></a>

## UMediaCapture::ShouldAutoRecordCaptureStartedEvent

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 725 · function

```
UE_API bool UMediaCapture::ShouldAutoRecordCaptureStartedEvent() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 725–725

```
725 Возвращает true
```

<a id="sym-456880"></a>

## UMediaCapture::InitializeOutputResources

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 729 · prototype

```
void UMediaCapture::InitializeOutputResources(int32 InNumberOfBuffers)
```

[Разбор связанной реализации](symbols-0457.md#sym-456148)

<a id="sym-456881"></a>

## UMediaCapture::OnBeginFrame_GameThread

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 731 · prototype

```
void UMediaCapture::OnBeginFrame_GameThread()
```

[Разбор связанной реализации](symbols-0457.md#sym-456158)

<a id="sym-456882"></a>

## UMediaCapture::OnEndFrame_GameThread

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 732 · prototype

```
void UMediaCapture::OnEndFrame_GameThread()
```

[Разбор связанной реализации](symbols-0457.md#sym-456160)

<a id="sym-456883"></a>

## UMediaCapture::OnViewportRendered_GameThread

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 733 · prototype

```
void UMediaCapture::OnViewportRendered_GameThread(FViewport * Viewport)
```

[Разбор связанной реализации](symbols-0457.md#sym-456159)

<a id="sym-456884"></a>

## UMediaCapture::CacheMediaOutput

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 734 · prototype

```
void UMediaCapture::CacheMediaOutput(EMediaCaptureSourceType InSourceType)
```

[Разбор связанной реализации](symbols-0457.md#sym-456101)

<a id="sym-456885"></a>

## UMediaCapture::CacheOutputOptions

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 735 · prototype

```
void UMediaCapture::CacheOutputOptions()
```

[Разбор связанной реализации](symbols-0457.md#sym-456102)

<a id="sym-456886"></a>

## UMediaCapture::GetOutputSize

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 736 · prototype

```
FIntPoint UMediaCapture::GetOutputSize() const
```

[Разбор связанной реализации](symbols-0457.md#sym-456103)

<a id="sym-456887"></a>

## UMediaCapture::GetOutputPixelFormat

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 737 · prototype

```
EPixelFormat UMediaCapture::GetOutputPixelFormat() const
```

[Разбор связанной реализации](symbols-0457.md#sym-456104)

<a id="sym-456888"></a>

## UMediaCapture::GetOutputResourceType

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 738 · prototype

```
EMediaCaptureResourceType UMediaCapture::GetOutputResourceType() const
```

[Разбор связанной реализации](symbols-0457.md#sym-456105)

<a id="sym-456889"></a>

## UMediaCapture::GetOutputBufferDescription

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 739 · prototype

```
FRDGBufferDesc UMediaCapture::GetOutputBufferDescription() const
```

[Разбор связанной реализации](symbols-0457.md#sym-456106)

<a id="sym-456890"></a>

## UMediaCapture::GetOutputTextureDescription

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 740 · prototype

```
FRDGTextureDesc UMediaCapture::GetOutputTextureDescription() const
```

[Разбор связанной реализации](symbols-0457.md#sym-456107)

<a id="sym-456891"></a>

## UMediaCapture::BroadcastStateChanged

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 741 · prototype

```
void UMediaCapture::BroadcastStateChanged()
```

[Разбор связанной реализации](symbols-0457.md#sym-456135)

<a id="sym-456892"></a>

## UMediaCapture::WaitForPendingTasks

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 742 · prototype

```
void UMediaCapture::WaitForPendingTasks()
```

[Разбор связанной реализации](symbols-0457.md#sym-456141)

<a id="sym-456893"></a>

## UMediaCapture::OnBackBufferReadyToPresent

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 743 · prototype

```
void UMediaCapture::OnBackBufferReadyToPresent(SWindow & SlateWindow,ISlateViewportProvider & ViewportProvider)
```

[Разбор связанной реализации](symbols-0457.md#sym-456142)

<a id="sym-456894"></a>

## UMediaCapture::WaitForSingleExperimentalSchedulingTaskToComplete

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 745 · prototype

```
void UMediaCapture::WaitForSingleExperimentalSchedulingTaskToComplete()
```

[Разбор связанной реализации](symbols-0457.md#sym-456139)

<a id="sym-456895"></a>

## UMediaCapture::WaitForAllExperimentalSchedulingTasksToComplete

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 746 · prototype

```
void UMediaCapture::WaitForAllExperimentalSchedulingTasksToComplete()
```

[Разбор связанной реализации](symbols-0457.md#sym-456140)

<a id="sym-456896"></a>

## UMediaCapture::CaptureImmediate_RenderThread

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 748 · prototype

```
bool UMediaCapture::CaptureImmediate_RenderThread(const UE::MediaCaptureData::FCaptureFrameArgs & Args)
```

[Разбор связанной реализации](symbols-0457.md#sym-456127)

<a id="sym-456897"></a>

## UMediaCapture::ProcessCapture_GameThread

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 750 · prototype

```
void UMediaCapture::ProcessCapture_GameThread()
```

[Разбор связанной реализации](symbols-0457.md#sym-456143)

Комментарий исходника

```
Capture pipeline stuff
```

<a id="sym-456898"></a>

## UMediaCapture::PrepareAndDispatchCapture_GameThread

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 751 · prototype

```
void UMediaCapture::PrepareAndDispatchCapture_GameThread(const TSharedPtr<UE::MediaCaptureData::FCaptureFrame> & CapturingFrame)
```

[Разбор связанной реализации](symbols-0457.md#sym-456144)

<a id="sym-456899"></a>

## UMediaCapture::ProcessCapture_RenderThread

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 753 · prototype

```
bool UMediaCapture::ProcessCapture_RenderThread(const TSharedPtr<UE::MediaCaptureData::FCaptureFrame> & CapturingFrame,UE::MediaCaptureData::FCaptureFrameArgs Args)
```

[Разбор связанной реализации](symbols-0457.md#sym-456161)

<a id="sym-456900"></a>

## UMediaCapture::ProcessReadyFrame_RenderThread

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 754 · prototype

```
bool UMediaCapture::ProcessReadyFrame_RenderThread(FRHICommandListImmediate & RHICmdList,UMediaCapture * InMediaCapture,const TSharedPtr<UE::MediaCaptureData::FCaptureFrame> & ReadyFrame)
```

[Разбор связанной реализации](symbols-0457.md#sym-456163)

<a id="sym-456901"></a>

## UMediaCapture::InitializeSyncHandlers_RenderThread

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 756 · prototype

```
void UMediaCapture::InitializeSyncHandlers_RenderThread()
```

[Разбор связанной реализации](symbols-0457.md#sym-456150)

<a id="sym-456902"></a>

## UMediaCapture::InitializeCaptureFrame

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 757 · prototype

```
void UMediaCapture::InitializeCaptureFrame(const TSharedPtr<UE::MediaCaptureData::FCaptureFrame> & CaptureFrame)
```

[Разбор связанной реализации](symbols-0457.md#sym-456151)

<a id="sym-456903"></a>

## UMediaCapture::GetAvailableSyncHandler

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 761 · prototype

```
TSharedPtr<FMediaCaptureSyncData> UMediaCapture::GetAvailableSyncHandler() const
```

Комментарий исходника

```
Return a sync handler if there is a free one available.
```

<a id="sym-456904"></a>

## UMediaCapture::PrintFrameState

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 764 · prototype

```
void UMediaCapture::PrintFrameState()
```

[Разбор связанной реализации](symbols-0457.md#sym-456164)

Комментарий исходника

```
Print the state (Ready/Capturing) of all capture frames.
```

<a id="sym-456905"></a>

## UMediaCapture::StartSourceCapture

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 767 · prototype

```
bool UMediaCapture::StartSourceCapture(TSharedPtr<UE::MediaCapture::Private::FCaptureSource> InSource)
```

[Разбор связанной реализации](symbols-0457.md#sym-456100)

Комментарий исходника

```
Common path used by the different capture methods (Scene viewport, render target) to start doing a media capture.
```

<a id="sym-456906"></a>

## UMediaCapture::UpdateSource

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 770 · prototype

```
bool UMediaCapture::UpdateSource(TSharedPtr<UE::MediaCapture::Private::FCaptureSource> InCaptureSource)
```

[Разбор связанной реализации](symbols-0457.md#sym-456108)

Комментарий исходника

```
Common path used by the different capture methods (Scene viewport, render target) to update the capture source.
```

<a id="sym-456907"></a>

## UMediaCapture::UseAnyThreadCapture

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 776 · prototype

```
bool UMediaCapture::UseAnyThreadCapture() const
```

[Разбор связанной реализации](symbols-0457.md#sym-456112)

Комментарий исходника

```
When using anythread capture, the capture callback will be called directly after readback is complete, meaning there will be minimal delay.
When not using it, the capture callback will be called on the render thread which can introduce a delay.
```

<a id="sym-456908"></a>

## UMediaCapture::AddFrameInfoForCaptureImmediate

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 779 · prototype

```
void UMediaCapture::AddFrameInfoForCaptureImmediate(const uint64 FrameNumber)
```

[Разбор связанной реализации](symbols-0457.md#sym-456157)

Комментарий исходника

```
Caches game thread dependent frame data for use by Capture Immediate.
```

<a id="sym-456909"></a>

## UMediaCapture::GetBytesPerPixel

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 782 · prototype

```
int32 UMediaCapture::GetBytesPerPixel(EPixelFormat InPixelFormat)
```

[Разбор связанной реализации](symbols-0457.md#sym-456165)

Комментарий исходника

```
Returns bytes per pixel based on pixel format
```

<a id="sym-456910"></a>

## UMediaCapture::PostCaptureCleanup

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaCapture.h, строка 785 · prototype

```
void UMediaCapture::PostCaptureCleanup()
```

[Разбор связанной реализации](symbols-0457.md#sym-456166)

Комментарий исходника

```
Cleanup config and resources after StopCaptureImpl is invoked.
```

<a id="sym-456911"></a>

## UE::MediaIOAudioDebug::Private::WriteUInt32ToByteArrayLE

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaIOAudioDebug.h, строка 38 · function

```
void UE::MediaIOAudioDebug::Private::WriteUInt32ToByteArrayLE(TArray<uint8> & InByteArray,int32 & Index,const uint32 Value)
```

AST · строки 38–44

```
40 Записывает в InByteArray[Index++] значение (uint8)(Value >> 0)
41 Записывает в InByteArray[Index++] значение (uint8)(Value >> 8)
42 Записывает в InByteArray[Index++] значение (uint8)(Value >> 16)
43 Записывает в InByteArray[Index++] значение (uint8)(Value >> 24)
```

<a id="sym-456912"></a>

## UE::MediaIOAudioDebug::Private::WriteUInt16ToByteArrayLE

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaIOAudioDebug.h, строка 46 · function

```
void UE::MediaIOAudioDebug::Private::WriteUInt16ToByteArrayLE(TArray<uint8> & InByteArray,int32 & Index,const uint16 Value)
```

AST · строки 46–50

```
48 Записывает в InByteArray[Index++] значение (uint8)(Value >> 0)
49 Записывает в InByteArray[Index++] значение (uint8)(Value >> 8)
```

<a id="sym-456913"></a>

## UE::MediaIOAudioDebug::Private::SerializeWaveFile

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaIOAudioDebug.h, строка 52 · function

```
void UE::MediaIOAudioDebug::Private::SerializeWaveFile(TArray<uint8> & OutWaveFileData,const uint8 * InPCMData,const int32 NumBytes,const int32 NumChannels,const int32 SampleRate,const int32 BytesPerSample,bool bFloatingPoint)
```

AST · строки 52–143

```
55 Вызывает OutWaveFileData.Empty(NumBytes + 44)
56 Вызывает OutWaveFileData.AddZeroed(NumBytes + 44)
58 Объявляет — int32 WaveDataByteIndex = 0;
65 Записывает в OutWaveFileData[WaveDataByteIndex++] значение 'R'
66 Записывает в OutWaveFileData[WaveDataByteIndex++] значение 'I'
67 Записывает в OutWaveFileData[WaveDataByteIndex++] значение 'F'
68 Записывает в OutWaveFileData[WaveDataByteIndex++] значение 'F'
72 Вызывает WriteUInt32ToByteArrayLE(OutWaveFileData, WaveDataByteIndex, NumBytes + 36)
77 Записывает в OutWaveFileData[WaveDataByteIndex++] значение 'W'
78 Записывает в OutWaveFileData[WaveDataByteIndex++] значение 'A'
79 Записывает в OutWaveFileData[WaveDataByteIndex++] значение 'V'
80 Записывает в OutWaveFileData[WaveDataByteIndex++] значение 'E'
85 Записывает в OutWaveFileData[WaveDataByteIndex++] значение 'f'
86 Записывает в OutWaveFileData[WaveDataByteIndex++] значение 'm'
87 Записывает в OutWaveFileData[WaveDataByteIndex++] значение 't'
88 Записывает в OutWaveFileData[WaveDataByteIndex++] значение ' '
93 Вызывает WriteUInt32ToByteArrayLE(OutWaveFileData, WaveDataByteIndex, 16)
98 Вызывает WriteUInt16ToByteArrayLE(OutWaveFileData, WaveDataByteIndex, bFloatingPoint ? 3 : 1)
103 Вызывает WriteUInt16ToByteArrayLE(OutWaveFileData, WaveDataByteIndex, NumChannels)
108 Вызывает WriteUInt32ToByteArrayLE(OutWaveFileData, WaveDataByteIndex, SampleRate)
113 Объявляет — int32 ByteRate = SampleRate * NumChannels * BytesPerSample;
114 Вызывает WriteUInt32ToByteArrayLE(OutWaveFileData, WaveDataByteIndex, ByteRate)
119 Объявляет — int32 BlockAlign = NumChannels * BytesPerSample;
120 Вызывает WriteUInt16ToByteArrayLE(OutWaveFileData, WaveDataByteIndex, BlockAlign)
125 Вызывает WriteUInt16ToByteArrayLE(OutWaveFileData, WaveDataByteIndex, BytesPerSample * 8)
131 Записывает в OutWaveFileData[WaveDataByteIndex++] значение 'd'
132 Записывает в OutWaveFileData[WaveDataByteIndex++] значение 'a'
133 Записывает в OutWaveFileData[WaveDataByteIndex++] значение 't'
134 Записывает в OutWaveFileData[WaveDataByteIndex++] значение 'a'
139 Вызывает WriteUInt32ToByteArrayLE(OutWaveFileData, WaveDataByteIndex, NumBytes)
142 Вызывает FMemory::Memcpy(&OutWaveFileData[WaveDataByteIndex], InPCMData, NumBytes)
```

<a id="sym-456914"></a>

## UE::MediaIOAudioDebug::__anon26a2b59f0102

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaIOAudioDebug.h, строка 155 · function

```
UE::MediaIOAudioDebug::__anon26a2b59f0102(const TArray<FString>& Args)
```

Лямбда AST · строки 155–164

```
154 Захват лямбды — []
156 Если (Args.Num())
158   Записывает в SecondsToDumpFor значение FCString::Atoi(*Args[0])
161 Вызывает UE_LOGF(LogMediaIOAudioDebug, Display, "Starting to dump audio for %d seconds", SecondsToDumpFor)
163 Записывает в bProcessAudio значение true
```

<a id="sym-456915"></a>

## UE::MediaIOAudioDebug::FAudioDebugDump::Start

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaIOAudioDebug.h, строка 170 · function

```
bool UE::MediaIOAudioDebug::FAudioDebugDump::Start(const FString & InFileName,int32 InFramesToWrite)
```

AST · строки 170–185

```
172 Если (bStarted)
174   Возвращает true
177 Объявляет — const FString Datetime = FDateTime::Now().ToString();
178 Записывает в SampleSize значение sizeof(Type)
179 Записывает в NumFramesToWrite значение InFramesToWrite
180 Записывает в BaseFileName значение InFileName
181 Записывает в FolderPath значение FPaths::ProjectSavedDir() / TEXT("AudioDumps") / Datetime
183 Записывает в bStarted значение true
184 Возвращает true
```

<a id="sym-456916"></a>

## UE::MediaIOAudioDebug::FAudioDebugDump::WriteToWavFile

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaIOAudioDebug.h, строка 189 · function

```
void UE::MediaIOAudioDebug::FAudioDebugDump::WriteToWavFile()
```

AST · строки 189–209

```
191 Если (bStarted && CollectedSamples.Num())
193   Объявляет — TArray<uint8> WaveFileData;
194   Вызывает Private::SerializeWaveFile(WaveFileData, (uint8*)CollectedSamples.GetData(), CollectedSamples.Num(), 1, 48000, sizeof(Type), TIsFloatingPoint<Type>::Value)
196   Объявляет — const FString WavFileName = BaseFileName + TEXT(".wav");
198   Если (FArchive* WavWriter = IFileManager::Get().CreateFileWriter(*(FolderPath / WavFileName)))
200     Вызывает WavWriter->Serialize((void*)WaveFileData.GetData(), WaveFileData.Num())
201     Вызывает WavWriter->Close()
202     Операция — delete WavWriter
204   Иначе
206     Вызывает UE_LOGF(LogMediaIOAudioDebug, Error, "Could not write wav file!")
```

<a id="sym-456917"></a>

## UE::MediaIOAudioDebug::FAudioDebugDump::WriteToCsvFile

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaIOAudioDebug.h, строка 212 · function

```
void UE::MediaIOAudioDebug::FAudioDebugDump::WriteToCsvFile()
```

AST · строки 212–237

```
214 Если (bStarted && CollectedSamples.Num())
216   Объявляет — const FString CsvFileName = BaseFileName + TEXT(".csv");
218   Если (FArchive* CsvWriter = IFileManager::Get().CreateFileWriter(*(FolderPath / CsvFileName)))
220     Объявляет — Type* SamplePtr = (Type*)CollectedSamples.GetData();
222     Цикл — for (int32 Index = 0; Index < NumCollectedSamples; Index++)
224       Объявляет — const FString ValueAsString = FString::Printf(TFormatSpecifier<Type>::GetFormatSpecifier(), *SamplePtr);
225       Вызывает CsvWriter->Logf(TEXT("%d, %s"), Index, *ValueAsString)
226       Операция — SamplePtr++
229     Вызывает CsvWriter->Close()
230     Операция — delete CsvWriter
232   Иначе
234     Вызывает UE_LOGF(LogMediaIOAudioDebug, Error, "Could not write wav file!")
```

<a id="sym-456918"></a>

## UE::MediaIOAudioDebug::FAudioDebugDump::Stop

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaIOAudioDebug.h, строка 240 · function

```
void UE::MediaIOAudioDebug::FAudioDebugDump::Stop()
```

AST · строки 240–249

```
242 Вызывает WriteToWavFile<Type>()
243 Вызывает WriteToCsvFile<Type>()
245 Записывает в FrameWrittenIndex значение 0
246 Записывает в LastWroteIndex значение 0
248 Записывает в bStarted значение false
```

<a id="sym-456919"></a>

## UE::MediaIOAudioDebug::FAudioDebugDump::CollectSamples

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaIOAudioDebug.h, строка 252 · function

```
void UE::MediaIOAudioDebug::FAudioDebugDump::CollectSamples(const TArray<Type> & AudioSamples)
```

AST · строки 252–273

```
254 Если (bStarted)
256   Вызывает check(SampleSize == sizeof(Type))
258   Объявляет — const int32 NewSamplesSize = AudioSamples.Num() * SampleSize;
259   Объявляет — const int32 OldSize = CollectedSamples.Num();
260   Вызывает CollectedSamples.AddZeroed(NewSamplesSize)
262   Объявляет — uint8* NewSamplesPosition = CollectedSamples.GetData() + OldSize * sizeof(uint8);
263   Вызывает memcpy(NewSamplesPosition, AudioSamples.GetData(), NewSamplesSize)
265   Обновляет NumCollectedSamples операцией += с AudioSamples.Num()
267   Операция — FrameWrittenIndex++
268   Если (FrameWrittenIndex == NumFramesToWrite)
270     Вызывает Stop<Type>()
```

<a id="sym-456920"></a>

## UE::MediaIOAudioDebug::FAudioDebugDump::CollectSamples

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaIOAudioDebug.h, строка 277 · function

```
void UE::MediaIOAudioDebug::FAudioDebugDump::CollectSamples(const uint8 * BufferToWrite,int32 BufferSize,uint8 NumChannels)
```

AST · строки 277–303

```
279 Если (bStarted)
281   Объявляет — const int32 NewSamplesSize = BufferSize * sizeof(Type);
282   Объявляет — const int32 OldSize = CollectedSamples.Num();
283   Вызывает CollectedSamples.AddZeroed(NewSamplesSize)
285   Объявляет — uint8* NewSamplesPosition = CollectedSamples.GetData() + OldSize * sizeof(uint8);
287   Цикл — for (int32 Index = 0; Index < BufferSize; Index += NumChannels * sizeof(Type))
289     Цикл — for (int32 SampleByteIndex = 0; SampleByteIndex < sizeof(Type); SampleByteIndex++)
291       Вызывает CollectedSamples.Add(BufferToWrite[Index + SampleByteIndex])
295   Обновляет NumCollectedSamples операцией += с BufferSize / (sizeof(Type) * NumChannels)
297   Операция — FrameWrittenIndex++
298   Если (FrameWrittenIndex == NumFramesToWrite)
300     Вызывает Stop<Type>()
```

<a id="sym-456921"></a>

## UE::MediaIOAudioDebug::FAudioDebugDumpSystem::StartDebugDump

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaIOAudioDebug.h, строка 323 · function

```
void UE::MediaIOAudioDebug::FAudioDebugDumpSystem::StartDebugDump(const FString & BaseFileName)
```

AST · строки 323–348

```
325 Если (DebugInfoMap.Contains(BaseFileName))
328   Завершает вызов без значения
331 Объявляет — FAudioDebugDump& DebugDump = DebugInfoMap.FindOrAdd(BaseFileName);
332 Если (!DebugDump.bStarted)
334   Объявляет — int32 Framerate = 24;
335   Если (GEngine)
337     Если (GEngine->bUseFixedFrameRate && GEngine->FixedFrameRate != 0)
339       Записывает в Framerate значение FMath::RoundToInt32(GEngine->FixedFrameRate)
343   Если (Framerate != 0)
345     Вызывает DebugDump.Start<Type>(BaseFileName, SecondsToDumpFor * Framerate)
```

<a id="sym-456922"></a>

## UE::MediaIOAudioDebug::FAudioDebugDumpSystem::ProcessSamples

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaIOAudioDebug.h, строка 351 · function

```
void UE::MediaIOAudioDebug::FAudioDebugDumpSystem::ProcessSamples(const FString & BaseFileName,const TArray<Type> & BufferToWrite)
```

AST · строки 351–368

```
353 Если (FAudioDebugDump* DebugDump = DebugInfoMap.Find(BaseFileName))
355   Вызывает DebugDump->CollectSamples(BufferToWrite)
357   Если (!DebugDump->bStarted)
359     Вызывает UE_LOGF(LogMediaIOAudioDebug, Display, "Finished audio dump for %ls", *DebugDump->BaseFileName)
360     Вызывает DebugInfoMap.Remove(BaseFileName)
364 Если (DebugInfoMap.Num() == 0)
366   Записывает в bProcessAudio значение false
```

<a id="sym-456923"></a>

## UE::MediaIOAudioDebug::FAudioDebugDumpSystem::ProcessSamples

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaIOAudioDebug.h, строка 371 · function

```
void UE::MediaIOAudioDebug::FAudioDebugDumpSystem::ProcessSamples(const FString & BaseFileName,const uint8 * BufferToWrite,int32 BufferSize,uint8 NumChannels)
```

AST · строки 371–388

```
373 Если (FAudioDebugDump* DebugDump = DebugInfoMap.Find(BaseFileName))
375   Вызывает DebugDump->CollectSamples<Type>(BufferToWrite, BufferSize, NumChannels)
377   Если (!DebugDump->bStarted)
379     Вызывает UE_LOGF(LogMediaIOAudioDebug, Display, "Finished audio dump for %ls", *DebugDump->BaseFileName)
380     Вызывает DebugInfoMap.Remove(BaseFileName)
384 Если (DebugInfoMap.Num() == 0)
386   Записывает в bProcessAudio значение false
```

<a id="sym-456924"></a>

## UE::MediaIOAudioDebug::FAudioDebugDumpSystem::ProcessAudio

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaIOAudioDebug.h, строка 391 · function

```
void UE::MediaIOAudioDebug::FAudioDebugDumpSystem::ProcessAudio(const FString & BaseFileName,const TArray<Type> & BufferToWrite)
```

AST · строки 391–398

```
393 Если (bProcessAudio)
395   Вызывает StartDebugDump<Type>(BaseFileName)
396   Вызывает ProcessSamples(BaseFileName, BufferToWrite)
```

<a id="sym-456925"></a>

## UE::MediaIOAudioDebug::FAudioDebugDumpSystem::ProcessAudio

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaIOAudioDebug.h, строка 401 · function

```
void UE::MediaIOAudioDebug::FAudioDebugDumpSystem::ProcessAudio(const FString & BaseFileName,const uint8 * BufferToWrite,int32 BufferSize,uint8 NumChannels)
```

AST · строки 401–408

```
403 Если (bProcessAudio)
405   Вызывает StartDebugDump<Type>(BaseFileName)
406   Вызывает ProcessSamples<Type>(BaseFileName, BufferToWrite, BufferSize, NumChannels)
```

<a id="sym-456926"></a>

## UE::MediaIOAudioDebug::GetSingleton

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaIOAudioDebug.h, строка 411 · function

```
FAudioDebugDumpSystem & UE::MediaIOAudioDebug::GetSingleton()
```

Границы Ctags · строки 411–415

```
413 Объявляет — static FAudioDebugDumpSystem DebugSystem;
414 Возвращает DebugSystem
```

<a id="sym-456927"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaIOCoreAudioOutput.h, строка 20 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnBufferReceived,uint8 * Buffer,int32 BufferSize)
```

Явное объявление · строки 20–20

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnBufferReceived,uint8 * Buffer,int32 BufferSize). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-456928"></a>

## FMediaIOAudioOutput::FMediaIOAudioOutput

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaIOCoreAudioOutput.h, строка 34 · prototype

```
FMediaIOAudioOutput::FMediaIOAudioOutput(Audio::FPatchOutputStrongPtr InPatchOutput,const FAudioOptions & InAudioOptions)
```

[Разбор связанной реализации](symbols-0457.md#sym-456345)

<a id="sym-456929"></a>

## FMediaIOAudioOutput::ConvertAndUpmixBuffer

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaIOCoreAudioOutput.h, строка 37 · function

```
TArray<OutputType> FMediaIOAudioOutput::ConvertAndUpmixBuffer(TConstArrayView<float> InBuffer,int32 InNumInputChannels,int32 InNumOutputChannels)
```

AST · строки 37–80

```
39 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MediaIoCoreModule::ConvertAndUpmixBuffer)
49 Объявляет — TArray<OutputType> ConvertedBuffer;
50 Если (InBuffer.Num())
52   Объявляет — const float ChannelRatio = static_cast<float>(InNumOutputChannels) / InNumInputChannels;
53   Вызывает ConvertedBuffer.SetNumZeroed(FMath::CeilToInt32(ChannelRatio * InBuffer.Num()))
55   Объявляет — OutputType* ConvertedBufferPtr = ConvertedBuffer.GetData();
56   Объявляет — const TSampleConverter<OutputType> SamplerConverter;
58   Цикл — for (int32 Index = 0; Index < InBuffer.Num(); Index += InNumInputChannels)
61     Цикл — for (int32 ChannelIndex = 0; ChannelIndex < InNumInputChannels; ++ChannelIndex)
63       Записывает в *(ConvertedBufferPtr + ChannelIndex) значение SamplerConverter.ConvertSample(InBuffer[Index + ChannelIndex])
66     Обновляет ConvertedBufferPtr операцией += с InNumOutputChannels
69   Объявляет — const int32 FinalNumSamples = AlignDown(ConvertedBuffer.Num(), 4);
70   Вызывает ConvertedBuffer.SetNum(FinalNumSamples, EAllowShrinking::Yes)
72   Ветка препроцессора — #if WITH_MEDIA_IO_AUDIO_DEBUGGING
74     Вызывает UE::MediaIOAudioDebug::GetSingleton().ProcessAudio<float>(TEXT("InitialBuffer"), (uint8*) InBuffer.GetData(), InBuffer.Num() * sizeof(float), InNumInputChannels)
75     Вызывает UE::MediaIOAudioDebug::GetSingleton().ProcessAudio<OutputType>(TEXT("ConvertedBuffer"), (uint8*) ConvertedBuffer.GetData(), ConvertedBuffer.Num() * sizeof(OutputType), InNumOutputChannels)
79 Возвращает ConvertedBuffer
```

<a id="sym-456930"></a>

## FMediaIOAudioOutput::GetAudioSamples

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaIOCoreAudioOutput.h, строка 86 · function

```
TArray<OutputType> FMediaIOAudioOutput::GetAudioSamples() const
```

AST · строки 86–92

```
88 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FMediaIOAudioOutput::GetAudioSamples)
90 Объявляет — const Audio::FAlignedFloatBuffer FloatBuffer = GetFloatBuffer(NumSamplesPerFrame);
91 Возвращает ConvertAndUpmixBuffer<OutputType>(FloatBuffer, NumInputChannels, NumOutputChannels)
```

<a id="sym-456931"></a>

## FMediaIOAudioOutput::GetAudioSamples

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaIOCoreAudioOutput.h, строка 95 · function

```
TArray<OutputType> FMediaIOAudioOutput::GetAudioSamples(uint32 NumSamplesToGet) const
```

AST · строки 95–101

```
97 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FMediaIOAudioOutput::GetAudioSamples)
99 Объявляет — const Audio::FAlignedFloatBuffer FloatBuffer = GetFloatBuffer(NumSamplesToGet);
100 Возвращает ConvertAndUpmixBuffer<OutputType>(FloatBuffer, NumInputChannels, NumOutputChannels)
```

<a id="sym-456932"></a>

## FMediaIOAudioOutput::GetAllAudioSamples

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaIOCoreAudioOutput.h, строка 104 · function

```
TArray<OutputType> FMediaIOAudioOutput::GetAllAudioSamples() const
```

AST · строки 104–110

```
106 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FMediaIOAudioOutput::GetAllAudioSamples)
108 Объявляет — const Audio::FAlignedFloatBuffer FloatBuffer = GetFloatBuffer(MaxSampleLatency);
109 Возвращает ConvertAndUpmixBuffer<OutputType>(FloatBuffer, NumInputChannels, NumOutputChannels)
```

<a id="sym-456933"></a>

## FMediaIOAudioOutput::OnBufferReceived

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaIOCoreAudioOutput.h, строка 113 · function

```
FOnBufferReceived & FMediaIOAudioOutput::OnBufferReceived()
```

Границы Ctags · строки 113–116

```
115 Возвращает BufferReceivedDelegate
```

<a id="sym-456934"></a>

## FMediaIOAudioOutput::GetAudioBuffer

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaIOCoreAudioOutput.h, строка 136 · prototype

```
int32 FMediaIOAudioOutput::GetAudioBuffer(int32 InNumSamplesToPop,float * OutBuffer) const
```

[Разбор связанной реализации](symbols-0457.md#sym-456346)

<a id="sym-456935"></a>

## FMediaIOAudioOutput::GetFloatBuffer

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaIOCoreAudioOutput.h, строка 137 · prototype

```
Audio::FAlignedFloatBuffer FMediaIOAudioOutput::GetFloatBuffer(uint32 NumSamplesToGet) const
```

[Разбор связанной реализации](symbols-0457.md#sym-456347)

<a id="sym-456936"></a>

## FMediaIOAudioOutput::TSampleConverter::TSampleConverter

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaIOCoreAudioOutput.h, строка 145 · function

```
FMediaIOAudioOutput::TSampleConverter::TSampleConverter()
```

AST · строки 145–147

```
146 Инициализирует — : Scale(TNumericLimits<OutputType>::Max())
147 Пустое тело функции.
```

<a id="sym-456937"></a>

## FMediaIOAudioOutput::TSampleConverter::ConvertSample

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaIOCoreAudioOutput.h, строка 149 · function

```
OutputType FMediaIOAudioOutput::TSampleConverter::ConvertSample(const float InFloatValue) const
```

AST · строки 149–154

```
153 Возвращает static_cast<OutputType>((InFloatValue * Scale) + 0.5)
```

<a id="sym-456938"></a>

## FMediaIOAudioOutput::TSampleConverter::ConvertSample

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaIOCoreAudioOutput.h, строка 169 · function

```
float FMediaIOAudioOutput::TSampleConverter::ConvertSample(const float InFloatValue) const
```

AST · строки 169–172

```
171 Возвращает InFloatValue
```

<a id="sym-456939"></a>

## FMediaIOAudioCapture::DECLARE_DELEGATE_TwoParams

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaIOCoreAudioOutput.h, строка 181 · prototype

```
FMediaIOAudioCapture::DECLARE_DELEGATE_TwoParams(FOnAudioCaptured,float *,int32)
```

Явное объявление · строки 181–181

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnAudioCaptured,float *,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-456940"></a>

## FMediaIOAudioCapture::FMediaIOAudioCapture

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaIOCoreAudioOutput.h, строка 183 · prototype

```
FMediaIOAudioCapture::FMediaIOAudioCapture()
```

Явное объявление · строки 183–183

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-456941"></a>

## FMediaIOAudioCapture::OnNewSubmixBuffer

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaIOCoreAudioOutput.h, строка 188 · prototype

```
void FMediaIOAudioCapture::OnNewSubmixBuffer(const USoundSubmix * InOwningSubmix,float * InAudioData,int32 InNumSamples,int32 InNumChannels,const int32 InSampleRate,double InAudioClock)
```

[Разбор связанной реализации](symbols-0457.md#sym-456354)

Комментарий исходника

```
~ Begin ISubmixBufferListener
```

<a id="sym-456942"></a>

## FMediaIOAudioCapture::GetListenerName

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaIOCoreAudioOutput.h, строка 189 · prototype

```
const FString & FMediaIOAudioCapture::GetListenerName() const
```

[Разбор связанной реализации](symbols-0457.md#sym-456357)

<a id="sym-456943"></a>

## FMediaIOAudioCapture::Initialize

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaIOCoreAudioOutput.h, строка 193 · prototype

```
void FMediaIOAudioCapture::Initialize(const FAudioDeviceHandle & InAudioDeviceHandle)
```

[Разбор связанной реализации](symbols-0457.md#sym-456352)

<a id="sym-456944"></a>

## FMediaIOAudioCapture::Initialize

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaIOCoreAudioOutput.h, строка 199 · prototype

```
void FMediaIOAudioCapture::Initialize(const FAudioDeviceHandle & InAudioDeviceHandle,const FOnAudioCaptured & InAudioCapturedDelegate)
```

[Разбор связанной реализации](symbols-0457.md#sym-456353)

Комментарий исходника

```
Initializes audio capture for the given audio device
The audio capture delegate can't be changed post Initialize.
```

<a id="sym-456945"></a>

## FMediaIOAudioCapture::CreateAudioOutput

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaIOCoreAudioOutput.h, строка 202 · prototype

```
TSharedPtr<FMediaIOAudioOutput> FMediaIOAudioCapture::CreateAudioOutput(int32 InNumOutputChannels,FFrameRate InTargetFrameRate,uint32 InMaxSampleLatency,uint32 InOutputSampleRate)
```

[Разбор связанной реализации](symbols-0457.md#sym-456355)

Комментарий исходника

```
Create an audio output that will receive audio samples.
```

<a id="sym-456946"></a>

## FMediaIOAudioCapture::OnAudioCaptured_RenderThread

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaIOCoreAudioOutput.h, строка 205 · function

```
FOnAudioCaptured & FMediaIOAudioCapture::OnAudioCaptured_RenderThread()
```

Границы Ctags · строки 205–208

```
207 Возвращает AudioCapturedDelegate
```

<a id="sym-456947"></a>

## FMediaIOAudioCapture::GetNumInputChannels

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaIOCoreAudioOutput.h, строка 211 · function

```
int32 FMediaIOAudioCapture::GetNumInputChannels() const
```

AST · строки 211–214

```
213 Возвращает NumChannels
```

<a id="sym-456948"></a>

## FMediaIOAudioCapture::RegisterBufferListener

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaIOCoreAudioOutput.h, строка 217 · prototype

```
void FMediaIOAudioCapture::RegisterBufferListener(FAudioDevice * AudioDevice)
```

[Разбор связанной реализации](symbols-0457.md#sym-456356)

<a id="sym-456949"></a>

## FMediaIOAudioCapture::UnregisterBufferListener

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaIOCoreAudioOutput.h, строка 218 · prototype

```
void FMediaIOAudioCapture::UnregisterBufferListener(FAudioDevice * AudioDevice)
```

[Разбор связанной реализации](symbols-0457.md#sym-456358)

<a id="sym-456950"></a>

## FMediaIOAudioCapture::RegisterAudioDevice

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaIOCoreAudioOutput.h, строка 220 · prototype

```
void FMediaIOAudioCapture::RegisterAudioDevice(const FAudioDeviceHandle & InAudioDeviceHandle)
```

[Разбор связанной реализации](symbols-0457.md#sym-456359)

<a id="sym-456951"></a>

## FMediaIOAudioCapture::UnregisterAudioDevice

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaIOCoreAudioOutput.h, строка 221 · prototype

```
void FMediaIOAudioCapture::UnregisterAudioDevice()
```

[Разбор связанной реализации](symbols-0457.md#sym-456360)

<a id="sym-456952"></a>

## FMediaIOAudioCapture::SetAudioCapturedDelegate

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaIOCoreAudioOutput.h, строка 224 · prototype

```
void FMediaIOAudioCapture::SetAudioCapturedDelegate(const FOnAudioCaptured & InAudioCapturedDelegate)
```

[Разбор связанной реализации](symbols-0457.md#sym-456361)

Комментарий исходника

```
This must be called in Initialize only, and before calling RegisterBufferListener.
```

<a id="sym-456953"></a>

## FMainMediaIOAudioCapture::FMainMediaIOAudioCapture

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaIOCoreAudioOutput.h, строка 261 · prototype

```
FMainMediaIOAudioCapture::FMainMediaIOAudioCapture()
```

[Разбор связанной реализации](symbols-0457.md#sym-456362)

<a id="sym-456954"></a>

## FMainMediaIOAudioCapture::Initialize

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaIOCoreAudioOutput.h, строка 265 · prototype

```
void FMainMediaIOAudioCapture::Initialize()
```

[Разбор связанной реализации](symbols-0457.md#sym-456364)

<a id="sym-456955"></a>

## FMainMediaIOAudioCapture::Initialize

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaIOCoreAudioOutput.h, строка 268 · prototype

```
void FMainMediaIOAudioCapture::Initialize(const FOnAudioCaptured & InAudioCapturedDelegate)
```

[Разбор связанной реализации](symbols-0457.md#sym-456365)

Комментарий исходника

```
Initializes audio capture for the main audio device
```

<a id="sym-456956"></a>

## FMainMediaIOAudioCapture::OnPIEStarted

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaIOCoreAudioOutput.h, строка 272 · prototype

```
void FMainMediaIOAudioCapture::OnPIEStarted(const bool)
```

[Разбор связанной реализации](symbols-0457.md#sym-456366)

<a id="sym-456957"></a>

## FMainMediaIOAudioCapture::OnPIEEnded

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaIOCoreAudioOutput.h, строка 273 · prototype

```
void FMainMediaIOAudioCapture::OnPIEEnded(const bool)
```

[Разбор связанной реализации](symbols-0457.md#sym-456367)

<a id="sym-456958"></a>

## FMainMediaIOAudioCapture::RegisterMainAudioDevice

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaIOCoreAudioOutput.h, строка 276 · prototype

```
void FMainMediaIOAudioCapture::RegisterMainAudioDevice()
```

[Разбор связанной реализации](symbols-0457.md#sym-456368)

<a id="sym-456959"></a>

## FMainMediaIOAudioCapture::RegisterCurrentAudioDevice

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaIOCoreAudioOutput.h, строка 277 · prototype

```
void FMainMediaIOAudioCapture::RegisterCurrentAudioDevice()
```

[Разбор связанной реализации](symbols-0457.md#sym-456369)

<a id="sym-456960"></a>

## FMediaIOCoreAudioSampleBase::FMediaIOCoreAudioSampleBase

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaIOCoreAudioSampleBase.h, строка 20 · prototype

```
UE_API FMediaIOCoreAudioSampleBase::FMediaIOCoreAudioSampleBase()
```

[Разбор связанной реализации](symbols-0457.md#sym-456644)

Комментарий исходника

```
Default constructor.
```

<a id="sym-456961"></a>

## FMediaIOCoreAudioSampleBase::Initialize

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaIOCoreAudioSampleBase.h, строка 32 · prototype

```
UE_API bool FMediaIOCoreAudioSampleBase::Initialize(const int32 * InAudioBuffer,uint32 InBufferSize,uint32 InNumberOfChannels,uint32 InSampleRate,FTimespan InTime,const TOptional<FTimecode> & InTimecode)
```

[Разбор связанной реализации](symbols-0457.md#sym-456645)

Комментарий исходника

```
Initialize the sample.

@param InAudioBuffer The audio frame data.
@param InBufferSize The size of the audio buffer.
@param InNumberOfChannels The number of channel of the audio buffer.
@param InSampleRate The sample rate of the audio buffer.
@param InTime The sample time (in the player's own clock).
@param InTimecode The sample timecode if available.
```

<a id="sym-456962"></a>

## FMediaIOCoreAudioSampleBase::Initialize

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaIOCoreAudioSampleBase.h, строка 43 · prototype

```
UE_API bool FMediaIOCoreAudioSampleBase::Initialize(TArray<int32> InAudioBuffer,uint32 InNumberOfChannels,uint32 InSampleRate,FTimespan InTime,const TOptional<FTimecode> & InTimecode)
```

[Разбор связанной реализации](symbols-0457.md#sym-456646)

Комментарий исходника

```
Initialize the sample.

@param InAudioBuffer The audio frame data.
@param InNumberOfChannels The number of channel of the audio buffer.
@param InSampleRate The sample rate of the audio buffer.
@param InTime The sample time (in the player's own clock).
@param InTimecode The sample timecode if available.
```

<a id="sym-456963"></a>

## FMediaIOCoreAudioSampleBase::SetBuffer

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaIOCoreAudioSampleBase.h, строка 52 · prototype

```
UE_API bool FMediaIOCoreAudioSampleBase::SetBuffer(const int32 * InAudioBuffer,uint32 InBufferSize)
```

[Разбор связанной реализации](symbols-0457.md#sym-456647)

Комментарий исходника

```
Set the sample buffer.

@param InAudioBuffer The audio frame data.
@param InBufferSize The size of the audio buffer.
```

<a id="sym-456964"></a>

## FMediaIOCoreAudioSampleBase::SetBuffer

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaIOCoreAudioSampleBase.h, строка 59 · prototype

```
UE_API bool FMediaIOCoreAudioSampleBase::SetBuffer(TArray<int32> InAudioBuffer)
```

[Разбор связанной реализации](symbols-0457.md#sym-456648)

Комментарий исходника

```
Set the sample buffer.

@param InAudioBuffer The audio frame data.
```

<a id="sym-456965"></a>

## FMediaIOCoreAudioSampleBase::SetProperties

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaIOCoreAudioSampleBase.h, строка 70 · prototype

```
UE_API bool FMediaIOCoreAudioSampleBase::SetProperties(uint32 InBufferSize,uint32 InNumberOfChannels,uint32 InSampleRate,FTimespan InTime,const TOptional<FTimecode> & InTimecode)
```

[Разбор связанной реализации](symbols-0457.md#sym-456649)

Комментарий исходника

```
Set the sample properties.

@param InBufferSize The size of the audio buffer.
@param InNumberOfChannels The number of channel of the audio buffer.
@param InSampleRate The sample rate of the audio buffer.
@param InTime The sample time (in the player's own clock).
@param InTimecode The sample timecode if available.
```

<a id="sym-456966"></a>

## FMediaIOCoreAudioSampleBase::RequestBuffer

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaIOCoreAudioSampleBase.h, строка 79 · prototype

```
UE_API void * FMediaIOCoreAudioSampleBase::RequestBuffer(uint32 InBufferSize)
```

[Разбор связанной реализации](symbols-0457.md#sym-456650)

Комментарий исходника

```
Request an uninitialized sample buffer.
Should be used when the buffer could be filled by something else.
SetProperties should still be called after.

@param InBufferSize The size of the audio buffer.
```

<a id="sym-456967"></a>

## FMediaIOCoreAudioSampleBase::GetBuffer

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaIOCoreAudioSampleBase.h, строка 85 · function

```
const void * FMediaIOCoreAudioSampleBase::GetBuffer()
```

Возвращает результат Buffer.GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–88

```
87 Возвращает Buffer.GetData()
```

<a id="sym-456968"></a>

## FMediaIOCoreAudioSampleBase::GetChannels

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaIOCoreAudioSampleBase.h, строка 90 · function

```
uint32 FMediaIOCoreAudioSampleBase::GetChannels() const
```

AST · строки 90–93

```
92 Возвращает Channels
```

<a id="sym-456969"></a>

## FMediaIOCoreAudioSampleBase::GetDuration

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaIOCoreAudioSampleBase.h, строка 95 · function

```
FTimespan FMediaIOCoreAudioSampleBase::GetDuration() const
```

AST · строки 95–98

```
97 Возвращает Duration
```

<a id="sym-456970"></a>

## FMediaIOCoreAudioSampleBase::GetFormat

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaIOCoreAudioSampleBase.h, строка 100 · function

```
EMediaAudioSampleFormat FMediaIOCoreAudioSampleBase::GetFormat() const
```

AST · строки 100–103

```
102 Возвращает EMediaAudioSampleFormat::Int32
```

<a id="sym-456971"></a>

## FMediaIOCoreAudioSampleBase::GetFrames

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaIOCoreAudioSampleBase.h, строка 105 · function

```
uint32 FMediaIOCoreAudioSampleBase::GetFrames() const
```

AST · строки 105–108

```
107 Возвращает Buffer.Num() / Channels
```

<a id="sym-456972"></a>

## FMediaIOCoreAudioSampleBase::GetSampleRate

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaIOCoreAudioSampleBase.h, строка 110 · function

```
uint32 FMediaIOCoreAudioSampleBase::GetSampleRate() const
```

AST · строки 110–113

```
112 Возвращает SampleRate
```

<a id="sym-456973"></a>

## FMediaIOCoreAudioSampleBase::GetTime

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaIOCoreAudioSampleBase.h, строка 115 · function

```
FMediaTimeStamp FMediaIOCoreAudioSampleBase::GetTime() const
```

Возвращает результат FMediaTimeStamp с аргументами Time. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–118

```
117 Возвращает FMediaTimeStamp(Time)
```

<a id="sym-456974"></a>

## FMediaIOCoreAudioSampleBase::GetTimecode

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaIOCoreAudioSampleBase.h, строка 120 · function

```
TOptional<FTimecode> FMediaIOCoreAudioSampleBase::GetTimecode() const
```

AST · строки 120–123

```
122 Возвращает Timecode
```

<a id="sym-456975"></a>

## FMediaIOCoreAudioSampleBase::ShutdownPoolable

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaIOCoreAudioSampleBase.h, строка 129 · function

```
void FMediaIOCoreAudioSampleBase::ShutdownPoolable()
```

Передаёт управление FreeSample без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 129–132

```
131 Вызывает FreeSample()
```

<a id="sym-456976"></a>

## FMediaIOCoreAudioSampleBase::FreeSample

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaIOCoreAudioSampleBase.h, строка 135 · function

```
void FMediaIOCoreAudioSampleBase::FreeSample()
```

Передаёт управление Buffer.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 135–138

```
137 Вызывает Buffer.Reset()
```

<a id="sym-456977"></a>

## FMediaIOCoreBinarySampleBase::FMediaIOCoreBinarySampleBase

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaIOCoreBinarySampleBase.h, строка 20 · prototype

```
UE_API FMediaIOCoreBinarySampleBase::FMediaIOCoreBinarySampleBase()
```

[Разбор связанной реализации](symbols-0457.md#sym-456651)

Комментарий исходника

```
Default constructor.
```

<a id="sym-456978"></a>

## FMediaIOCoreBinarySampleBase::Initialize

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaIOCoreBinarySampleBase.h, строка 31 · prototype

```
UE_API bool FMediaIOCoreBinarySampleBase::Initialize(const uint8 * InBinaryBuffer,uint32 InBufferSize,FTimespan InTime,const FFrameRate & InFrameRate,const TOptional<FTimecode> & InTimecode)
```

[Разбор связанной реализации](symbols-0457.md#sym-456652)

Комментарий исходника

```
Initialize the sample.

@param InBinaryBuffer The metadata frame data.
@param InBufferSize The size of the InBinaryBuffer.
@param InTime The sample time (in the player's own clock).
@param InFrameRate The framerate of the media that produce the sample.
@param InTimecode The sample timecode if available.
```

<a id="sym-456979"></a>

## FMediaIOCoreBinarySampleBase::Initialize

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaIOCoreBinarySampleBase.h, строка 40 · prototype

```
UE_API bool FMediaIOCoreBinarySampleBase::Initialize(TArray<uint8> InBinaryBuffer,FTimespan InTime,const FFrameRate & InFrameRate,const TOptional<FTimecode> & InTimecode)
```

[Разбор связанной реализации](symbols-0457.md#sym-456653)

Комментарий исходника

```
Initialize the sample.

@param InBinaryBuffer The metadata frame data.
@param InTimecode The sample timecode if available.
@param InTime The sample time (in the player's own clock).
```

<a id="sym-456980"></a>

## FMediaIOCoreBinarySampleBase::SetBuffer

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaIOCoreBinarySampleBase.h, строка 48 · prototype

```
UE_API bool FMediaIOCoreBinarySampleBase::SetBuffer(const uint8 * InBinaryBuffer,uint32 InBufferSize)
```

[Разбор связанной реализации](symbols-0457.md#sym-456654)

Комментарий исходника

```
Set the sample buffer.

@param InBinaryBuffer The metadata frame data.
@param InBufferSize The size of the InBinaryBuffer.
```

<a id="sym-456981"></a>

## FMediaIOCoreBinarySampleBase::SetBuffer

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaIOCoreBinarySampleBase.h, строка 55 · prototype

```
UE_API bool FMediaIOCoreBinarySampleBase::SetBuffer(TArray<uint8> InBinaryBuffer)
```

[Разбор связанной реализации](symbols-0457.md#sym-456655)

Комментарий исходника

```
Set the sample buffer.

@param InBinaryBuffer The metadata frame data.
```

<a id="sym-456982"></a>

## FMediaIOCoreBinarySampleBase::SetProperties

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaIOCoreBinarySampleBase.h, строка 64 · prototype

```
UE_API bool FMediaIOCoreBinarySampleBase::SetProperties(FTimespan InTime,const FFrameRate & InFrameRate,const TOptional<FTimecode> & InTimecode)
```

[Разбор связанной реализации](symbols-0457.md#sym-456656)

Комментарий исходника

```
Set the sample properties.

@param InTime The sample time (in the player's own clock).
@param InFrameRate The framerate of the media that produce the sample.
@param InTimecode The sample timecode if available.
```

<a id="sym-456983"></a>

## FMediaIOCoreBinarySampleBase::RequestBuffer

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaIOCoreBinarySampleBase.h, строка 73 · prototype

```
UE_API void * FMediaIOCoreBinarySampleBase::RequestBuffer(uint32 InBufferSize)
```

[Разбор связанной реализации](symbols-0457.md#sym-456657)

Комментарий исходника

```
Request an uninitialized sample buffer.
Should be used when the buffer could be filled by something else.
SetProperties should still be called after.

@param InBufferSize The size of the metadata buffer.
```

<a id="sym-456984"></a>

## FMediaIOCoreBinarySampleBase::GetData

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaIOCoreBinarySampleBase.h, строка 79 · function

```
const void * FMediaIOCoreBinarySampleBase::GetData()
```

Возвращает результат Buffer.GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–82

```
81 Возвращает Buffer.GetData()
```

<a id="sym-456985"></a>

## FMediaIOCoreBinarySampleBase::GetDuration

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaIOCoreBinarySampleBase.h, строка 84 · function

```
FTimespan FMediaIOCoreBinarySampleBase::GetDuration() const
```

AST · строки 84–87

```
86 Возвращает Duration
```

<a id="sym-456986"></a>

## FMediaIOCoreBinarySampleBase::GetSize

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaIOCoreBinarySampleBase.h, строка 89 · function

```
uint32 FMediaIOCoreBinarySampleBase::GetSize() const
```

Возвращает результат Buffer.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–92

```
91 Возвращает Buffer.Num()
```

<a id="sym-456987"></a>

## FMediaIOCoreBinarySampleBase::GetTime

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaIOCoreBinarySampleBase.h, строка 94 · function

```
FMediaTimeStamp FMediaIOCoreBinarySampleBase::GetTime() const
```

Возвращает результат FMediaTimeStamp с аргументами Time. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–97

```
96 Возвращает FMediaTimeStamp(Time)
```

<a id="sym-456988"></a>

## FMediaIOCoreBinarySampleBase::GetTimecode

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaIOCoreBinarySampleBase.h, строка 99 · function

```
TOptional<FTimecode> FMediaIOCoreBinarySampleBase::GetTimecode() const
```

AST · строки 99–102

```
101 Возвращает Timecode
```

<a id="sym-456989"></a>

## FMediaIOCoreBinarySampleBase::ShutdownPoolable

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaIOCoreBinarySampleBase.h, строка 108 · function

```
void FMediaIOCoreBinarySampleBase::ShutdownPoolable()
```

Передаёт управление FreeSample без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 108–111

```
110 Вызывает FreeSample()
```

<a id="sym-456990"></a>

## FMediaIOCoreBinarySampleBase::FreeSample

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaIOCoreBinarySampleBase.h, строка 115 · function

```
void FMediaIOCoreBinarySampleBase::FreeSample()
```

Передаёт управление Buffer.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 115–118

```
117 Вызывает Buffer.Reset()
```

<a id="sym-456991"></a>

## FMediaIOCommonDisplayModes::GetAllModes

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaIOCoreCommonDisplayMode.h, строка 30 · prototype

```
UE_API TArrayView<const FMediaIOCommonDisplayModeInfo> FMediaIOCommonDisplayModes::GetAllModes()
```

[Разбор связанной реализации](symbols-0457.md#sym-456370)

<a id="sym-456992"></a>

## FMediaIOCommonDisplayModes::GetAllResolutions

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaIOCoreCommonDisplayMode.h, строка 31 · prototype

```
UE_API TArrayView<const FMediaIOCommonDisplayModeResolutionInfo> FMediaIOCommonDisplayModes::GetAllResolutions()
```

[Разбор связанной реализации](symbols-0457.md#sym-456371)

<a id="sym-456993"></a>

## FMediaIOCommonDisplayModes::Find

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaIOCoreCommonDisplayMode.h, строка 33 · prototype

```
UE_API const FMediaIOCommonDisplayModeResolutionInfo * FMediaIOCommonDisplayModes::Find(int32 InWidth,int32 InHeight)
```

[Разбор связанной реализации](symbols-0457.md#sym-456372)

<a id="sym-456994"></a>

## FMediaIOCommonDisplayModes::Find

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaIOCoreCommonDisplayMode.h, строка 34 · prototype

```
UE_API const FMediaIOCommonDisplayModeInfo * FMediaIOCommonDisplayModes::Find(int32 InWidth,int32 InHeight,const FFrameRate & InFrameRate,EMediaIOStandardType InStandard)
```

[Разбор связанной реализации](symbols-0457.md#sym-456373)

<a id="sym-456995"></a>

## FMediaIOCommonDisplayModes::Contains

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaIOCoreCommonDisplayMode.h, строка 35 · function

```
bool FMediaIOCommonDisplayModes::Contains(int32 InWidth,int32 InHeight)
```

AST · строки 35–35

```
35 Возвращает Find(InWidth, InHeight) != nullptr
```

<a id="sym-456996"></a>

## FMediaIOCommonDisplayModes::Contains

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaIOCoreCommonDisplayMode.h, строка 36 · function

```
bool FMediaIOCommonDisplayModes::Contains(int32 InWidth,int32 InHeight,const FFrameRate & InFrameRate,EMediaIOStandardType InStandard)
```

AST · строки 36–36

```
36 Возвращает Find(InWidth, InHeight, InFrameRate, InStandard) != nullptr
```

<a id="sym-456997"></a>

## FMediaIOCommonDisplayModes::GetMediaIOCommonDisplayModeResolutionInfoName

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaIOCoreCommonDisplayMode.h, строка 38 · prototype

```
UE_API FText FMediaIOCommonDisplayModes::GetMediaIOCommonDisplayModeResolutionInfoName(int32 InWidth,int32 InHeight)
```

[Разбор связанной реализации](symbols-0457.md#sym-456374)

<a id="sym-456998"></a>

## FMediaIOCommonDisplayModes::GetMediaIOCommonDisplayModeInfoName

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaIOCoreCommonDisplayMode.h, строка 39 · prototype

```
UE_API FText FMediaIOCommonDisplayModes::GetMediaIOCommonDisplayModeInfoName(int32 InWidth,int32 InHeight,const FFrameRate & InFrameRate,EMediaIOStandardType InStandard)
```

[Разбор связанной реализации](symbols-0457.md#sym-456375)

<a id="sym-456999"></a>

## UE::MediaIO::ToAutoDetectableTimecodeFormat

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaIOCoreDefinitions.h, строка 94 · function

```
EMediaIOAutoDetectableTimecodeFormat UE::MediaIO::ToAutoDetectableTimecodeFormat(EMediaIOTimecodeFormat TimecodeFormat)
```

AST · строки 94–108

```
96 Выбор ветви — switch (TimecodeFormat)
98   Ветка EMediaIOTimecodeFormat::None
99     Возвращает EMediaIOAutoDetectableTimecodeFormat::None
100   Ветка EMediaIOTimecodeFormat::LTC
101     Возвращает EMediaIOAutoDetectableTimecodeFormat::LTC
102   Ветка EMediaIOTimecodeFormat::VITC
103     Возвращает EMediaIOAutoDetectableTimecodeFormat::VITC
104   Ветка default
105     Вызывает ensureMsgf(false, TEXT("Unknown timecode format encountered!"))
106     Возвращает EMediaIOAutoDetectableTimecodeFormat::None
```

<a id="sym-457000"></a>

## UE::MediaIO::FromAutoDetectableTimecodeFormat

Plugins/Media/MediaIOFramework/Source/MediaIOCore/Public/MediaIOCoreDefinitions.h, строка 110 · function

```
EMediaIOTimecodeFormat UE::MediaIO::FromAutoDetectableTimecodeFormat(EMediaIOAutoDetectableTimecodeFormat TimecodeFormat)
```

AST · строки 110–124

```
112 Выбор ветви — switch (TimecodeFormat)
114   Ветка EMediaIOAutoDetectableTimecodeFormat::LTC
115     Возвращает EMediaIOTimecodeFormat::LTC
116   Ветка EMediaIOAutoDetectableTimecodeFormat::VITC
117     Возвращает EMediaIOTimecodeFormat::VITC
118   Ветка EMediaIOAutoDetectableTimecodeFormat::None
119     Возвращает EMediaIOTimecodeFormat::None
120   Ветка default
121     Вызывает ensureMsgf(false, TEXT("Unknown timecode format encountered!"))
122     Возвращает EMediaIOTimecodeFormat::None
```

