# Записи 803001–804000

[По модулям](README.md) · [Предыдущий том](symbols-0803.md) · [Следующий том](symbols-0805.md)

<a id="sym-803001"></a>

## IDisplayClusterDisplayDeviceProxy::ShouldUsePostProcessPassAfterFXAA

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/DisplayDevice/IDisplayClusterDisplayDeviceProxy.h, строка 51 · function

```
bool IDisplayClusterDisplayDeviceProxy::ShouldUsePostProcessPassAfterFXAA() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 51–52

```
52 Возвращает false
```

<a id="sym-803002"></a>

## IDisplayClusterDisplayDeviceProxy::OnPostProcessPassAfterFXAA_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/DisplayDevice/IDisplayClusterDisplayDeviceProxy.h, строка 63 · function

```
FScreenPassTexture IDisplayClusterDisplayDeviceProxy::OnPostProcessPassAfterFXAA_RenderThread(FRDGBuilder & GraphBuilder,const FSceneView & View,const FPostProcessMaterialInputs & Inputs,const uint32 ContextNum)
```

Возвращает результат Inputs.ReturnUntouchedSceneColorForPostProcessing с аргументами GraphBuilder. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–64

```
64 Возвращает Inputs.ReturnUntouchedSceneColorForPostProcessing(GraphBuilder)
```

<a id="sym-803003"></a>

## IDisplayClusterDisplayDeviceProxy::ShouldUsePostProcessPassAfterSSRInput

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/DisplayDevice/IDisplayClusterDisplayDeviceProxy.h, строка 67 · function

```
bool IDisplayClusterDisplayDeviceProxy::ShouldUsePostProcessPassAfterSSRInput() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 67–68

```
68 Возвращает false
```

<a id="sym-803004"></a>

## IDisplayClusterDisplayDeviceProxy::OnPostProcessPassAfterSSRInput_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/DisplayDevice/IDisplayClusterDisplayDeviceProxy.h, строка 79 · function

```
FScreenPassTexture IDisplayClusterDisplayDeviceProxy::OnPostProcessPassAfterSSRInput_RenderThread(FRDGBuilder & GraphBuilder,const FSceneView & View,const FPostProcessMaterialInputs & Inputs,const uint32 ContextNum)
```

Возвращает результат Inputs.ReturnUntouchedSceneColorForPostProcessing с аргументами GraphBuilder. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–80

```
80 Возвращает Inputs.ReturnUntouchedSceneColorForPostProcessing(GraphBuilder)
```

<a id="sym-803005"></a>

## IDisplayClusterDisplayDeviceProxy::ShouldUsePostProcessPassTonemap

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/DisplayDevice/IDisplayClusterDisplayDeviceProxy.h, строка 83 · function

```
bool IDisplayClusterDisplayDeviceProxy::ShouldUsePostProcessPassTonemap() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 83–84

```
84 Возвращает false
```

<a id="sym-803006"></a>

## IDisplayClusterDisplayDeviceProxy::OnPostProcessPassAfterTonemap_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/DisplayDevice/IDisplayClusterDisplayDeviceProxy.h, строка 95 · function

```
FScreenPassTexture IDisplayClusterDisplayDeviceProxy::OnPostProcessPassAfterTonemap_RenderThread(FRDGBuilder & GraphBuilder,const FSceneView & View,const FPostProcessMaterialInputs & Inputs,const uint32 ContextNum)
```

Возвращает результат Inputs.ReturnUntouchedSceneColorForPostProcessing с аргументами GraphBuilder. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–96

```
96 Возвращает Inputs.ReturnUntouchedSceneColorForPostProcessing(GraphBuilder)
```

<a id="sym-803007"></a>

## IDisplayClusterDisplayDeviceProxy::AddFinalPass_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/DisplayDevice/IDisplayClusterDisplayDeviceProxy.h, строка 110 · function

```
bool IDisplayClusterDisplayDeviceProxy::AddFinalPass_RenderThread(FRDGBuilder & GraphBuilder,const FDisplayClusterViewport_Context & InViewportContext,FRHITexture * InputTextureRHI,const FIntRect & InputRect,FRHITexture * OutputTextureRHI,const FIntRect & OutputRect) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 110–114

```
113 Возвращает false
```

<a id="sym-803008"></a>

## IDisplayClusterGUILayerController::~IDisplayClusterGUILayerController

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/GUILayer/IDisplayClusterGUILayerController.h, строка 20 · prototype

```
IDisplayClusterGUILayerController::~IDisplayClusterGUILayerController()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-803009"></a>

## IDisplayClusterGUILayerController::GetOutputMode

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/GUILayer/IDisplayClusterGUILayerController.h, строка 38 · prototype

```
EGuiOutputMode IDisplayClusterGUILayerController::GetOutputMode() const
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803010"></a>

## IDisplayClusterGUILayerController::IsEnabled

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/GUILayer/IDisplayClusterGUILayerController.h, строка 41 · prototype

```
bool IDisplayClusterGUILayerController::IsEnabled() const
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803011"></a>

## IDisplayClusterGUILayerController::GetGuiLayerTextureSize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/GUILayer/IDisplayClusterGUILayerController.h, строка 44 · prototype

```
FIntPoint IDisplayClusterGUILayerController::GetGuiLayerTextureSize() const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803012"></a>

## IDisplayClusterGUILayerController::GetGuiLayerTexture_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/GUILayer/IDisplayClusterGUILayerController.h, строка 47 · prototype

```
FTextureRHIRef IDisplayClusterGUILayerController::GetGuiLayerTexture_RenderThread()
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803013"></a>

## IDisplayClusterRenderManager::~IDisplayClusterRenderManager

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/IDisplayClusterRenderManager.h, строка 31 · prototype

```
IDisplayClusterRenderManager::~IDisplayClusterRenderManager()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-803014"></a>

## IDisplayClusterRenderManager::FDisplayClusterPPInfo::FDisplayClusterPPInfo

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/IDisplayClusterRenderManager.h, строка 37 · function

```
IDisplayClusterRenderManager::FDisplayClusterPPInfo::FDisplayClusterPPInfo(TSharedPtr<IDisplayClusterPostProcess,ESPMode::ThreadSafe> & InOperation,int32 InPriority)
```

AST · строки 37–40

```
38 Инициализирует — : Operation(InOperation) , Priority(InPriority)
40 Пустое тело функции.
```

<a id="sym-803015"></a>

## IDisplayClusterRenderManager::GetRenderDevice

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/IDisplayClusterRenderManager.h, строка 52 · prototype

```
IDisplayClusterRenderDevice * IDisplayClusterRenderManager::GetRenderDevice() const
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803016"></a>

## IDisplayClusterRenderManager::RegisterRenderDeviceFactory

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/IDisplayClusterRenderManager.h, строка 62 · prototype

```
bool IDisplayClusterRenderManager::RegisterRenderDeviceFactory(const FString & DeviceType,TSharedPtr<IDisplayClusterRenderDeviceFactory> & Factory)
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803017"></a>

## IDisplayClusterRenderManager::UnregisterRenderDeviceFactory

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/IDisplayClusterRenderManager.h, строка 71 · prototype

```
bool IDisplayClusterRenderManager::UnregisterRenderDeviceFactory(const FString & DeviceType)
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803018"></a>

## IDisplayClusterRenderManager::RegisterSynchronizationPolicyFactory

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/IDisplayClusterRenderManager.h, строка 81 · prototype

```
bool IDisplayClusterRenderManager::RegisterSynchronizationPolicyFactory(const FString & SyncPolicyType,TSharedPtr<IDisplayClusterRenderSyncPolicyFactory> & Factory)
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803019"></a>

## IDisplayClusterRenderManager::UnregisterSynchronizationPolicyFactory

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/IDisplayClusterRenderManager.h, строка 90 · prototype

```
bool IDisplayClusterRenderManager::UnregisterSynchronizationPolicyFactory(const FString & SyncPolicyType)
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803020"></a>

## IDisplayClusterRenderManager::GetCurrentSynchronizationPolicy

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/IDisplayClusterRenderManager.h, строка 97 · prototype

```
TSharedPtr<IDisplayClusterRenderSyncPolicy> IDisplayClusterRenderManager::GetCurrentSynchronizationPolicy()
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803021"></a>

## IDisplayClusterRenderManager::RegisterProjectionPolicyFactory

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/IDisplayClusterRenderManager.h, строка 107 · prototype

```
bool IDisplayClusterRenderManager::RegisterProjectionPolicyFactory(const FString & ProjectionType,TSharedPtr<IDisplayClusterProjectionPolicyFactory> & Factory)
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803022"></a>

## IDisplayClusterRenderManager::UnregisterProjectionPolicyFactory

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/IDisplayClusterRenderManager.h, строка 116 · prototype

```
bool IDisplayClusterRenderManager::UnregisterProjectionPolicyFactory(const FString & ProjectionType)
```

Явное объявление · строки 116–116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803023"></a>

## IDisplayClusterRenderManager::GetProjectionPolicyFactory

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/IDisplayClusterRenderManager.h, строка 125 · prototype

```
TSharedPtr<IDisplayClusterProjectionPolicyFactory> IDisplayClusterRenderManager::GetProjectionPolicyFactory(const FString & ProjectionType)
```

Явное объявление · строки 125–125

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803024"></a>

## IDisplayClusterRenderManager::GetRegisteredProjectionPolicies

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/IDisplayClusterRenderManager.h, строка 132 · prototype

```
void IDisplayClusterRenderManager::GetRegisteredProjectionPolicies(TArray<FString> & OutPolicyIDs) const
```

Явное объявление · строки 132–132

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803025"></a>

## IDisplayClusterRenderManager::RegisterPostProcessFactory

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/IDisplayClusterRenderManager.h, строка 142 · prototype

```
bool IDisplayClusterRenderManager::RegisterPostProcessFactory(const FString & PostProcessType,TSharedPtr<IDisplayClusterPostProcessFactory> & Factory)
```

Явное объявление · строки 142–142

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803026"></a>

## IDisplayClusterRenderManager::UnregisterPostProcessFactory

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/IDisplayClusterRenderManager.h, строка 151 · prototype

```
bool IDisplayClusterRenderManager::UnregisterPostProcessFactory(const FString & PostProcessType)
```

Явное объявление · строки 151–151

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803027"></a>

## IDisplayClusterRenderManager::GetPostProcessFactory

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/IDisplayClusterRenderManager.h, строка 160 · prototype

```
TSharedPtr<IDisplayClusterPostProcessFactory> IDisplayClusterRenderManager::GetPostProcessFactory(const FString & PostProcessType)
```

Явное объявление · строки 160–160

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803028"></a>

## IDisplayClusterRenderManager::GetRegisteredPostProcess

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/IDisplayClusterRenderManager.h, строка 167 · prototype

```
void IDisplayClusterRenderManager::GetRegisteredPostProcess(TArray<FString> & OutPostProcessIDs) const
```

Явное объявление · строки 167–167

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803029"></a>

## IDisplayClusterRenderManager::RegisterWarpPolicyFactory

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/IDisplayClusterRenderManager.h, строка 177 · prototype

```
bool IDisplayClusterRenderManager::RegisterWarpPolicyFactory(const FString & InWarpPolicyType,TSharedPtr<IDisplayClusterWarpPolicyFactory> & Factory)
```

Явное объявление · строки 177–177

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803030"></a>

## IDisplayClusterRenderManager::UnregisterWarpPolicyFactory

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/IDisplayClusterRenderManager.h, строка 186 · prototype

```
bool IDisplayClusterRenderManager::UnregisterWarpPolicyFactory(const FString & InWarpPolicyType)
```

Явное объявление · строки 186–186

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803031"></a>

## IDisplayClusterRenderManager::GetWarpPolicyFactory

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/IDisplayClusterRenderManager.h, строка 195 · prototype

```
TSharedPtr<IDisplayClusterWarpPolicyFactory> IDisplayClusterRenderManager::GetWarpPolicyFactory(const FString & InWarpPolicyType)
```

Явное объявление · строки 195–195

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803032"></a>

## IDisplayClusterRenderManager::GetRegisteredWarpPolicies

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/IDisplayClusterRenderManager.h, строка 202 · prototype

```
void IDisplayClusterRenderManager::GetRegisteredWarpPolicies(TArray<FString> & OutWarpPolicyIDs) const
```

Явное объявление · строки 202–202

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803033"></a>

## IDisplayClusterRenderManager::GetVblankMonitor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/IDisplayClusterRenderManager.h, строка 207 · prototype

```
TSharedPtr<IDisplayClusterVblankMonitor,ESPMode::ThreadSafe> IDisplayClusterRenderManager::GetVblankMonitor()
```

Явное объявление · строки 207–207

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803034"></a>

## IDisplayClusterRenderManager::GetViewportManager

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/IDisplayClusterRenderManager.h, строка 212 · prototype

```
IDisplayClusterViewportManager * IDisplayClusterRenderManager::GetViewportManager() const
```

Явное объявление · строки 212–212

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803035"></a>

## IDisplayClusterRenderManager::CreateMeshComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/IDisplayClusterRenderManager.h, строка 217 · prototype

```
TSharedPtr<IDisplayClusterRender_MeshComponent,ESPMode::ThreadSafe> IDisplayClusterRenderManager::CreateMeshComponent() const
```

Явное объявление · строки 217–217

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803036"></a>

## IDisplayClusterRenderManager::GetOrCreateCachedTexture

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/IDisplayClusterRenderManager.h, строка 222 · prototype

```
TSharedPtr<IDisplayClusterRender_Texture,ESPMode::ThreadSafe> IDisplayClusterRenderManager::GetOrCreateCachedTexture(const FString & InUniqueTextureName) const
```

Явное объявление · строки 222–222

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803037"></a>

## IDisplayClusterRenderManager::GetGuiLayerController

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/IDisplayClusterRenderManager.h, строка 227 · prototype

```
IDisplayClusterGUILayerController & IDisplayClusterRenderManager::GetGuiLayerController() const
```

Явное объявление · строки 227–227

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803038"></a>

## IDisplayClusterVblankMonitor::~IDisplayClusterVblankMonitor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Monitoring/IDisplayClusterVblankMonitor.h, строка 14 · prototype

```
IDisplayClusterVblankMonitor::~IDisplayClusterVblankMonitor()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-803039"></a>

## IDisplayClusterVblankMonitor::StartMonitoring

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Monitoring/IDisplayClusterVblankMonitor.h, строка 18 · prototype

```
bool IDisplayClusterVblankMonitor::StartMonitoring()
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803040"></a>

## IDisplayClusterVblankMonitor::StopMonitoring

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Monitoring/IDisplayClusterVblankMonitor.h, строка 21 · prototype

```
bool IDisplayClusterVblankMonitor::StopMonitoring()
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803041"></a>

## IDisplayClusterVblankMonitor::IsMonitoring

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Monitoring/IDisplayClusterVblankMonitor.h, строка 24 · prototype

```
bool IDisplayClusterVblankMonitor::IsMonitoring()
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803042"></a>

## IDisplayClusterVblankMonitor::IsVblankTimeDataAvailable

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Monitoring/IDisplayClusterVblankMonitor.h, строка 27 · prototype

```
bool IDisplayClusterVblankMonitor::IsVblankTimeDataAvailable()
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803043"></a>

## IDisplayClusterVblankMonitor::GetLastVblankTime

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Monitoring/IDisplayClusterVblankMonitor.h, строка 30 · prototype

```
double IDisplayClusterVblankMonitor::GetLastVblankTime()
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803044"></a>

## IDisplayClusterVblankMonitor::GetNextVblankTime

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Monitoring/IDisplayClusterVblankMonitor.h, строка 33 · prototype

```
double IDisplayClusterVblankMonitor::GetNextVblankTime()
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803045"></a>

## IDisplayClusterPostProcess::~IDisplayClusterPostProcess

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/PostProcess/IDisplayClusterPostProcess.h, строка 22 · prototype

```
IDisplayClusterPostProcess::~IDisplayClusterPostProcess()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-803046"></a>

## IDisplayClusterPostProcess::GetId

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/PostProcess/IDisplayClusterPostProcess.h, строка 28 · prototype

```
const FString & IDisplayClusterPostProcess::GetId() const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803047"></a>

## IDisplayClusterPostProcess::GetOrder

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/PostProcess/IDisplayClusterPostProcess.h, строка 33 · prototype

```
int32 IDisplayClusterPostProcess::GetOrder() const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803048"></a>

## IDisplayClusterPostProcess::GetType

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/PostProcess/IDisplayClusterPostProcess.h, строка 38 · prototype

```
const FString & IDisplayClusterPostProcess::GetType() const
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803049"></a>

## IDisplayClusterPostProcess::GetParameters

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/PostProcess/IDisplayClusterPostProcess.h, строка 43 · prototype

```
const TMap<FString,FString> & IDisplayClusterPostProcess::GetParameters() const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803050"></a>

## IDisplayClusterPostProcess::Tick

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/PostProcess/IDisplayClusterPostProcess.h, строка 48 · function

```
void IDisplayClusterPostProcess::Tick()
```

AST · строки 48–49

```
49 Пустое тело функции.
```

<a id="sym-803051"></a>

## IDisplayClusterPostProcess::IsConfigurationChanged

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/PostProcess/IDisplayClusterPostProcess.h, строка 58 · prototype

```
bool IDisplayClusterPostProcess::IsConfigurationChanged(const struct FDisplayClusterConfigurationPostprocess * InConfigurationPostprocess) const
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803052"></a>

## IDisplayClusterPostProcess::HandleStartScene

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/PostProcess/IDisplayClusterPostProcess.h, строка 64 · prototype

```
bool IDisplayClusterPostProcess::HandleStartScene(IDisplayClusterViewportManager * InViewportManager)
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803053"></a>

## IDisplayClusterPostProcess::HandleEndScene

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/PostProcess/IDisplayClusterPostProcess.h, строка 70 · prototype

```
void IDisplayClusterPostProcess::HandleEndScene(IDisplayClusterViewportManager * InViewportManager)
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803054"></a>

## IDisplayClusterPostProcess::HandleSetupNewFrame

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/PostProcess/IDisplayClusterPostProcess.h, строка 76 · function

```
void IDisplayClusterPostProcess::HandleSetupNewFrame(IDisplayClusterViewportManager * InViewportManager)
```

AST · строки 76–77

```
77 Пустое тело функции.
```

<a id="sym-803055"></a>

## IDisplayClusterPostProcess::HandleBeginNewFrame

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/PostProcess/IDisplayClusterPostProcess.h, строка 83 · function

```
void IDisplayClusterPostProcess::HandleBeginNewFrame(IDisplayClusterViewportManager * InViewportManager,FDisplayClusterRenderFrame & InOutRenderFrame)
```

AST · строки 83–84

```
84 Пустое тело функции.
```

<a id="sym-803056"></a>

## IDisplayClusterPostProcess::HandleRenderFrameSetup_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/PostProcess/IDisplayClusterPostProcess.h, строка 90 · function

```
void IDisplayClusterPostProcess::HandleRenderFrameSetup_RenderThread(FRHICommandListImmediate & RHICmdList,const IDisplayClusterViewportManagerProxy * InViewportManagerProxy)
```

AST · строки 90–91

```
91 Пустое тело функции.
```

<a id="sym-803057"></a>

## IDisplayClusterPostProcess::HandleBeginUpdateFrameResources_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/PostProcess/IDisplayClusterPostProcess.h, строка 97 · function

```
void IDisplayClusterPostProcess::HandleBeginUpdateFrameResources_RenderThread(FRHICommandListImmediate & RHICmdList,const IDisplayClusterViewportManagerProxy * InViewportManagerProxy)
```

AST · строки 97–98

```
98 Пустое тело функции.
```

<a id="sym-803058"></a>

## IDisplayClusterPostProcess::HandleUpdateFrameResourcesAfterWarpBlend_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/PostProcess/IDisplayClusterPostProcess.h, строка 103 · function

```
void IDisplayClusterPostProcess::HandleUpdateFrameResourcesAfterWarpBlend_RenderThread(FRHICommandListImmediate & RHICmdList,const IDisplayClusterViewportManagerProxy * InViewportManagerProxy)
```

AST · строки 103–104

```
104 Пустое тело функции.
```

<a id="sym-803059"></a>

## IDisplayClusterPostProcess::HandleEndUpdateFrameResources_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/PostProcess/IDisplayClusterPostProcess.h, строка 110 · function

```
void IDisplayClusterPostProcess::HandleEndUpdateFrameResources_RenderThread(FRHICommandListImmediate & RHICmdList,const IDisplayClusterViewportManagerProxy * InViewportManagerProxy)
```

AST · строки 110–111

```
111 Пустое тело функции.
```

<a id="sym-803060"></a>

## IDisplayClusterPostProcess::IsPostProcessViewBeforeWarpBlendRequired

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/PostProcess/IDisplayClusterPostProcess.h, строка 119 · function

```
bool IDisplayClusterPostProcess::IsPostProcessViewBeforeWarpBlendRequired() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 119–120

```
120 Возвращает false
```

<a id="sym-803061"></a>

## IDisplayClusterPostProcess::PerformPostProcessViewBeforeWarpBlend_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/PostProcess/IDisplayClusterPostProcess.h, строка 129 · function

```
void IDisplayClusterPostProcess::PerformPostProcessViewBeforeWarpBlend_RenderThread(FRHICommandListImmediate & RHICmdList,const IDisplayClusterViewportProxy * ViewportProxy) const
```

AST · строки 129–130

```
130 Пустое тело функции.
```

<a id="sym-803062"></a>

## IDisplayClusterPostProcess::IsPostProcessViewAfterWarpBlendRequired

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/PostProcess/IDisplayClusterPostProcess.h, строка 138 · function

```
bool IDisplayClusterPostProcess::IsPostProcessViewAfterWarpBlendRequired() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 138–139

```
139 Возвращает false
```

<a id="sym-803063"></a>

## IDisplayClusterPostProcess::PerformPostProcessViewAfterWarpBlend_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/PostProcess/IDisplayClusterPostProcess.h, строка 148 · function

```
void IDisplayClusterPostProcess::PerformPostProcessViewAfterWarpBlend_RenderThread(FRHICommandListImmediate & RHICmdList,const IDisplayClusterViewportProxy * ViewportProxy) const
```

AST · строки 148–149

```
149 Пустое тело функции.
```

<a id="sym-803064"></a>

## IDisplayClusterPostProcess::IsPostProcessFrameAfterWarpBlendRequired

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/PostProcess/IDisplayClusterPostProcess.h, строка 156 · function

```
bool IDisplayClusterPostProcess::IsPostProcessFrameAfterWarpBlendRequired() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 156–157

```
157 Возвращает false
```

<a id="sym-803065"></a>

## IDisplayClusterPostProcess::ShouldUseAdditionalFrameTargetableResource

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/PostProcess/IDisplayClusterPostProcess.h, строка 164 · function

```
bool IDisplayClusterPostProcess::ShouldUseAdditionalFrameTargetableResource() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 164–165

```
165 Возвращает false
```

<a id="sym-803066"></a>

## IDisplayClusterPostProcess::PerformPostProcessFrameAfterWarpBlend_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/PostProcess/IDisplayClusterPostProcess.h, строка 173 · function

```
void IDisplayClusterPostProcess::PerformPostProcessFrameAfterWarpBlend_RenderThread(FRHICommandListImmediate & RHICmdList,const TArray<FRHITexture * > * InFrameTargets=nullptr,const TArray<FRHITexture * > * InAdditionalFrameTargets=nullptr) const
```

AST · строки 173–174

```
174 Пустое тело функции.
```

<a id="sym-803067"></a>

## IDisplayClusterPostProcessFactory::~IDisplayClusterPostProcessFactory

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/PostProcess/IDisplayClusterPostProcessFactory.h, строка 16 · prototype

```
IDisplayClusterPostProcessFactory::~IDisplayClusterPostProcessFactory()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-803068"></a>

## IDisplayClusterPostProcessFactory::Create

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/PostProcess/IDisplayClusterPostProcessFactory.h, строка 27 · prototype

```
TSharedPtr<IDisplayClusterPostProcess,ESPMode::ThreadSafe> IDisplayClusterPostProcessFactory::Create(const FString & PostProcessId,const struct FDisplayClusterConfigurationPostprocess * InConfigurationPostProcess)
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803069"></a>

## IDisplayClusterPostProcessFactory::CanBeCreated

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/PostProcess/IDisplayClusterPostProcessFactory.h, строка 41 · function

```
bool IDisplayClusterPostProcessFactory::CanBeCreated(const FDisplayClusterConfigurationPostprocess * InConfigurationPostProcess) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 41–44

```
43 Возвращает true
```

<a id="sym-803070"></a>

## IDisplayClusterPresentation::~IDisplayClusterPresentation

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Presentation/IDisplayClusterPresentation.h, строка 14 · prototype

```
IDisplayClusterPresentation::~IDisplayClusterPresentation()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-803071"></a>

## ENUM_CLASS_FLAGS

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Projection/IDisplayClusterProjectionPolicy.h, строка 77 · prototype

```
ENUM_CLASS_FLAGS(EDisplayClusterProjectionPolicyFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-803072"></a>

## IDisplayClusterProjectionPolicy::~IDisplayClusterProjectionPolicy

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Projection/IDisplayClusterProjectionPolicy.h, строка 85 · prototype

```
IDisplayClusterProjectionPolicy::~IDisplayClusterProjectionPolicy()
```

Явное объявление · строки 85–85

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-803073"></a>

## IDisplayClusterProjectionPolicy::GetId

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Projection/IDisplayClusterProjectionPolicy.h, строка 91 · prototype

```
const FString & IDisplayClusterProjectionPolicy::GetId() const
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803074"></a>

## IDisplayClusterProjectionPolicy::GetType

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Projection/IDisplayClusterProjectionPolicy.h, строка 96 · prototype

```
const FString & IDisplayClusterProjectionPolicy::GetType() const
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803075"></a>

## IDisplayClusterProjectionPolicy::GetParameters

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Projection/IDisplayClusterProjectionPolicy.h, строка 101 · prototype

```
const TMap<FString,FString> & IDisplayClusterProjectionPolicy::GetParameters() const
```

Явное объявление · строки 101–101

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803076"></a>

## IDisplayClusterProjectionPolicy::GetOriginComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Projection/IDisplayClusterProjectionPolicy.h, строка 108 · function

```
USceneComponent * const IDisplayClusterProjectionPolicy::GetOriginComponent() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 108–111

```
110 Возвращает nullptr
```

<a id="sym-803077"></a>

## IDisplayClusterProjectionPolicy::GetCameraComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Projection/IDisplayClusterProjectionPolicy.h, строка 116 · function

```
UCameraComponent * IDisplayClusterProjectionPolicy::GetCameraComponent() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 116–119

```
118 Возвращает nullptr
```

<a id="sym-803078"></a>

## IDisplayClusterProjectionPolicy::GetGeometryToMeters

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Projection/IDisplayClusterProjectionPolicy.h, строка 128 · function

```
float IDisplayClusterProjectionPolicy::GetGeometryToMeters(const IDisplayClusterViewport * InViewport,const float InWorldToMeters) const
```

AST · строки 128–132

```
131 Возвращает InWorldToMeters
```

<a id="sym-803079"></a>

## IDisplayClusterProjectionPolicy::GetOriginLocationOffsetInGeometryUnits

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Projection/IDisplayClusterProjectionPolicy.h, строка 144 · function

```
FVector IDisplayClusterProjectionPolicy::GetOriginLocationOffsetInGeometryUnits(const IDisplayClusterViewport * InViewport) const
```

AST · строки 144–148

```
147 Возвращает FVector::ZeroVector
```

<a id="sym-803080"></a>

## IDisplayClusterProjectionPolicy::UpdateProxyData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Projection/IDisplayClusterProjectionPolicy.h, строка 154 · function

```
void IDisplayClusterProjectionPolicy::UpdateProxyData(IDisplayClusterViewport * InViewport)
```

AST · строки 154–155

```
155 Пустое тело функции.
```

<a id="sym-803081"></a>

## IDisplayClusterProjectionPolicy::HandleStartScene

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Projection/IDisplayClusterProjectionPolicy.h, строка 162 · function

```
bool IDisplayClusterProjectionPolicy::HandleStartScene(IDisplayClusterViewport * InViewport)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 162–165

```
164 Возвращает true
```

<a id="sym-803082"></a>

## IDisplayClusterProjectionPolicy::HandleEndScene

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Projection/IDisplayClusterProjectionPolicy.h, строка 172 · function

```
void IDisplayClusterProjectionPolicy::HandleEndScene(IDisplayClusterViewport * InViewport)
```

AST · строки 172–173

```
173 Пустое тело функции.
```

<a id="sym-803083"></a>

## IDisplayClusterProjectionPolicy::PostUpdateBaseConfiguration

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Projection/IDisplayClusterProjectionPolicy.h, строка 180 · function

```
void IDisplayClusterProjectionPolicy::PostUpdateBaseConfiguration(IDisplayClusterViewport * InViewport) const
```

AST · строки 180–181

```
181 Пустое тело функции.
```

<a id="sym-803084"></a>

## IDisplayClusterProjectionPolicy::BeginUpdateFrameContexts

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Projection/IDisplayClusterProjectionPolicy.h, строка 189 · function

```
void IDisplayClusterProjectionPolicy::BeginUpdateFrameContexts(IDisplayClusterViewport * InViewport) const
```

AST · строки 189–190

```
190 Пустое тело функции.
```

<a id="sym-803085"></a>

## IDisplayClusterProjectionPolicy::EndUpdateFrameContexts

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Projection/IDisplayClusterProjectionPolicy.h, строка 197 · function

```
void IDisplayClusterProjectionPolicy::EndUpdateFrameContexts(IDisplayClusterViewport * InViewport) const
```

AST · строки 197–198

```
198 Пустое тело функции.
```

<a id="sym-803086"></a>

## IDisplayClusterProjectionPolicy::SetWarpPolicy

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Projection/IDisplayClusterProjectionPolicy.h, строка 205 · function

```
void IDisplayClusterProjectionPolicy::SetWarpPolicy(IDisplayClusterWarpPolicy * InWarpPolicy)
```

AST · строки 205–206

```
206 Пустое тело функции.
```

<a id="sym-803087"></a>

## IDisplayClusterProjectionPolicy::GetWarpPolicy

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Projection/IDisplayClusterProjectionPolicy.h, строка 211 · function

```
IDisplayClusterWarpPolicy * IDisplayClusterProjectionPolicy::GetWarpPolicy() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 211–214

```
213 Возвращает nullptr
```

<a id="sym-803088"></a>

## IDisplayClusterProjectionPolicy::GetWarpPolicy_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Projection/IDisplayClusterProjectionPolicy.h, строка 219 · function

```
IDisplayClusterWarpPolicy * IDisplayClusterProjectionPolicy::GetWarpPolicy_RenderThread() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 219–222

```
221 Возвращает nullptr
```

<a id="sym-803089"></a>

## IDisplayClusterProjectionPolicy::ShouldUseAdditionalTargetableResource

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Projection/IDisplayClusterProjectionPolicy.h, строка 225 · function

```
bool IDisplayClusterProjectionPolicy::ShouldUseAdditionalTargetableResource(const IDisplayClusterViewport * InViewport) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 225–228

```
227 Возвращает false
```

<a id="sym-803090"></a>

## IDisplayClusterProjectionPolicy::ShouldUseSourceTextureWithMips

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Projection/IDisplayClusterProjectionPolicy.h, строка 236 · function

```
bool IDisplayClusterProjectionPolicy::ShouldUseSourceTextureWithMips(const IDisplayClusterViewport * InViewport) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 236–239

```
238 Возвращает false
```

<a id="sym-803091"></a>

## IDisplayClusterProjectionPolicy::ShouldSupportICVFX

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Projection/IDisplayClusterProjectionPolicy.h, строка 245 · function

```
bool IDisplayClusterProjectionPolicy::ShouldSupportICVFX(const IDisplayClusterViewport * InViewport) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 245–248

```
247 Возвращает false
```

<a id="sym-803092"></a>

## IDisplayClusterProjectionPolicy::IsCameraProjectionVisible

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Projection/IDisplayClusterProjectionPolicy.h, строка 252 · function

```
bool IDisplayClusterProjectionPolicy::IsCameraProjectionVisible(const FRotator & InViewRotation,const FVector & InViewLocation,const FMatrix & InProjectionMatrix)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 252–255

```
254 Возвращает true
```

<a id="sym-803093"></a>

## IDisplayClusterProjectionPolicy::IsConfigurationChanged

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Projection/IDisplayClusterProjectionPolicy.h, строка 264 · prototype

```
bool IDisplayClusterProjectionPolicy::IsConfigurationChanged(const struct FDisplayClusterConfigurationProjection * InConfigurationProjectionPolicy) const
```

Явное объявление · строки 264–264

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803094"></a>

## IDisplayClusterProjectionPolicy::SetupProjectionViewPoint

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Projection/IDisplayClusterProjectionPolicy.h, строка 273 · function

```
void IDisplayClusterProjectionPolicy::SetupProjectionViewPoint(IDisplayClusterViewport * InViewport,const float InDeltaTime,FMinimalViewInfo & InOutViewInfo,float * OutCustomNearClippingPlane=nullptr)
```

AST · строки 273–274

```
274 Пустое тело функции.
```

<a id="sym-803095"></a>

## IDisplayClusterProjectionPolicy::ShouldUseViewPointComponentPostProcesses

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Projection/IDisplayClusterProjectionPolicy.h, строка 277 · function

```
bool IDisplayClusterProjectionPolicy::ShouldUseViewPointComponentPostProcesses(IDisplayClusterViewport * InViewport) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 277–280

```
279 Возвращает true
```

<a id="sym-803096"></a>

## IDisplayClusterProjectionPolicy::UpdatePostProcessSettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Projection/IDisplayClusterProjectionPolicy.h, строка 286 · function

```
void IDisplayClusterProjectionPolicy::UpdatePostProcessSettings(IDisplayClusterViewport * InViewport)
```

AST · строки 286–287

```
287 Пустое тело функции.
```

<a id="sym-803097"></a>

## IDisplayClusterProjectionPolicy::ApplyClippingPlanesOverrides

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Projection/IDisplayClusterProjectionPolicy.h, строка 296 · function

```
void IDisplayClusterProjectionPolicy::ApplyClippingPlanesOverrides(const IDisplayClusterViewport * InViewport,float & InOutNCP,float & InOutFCP) const
```

AST · строки 296–297

```
297 Пустое тело функции.
```

<a id="sym-803098"></a>

## IDisplayClusterProjectionPolicy::GetProjectionPolicyFlags

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Projection/IDisplayClusterProjectionPolicy.h, строка 305 · function

```
EDisplayClusterProjectionPolicyFlags IDisplayClusterProjectionPolicy::GetProjectionPolicyFlags(const IDisplayClusterViewport * InViewport,const uint32 InContextNum) const
```

AST · строки 305–308

```
307 Возвращает EDisplayClusterProjectionPolicyFlags::None
```

<a id="sym-803099"></a>

## IDisplayClusterProjectionPolicy::CalculateView

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Projection/IDisplayClusterProjectionPolicy.h, строка 323 · prototype

```
bool IDisplayClusterProjectionPolicy::CalculateView(IDisplayClusterViewport * InViewport,const uint32 InContextNum,FVector & InOutViewLocation,FRotator & InOutViewRotation,const FVector & ViewOffset,const float WorldToMeters,const float NCP,const float FCP)
```

Явное объявление · строки 323–323

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803100"></a>

## IDisplayClusterProjectionPolicy::GetProjectionMatrix

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Projection/IDisplayClusterProjectionPolicy.h, строка 333 · prototype

```
bool IDisplayClusterProjectionPolicy::GetProjectionMatrix(IDisplayClusterViewport * InViewport,const uint32 InContextNum,FMatrix & OutPrjMatrix)
```

Явное объявление · строки 333–333

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803101"></a>

## IDisplayClusterProjectionPolicy::IsFrustumRotatedToFitContextSize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Projection/IDisplayClusterProjectionPolicy.h, строка 342 · function

```
bool IDisplayClusterProjectionPolicy::IsFrustumRotatedToFitContextSize(IDisplayClusterViewport * InViewport,const uint32 InContextNum)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 342–345

```
344 Возвращает false
```

<a id="sym-803102"></a>

## IDisplayClusterProjectionPolicy::IsFrustumRotatedToFitContextSize_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Projection/IDisplayClusterProjectionPolicy.h, строка 354 · function

```
bool IDisplayClusterProjectionPolicy::IsFrustumRotatedToFitContextSize_RenderThread(const IDisplayClusterViewportProxy * InViewportProxy,const uint32 InContextNum)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 354–357

```
356 Возвращает false
```

<a id="sym-803103"></a>

## IDisplayClusterProjectionPolicy::IsWarpBlendSupported

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Projection/IDisplayClusterProjectionPolicy.h, строка 364 · function

```
bool IDisplayClusterProjectionPolicy::IsWarpBlendSupported(const IDisplayClusterViewport * InViewport) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 364–367

```
366 Возвращает false
```

<a id="sym-803104"></a>

## IDisplayClusterProjectionPolicy::IsWarpBlendSupported_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Projection/IDisplayClusterProjectionPolicy.h, строка 375 · function

```
bool IDisplayClusterProjectionPolicy::IsWarpBlendSupported_RenderThread(const IDisplayClusterViewportProxy * InViewportProxy) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 375–378

```
377 Возвращает false
```

<a id="sym-803105"></a>

## IDisplayClusterProjectionPolicy::GetCustomRenderTargetSize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Projection/IDisplayClusterProjectionPolicy.h, строка 388 · function

```
bool IDisplayClusterProjectionPolicy::GetCustomRenderTargetSize(const IDisplayClusterViewport * InViewport,FIntPoint & OutRenderTargetSize) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 388–391

```
390 Возвращает false
```

<a id="sym-803106"></a>

## IDisplayClusterProjectionPolicy::ShouldUseAnySizeScaleForRenderTarget

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Projection/IDisplayClusterProjectionPolicy.h, строка 402 · function

```
bool IDisplayClusterProjectionPolicy::ShouldUseAnySizeScaleForRenderTarget(const IDisplayClusterViewport * InViewport) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 402–405

```
404 Возвращает true
```

<a id="sym-803107"></a>

## IDisplayClusterProjectionPolicy::BeginWarpBlend_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Projection/IDisplayClusterProjectionPolicy.h, строка 415 · function

```
void IDisplayClusterProjectionPolicy::BeginWarpBlend_RenderThread(FRHICommandListImmediate & RHICmdList,const IDisplayClusterViewportProxy * InViewportProxy)
```

AST · строки 415–416

```
416 Пустое тело функции.
```

<a id="sym-803108"></a>

## IDisplayClusterProjectionPolicy::ApplyWarpBlend_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Projection/IDisplayClusterProjectionPolicy.h, строка 426 · function

```
void IDisplayClusterProjectionPolicy::ApplyWarpBlend_RenderThread(FRHICommandListImmediate & RHICmdList,const IDisplayClusterViewportProxy * InViewportProxy)
```

AST · строки 426–427

```
427 Пустое тело функции.
```

<a id="sym-803109"></a>

## IDisplayClusterProjectionPolicy::EndWarpBlend_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Projection/IDisplayClusterProjectionPolicy.h, строка 439 · function

```
void IDisplayClusterProjectionPolicy::EndWarpBlend_RenderThread(FRHICommandListImmediate & RHICmdList,const IDisplayClusterViewportProxy * InViewportProxy)
```

AST · строки 439–440

```
440 Пустое тело функции.
```

<a id="sym-803110"></a>

## IDisplayClusterProjectionPolicy::GetWarpBlendInterface

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Projection/IDisplayClusterProjectionPolicy.h, строка 449 · function

```
bool IDisplayClusterProjectionPolicy::GetWarpBlendInterface(TSharedPtr<IDisplayClusterWarpBlend,ESPMode::ThreadSafe> & OutWarpBlendInterface) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 449–452

```
451 Возвращает false
```

<a id="sym-803111"></a>

## IDisplayClusterProjectionPolicy::GetWarpBlendInterface_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Projection/IDisplayClusterProjectionPolicy.h, строка 461 · function

```
bool IDisplayClusterProjectionPolicy::GetWarpBlendInterface_RenderThread(TSharedPtr<IDisplayClusterWarpBlend,ESPMode::ThreadSafe> & OutWarpBlendInterfaceProxy) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 461–464

```
463 Возвращает false
```

<a id="sym-803112"></a>

## IDisplayClusterProjectionPolicy::ResolveInternalRenderTargetResource_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Projection/IDisplayClusterProjectionPolicy.h, строка 476 · function

```
bool IDisplayClusterProjectionPolicy::ResolveInternalRenderTargetResource_RenderThread(FRHICommandListImmediate & RHICmdList,const IDisplayClusterViewportProxy * InViewportProxy,const IDisplayClusterViewportProxy * InSourceViewportProxy)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 476–479

```
478 Возвращает false
```

<a id="sym-803113"></a>

## IDisplayClusterProjectionPolicy::HasPreviewMesh

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Projection/IDisplayClusterProjectionPolicy.h, строка 487 · function

```
bool IDisplayClusterProjectionPolicy::HasPreviewMesh(IDisplayClusterViewport * InViewport)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 487–490

```
489 Возвращает false
```

<a id="sym-803114"></a>

## IDisplayClusterProjectionPolicy::GetOrCreatePreviewMeshComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Projection/IDisplayClusterProjectionPolicy.h, строка 501 · function

```
UMeshComponent * IDisplayClusterProjectionPolicy::GetOrCreatePreviewMeshComponent(IDisplayClusterViewport * InViewport,bool & bOutIsRootActorComponent)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 501–504

```
503 Возвращает nullptr
```

<a id="sym-803115"></a>

## IDisplayClusterProjectionPolicy::GetPreviewMeshOriginComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Projection/IDisplayClusterProjectionPolicy.h, строка 511 · function

```
USceneComponent * const IDisplayClusterProjectionPolicy::GetPreviewMeshOriginComponent(IDisplayClusterViewport * InViewport) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 511–514

```
513 Возвращает nullptr
```

<a id="sym-803116"></a>

## IDisplayClusterProjectionPolicy::HasPreviewEditableMesh

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Projection/IDisplayClusterProjectionPolicy.h, строка 522 · function

```
bool IDisplayClusterProjectionPolicy::HasPreviewEditableMesh(IDisplayClusterViewport * InViewport)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 522–525

```
524 Возвращает false
```

<a id="sym-803117"></a>

## IDisplayClusterProjectionPolicy::GetOrCreatePreviewEditableMeshComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Projection/IDisplayClusterProjectionPolicy.h, строка 533 · function

```
UMeshComponent * IDisplayClusterProjectionPolicy::GetOrCreatePreviewEditableMeshComponent(IDisplayClusterViewport * InViewport)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 533–536

```
535 Возвращает nullptr
```

<a id="sym-803118"></a>

## IDisplayClusterProjectionPolicy::GetPreviewEditableMeshOriginComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Projection/IDisplayClusterProjectionPolicy.h, строка 543 · function

```
USceneComponent * const IDisplayClusterProjectionPolicy::GetPreviewEditableMeshOriginComponent(IDisplayClusterViewport * InViewport) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 543–546

```
545 Возвращает nullptr
```

<a id="sym-803119"></a>

## IDisplayClusterProjectionPolicy::ShouldSupportICVFX

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Projection/IDisplayClusterProjectionPolicy.h, строка 552 · function

```
bool IDisplayClusterProjectionPolicy::ShouldSupportICVFX() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 552–555

```
554 Возвращает false
```

<a id="sym-803120"></a>

## IDisplayClusterProjectionPolicy::HasPreviewMesh

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Projection/IDisplayClusterProjectionPolicy.h, строка 565 · function

```
bool IDisplayClusterProjectionPolicy::HasPreviewMesh()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 565–568

```
567 Возвращает false
```

<a id="sym-803121"></a>

## IDisplayClusterProjectionPolicy::IsWarpBlendSupported

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Projection/IDisplayClusterProjectionPolicy.h, строка 576 · function

```
bool IDisplayClusterProjectionPolicy::IsWarpBlendSupported()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 576–579

```
578 Возвращает false
```

<a id="sym-803122"></a>

## IDisplayClusterProjectionPolicy::ShouldUseAdditionalTargetableResource

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Projection/IDisplayClusterProjectionPolicy.h, строка 583 · function

```
bool IDisplayClusterProjectionPolicy::ShouldUseAdditionalTargetableResource() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 583–586

```
585 Возвращает false
```

<a id="sym-803123"></a>

## IDisplayClusterProjectionPolicy::ShouldUseSourceTextureWithMips

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Projection/IDisplayClusterProjectionPolicy.h, строка 595 · function

```
bool IDisplayClusterProjectionPolicy::ShouldUseSourceTextureWithMips() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 595–598

```
597 Возвращает false
```

<a id="sym-803124"></a>

## IDisplayClusterProjectionPolicyFactory::~IDisplayClusterProjectionPolicyFactory

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Projection/IDisplayClusterProjectionPolicyFactory.h, строка 16 · prototype

```
IDisplayClusterProjectionPolicyFactory::~IDisplayClusterProjectionPolicyFactory()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-803125"></a>

## IDisplayClusterProjectionPolicyFactory::Create

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Projection/IDisplayClusterProjectionPolicyFactory.h, строка 28 · prototype

```
TSharedPtr<IDisplayClusterProjectionPolicy,ESPMode::ThreadSafe> IDisplayClusterProjectionPolicyFactory::Create(const FString & ProjectionPolicyId,const struct FDisplayClusterConfigurationProjection * InConfigurationProjectionPolicy)
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803126"></a>

## IDisplayClusterRenderSyncPolicy::~IDisplayClusterRenderSyncPolicy

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Synchronization/IDisplayClusterRenderSyncPolicy.h, строка 14 · prototype

```
IDisplayClusterRenderSyncPolicy::~IDisplayClusterRenderSyncPolicy()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-803127"></a>

## IDisplayClusterRenderSyncPolicy::Initialize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Synchronization/IDisplayClusterRenderSyncPolicy.h, строка 22 · function

```
bool IDisplayClusterRenderSyncPolicy::Initialize()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 22–25

```
24 Возвращает true
```

<a id="sym-803128"></a>

## IDisplayClusterRenderSyncPolicy::GetName

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Synchronization/IDisplayClusterRenderSyncPolicy.h, строка 30 · prototype

```
FName IDisplayClusterRenderSyncPolicy::GetName() const
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803129"></a>

## IDisplayClusterRenderSyncPolicy::SynchronizeClusterRendering

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Synchronization/IDisplayClusterRenderSyncPolicy.h, строка 39 · prototype

```
bool IDisplayClusterRenderSyncPolicy::SynchronizeClusterRendering(FRHIViewport * ViewportRHI,int32 & InOutSyncInterval)
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803130"></a>

## IDisplayClusterRenderSyncPolicy::IsWaitForVBlankFeatureSupported

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Synchronization/IDisplayClusterRenderSyncPolicy.h, строка 45 · function

```
bool IDisplayClusterRenderSyncPolicy::IsWaitForVBlankFeatureSupported()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 45–48

```
47 Возвращает false
```

<a id="sym-803131"></a>

## IDisplayClusterRenderSyncPolicy::WaitForVBlank

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Synchronization/IDisplayClusterRenderSyncPolicy.h, строка 56 · function

```
bool IDisplayClusterRenderSyncPolicy::WaitForVBlank(FRHIViewport * Viewport)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 56–59

```
58 Возвращает false
```

<a id="sym-803132"></a>

## IDisplayClusterRenderSyncPolicyFactory::~IDisplayClusterRenderSyncPolicyFactory

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Synchronization/IDisplayClusterRenderSyncPolicyFactory.h, строка 16 · prototype

```
IDisplayClusterRenderSyncPolicyFactory::~IDisplayClusterRenderSyncPolicyFactory()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-803133"></a>

## IDisplayClusterRenderSyncPolicyFactory::Create

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Synchronization/IDisplayClusterRenderSyncPolicyFactory.h, строка 26 · prototype

```
TSharedPtr<IDisplayClusterRenderSyncPolicy> IDisplayClusterRenderSyncPolicyFactory::Create(const FString & InPolicyType,const TMap<FString,FString> & Parameters)
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803134"></a>

## FDisplayClusterUpscalerSettings::FDisplayClusterUpscalerSettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Upscaler/DisplayClusterUpscalerSettings.h, строка 38 · prototype

```
FDisplayClusterUpscalerSettings::FDisplayClusterUpscalerSettings()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-803135"></a>

## FDisplayClusterViewportFrameData::Reset

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/Containers/DisplayClusterViewportFrameData.h, строка 15 · function

```
void FDisplayClusterViewportFrameData::Reset()
```

AST · строки 15–20

```
17 Записывает в FrameNumber значение 0
18 Вызывает Contexts.Reset()
19 Вызывает CachedCameraViewInfo.Reset()
```

<a id="sym-803136"></a>

## FDisplayClusterViewportFrameData::IsEmpty

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/Containers/DisplayClusterViewportFrameData.h, строка 23 · function

```
bool FDisplayClusterViewportFrameData::IsEmpty() const
```

Возвращает результат Contexts.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает Contexts.IsEmpty()
```

<a id="sym-803137"></a>

## ENUM_CLASS_FLAGS

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/Containers/DisplayClusterViewportPreview_Enums.h, строка 26 · prototype

```
ENUM_CLASS_FLAGS(EDisplayClusterViewportPreviewFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-803138"></a>

## FDisplayClusterViewport_CameraDepthOfField::SetupSceneView

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/Containers/DisplayClusterViewport_CameraDepthOfField.h, строка 18 · prototype

```
void FDisplayClusterViewport_CameraDepthOfField::SetupSceneView(FSceneView & InOutView) const
```

[Разбор связанной реализации](symbols-0801.md#sym-800969)

Комментарий исходника

```
Sets the appropriate depth of field settings in the scene view
```

<a id="sym-803139"></a>

## FDisplayClusterViewport_CameraDepthOfField::BeginUpdateSettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/Containers/DisplayClusterViewport_CameraDepthOfField.h, строка 21 · function

```
void FDisplayClusterViewport_CameraDepthOfField::BeginUpdateSettings()
```

AST · строки 21–25

```
24 Записывает в *this значение FDisplayClusterViewport_CameraDepthOfField()
```

<a id="sym-803140"></a>

## FDisplayClusterViewport_Context::FDisplayClusterViewport_Context

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/Containers/DisplayClusterViewport_Context.h, строка 18 · function

```
FDisplayClusterViewport_Context::FDisplayClusterViewport_Context(const uint32 InContextNum,const EStereoscopicPass InStereoscopicPass,const int32 InStereoViewIndex)
```

AST · строки 18–22

```
19 Инициализирует — : ContextNum(InContextNum) , StereoscopicPass(InStereoscopicPass) , StereoViewIndex(InStereoViewIndex)
22 Пустое тело функции.
```

<a id="sym-803141"></a>

## FDisplayClusterViewport_Context::GetRenderProjectionMatrix

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/Containers/DisplayClusterViewport_Context.h, строка 25 · function

```
const FMatrix & FDisplayClusterViewport_Context::GetRenderProjectionMatrix() const
```

Выбирает возвращаемое выражение по условию ProjectionData.bUseOverscan. При истинном условии вычисляется OverscanProjectionMatrix, при ложном — ProjectionMatrix.

Границы Ctags · строки 25–30

```
27 Возвращает ProjectionData.bUseOverscan ? OverscanProjectionMatrix : ProjectionMatrix
```

<a id="sym-803142"></a>

## FDisplayClusterViewport_Context::GetRenderNearPlaneExtents

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/Containers/DisplayClusterViewport_Context.h, строка 33 · function

```
const FVector4 & FDisplayClusterViewport_Context::GetRenderNearPlaneExtents() const
```

Выбирает возвращаемое выражение по условию ProjectionData.bUseOverscan. При истинном условии вычисляется ProjectionData.OverscanProjectionAngles, при ложном — ProjectionData.ProjectionAngles.

Границы Ctags · строки 33–38

```
35 Возвращает ProjectionData.bUseOverscan ? ProjectionData.OverscanProjectionAngles : ProjectionData.ProjectionAngles
```

<a id="sym-803143"></a>

## FDisplayClusterViewport_Context::GetViewportContentRect

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/Containers/DisplayClusterViewport_Context.h, строка 43 · function

```
const FIntRect & FDisplayClusterViewport_Context::GetViewportContentRect() const
```

Выбирает возвращаемое выражение по условию ProjectionData.bUseOverscan. При истинном условии вычисляется OverscanInnerRenderTargetRect, при ложном — RenderTargetRect.

Границы Ctags · строки 43–48

```
45 Возвращает ProjectionData.bUseOverscan ? OverscanInnerRenderTargetRect : RenderTargetRect
```

<a id="sym-803144"></a>

## FDisplayClusterViewport_Context::FRenderThreadData::FRenderThreadData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/Containers/DisplayClusterViewport_Context.h, строка 215 · function

```
FDisplayClusterViewport_Context::FRenderThreadData::FRenderThreadData()
```

AST · строки 215–217

```
216 Инициализирует — : EngineShowFlags(ESFIM_All0)
217 Пустое тело функции.
```

<a id="sym-803145"></a>

## ENUM_CLASS_FLAGS

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/Containers/DisplayClusterViewport_Enums.h, строка 165 · prototype

```
ENUM_CLASS_FLAGS(EDisplayClusterRootActorType)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-803146"></a>

## ENUM_CLASS_FLAGS

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/Containers/DisplayClusterViewport_Enums.h, строка 187 · prototype

```
ENUM_CLASS_FLAGS(EDisplayClusterViewportMediaState)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-803147"></a>

## ENUM_CLASS_FLAGS

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/Containers/DisplayClusterViewport_Enums.h, строка 224 · prototype

```
ENUM_CLASS_FLAGS(EDisplayClusterViewportCameraPostProcessFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-803148"></a>

## ENUM_CLASS_FLAGS

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/Containers/DisplayClusterViewport_Enums.h, строка 237 · prototype

```
ENUM_CLASS_FLAGS(EDisplayClusterViewportRenderingFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-803149"></a>

## ENUM_CLASS_FLAGS

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/Containers/DisplayClusterViewport_Enums.h, строка 267 · prototype

```
ENUM_CLASS_FLAGS(EDisplayClusterViewportFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-803150"></a>

## ENUM_CLASS_FLAGS

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/Containers/DisplayClusterViewport_EnumsICVFX.h, строка 47 · prototype

```
ENUM_CLASS_FLAGS(EDisplayClusterViewportICVFXFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-803151"></a>

## ENUM_CLASS_FLAGS

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/Containers/DisplayClusterViewport_EnumsICVFX.h, строка 75 · prototype

```
ENUM_CLASS_FLAGS(EDisplayClusterViewportRuntimeICVFXFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-803152"></a>

## FDisplayClusterViewport_EyeAdaptationData::CanBeUsed

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/Containers/DisplayClusterViewport_EyeAdaptation.h, строка 13 · function

```
bool FDisplayClusterViewport_EyeAdaptationData::CanBeUsed() const
```

AST · строки 13–17

```
15 Возвращает FMath::IsFinite(LastAverageSceneLuminance) && LastAverageSceneLuminance > 0.0f
```

<a id="sym-803153"></a>

## FDisplayClusterViewport_OverscanSettings::SetSymmetricOverscan

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/Containers/DisplayClusterViewport_OverscanSettings.h, строка 23 · function

```
void FDisplayClusterViewport_OverscanSettings::SetSymmetricOverscan(const float InOverscanFraction,bool bInOversize)
```

AST · строки 23–40

```
25 Если (FMath::IsNearlyZero(InOverscanFraction) || !FMath::IsFinite(InOverscanFraction) || InOverscanFraction < 0)
27   Записывает в bEnabled значение false
29 Иначе
32   Объявляет — const float OverscanFraction = FMath::Clamp(InOverscanFraction, 0.0f, 1.0f);
34   Вызывает AssignMargins(FMarginSet(OverscanFraction))
36   Записывает в bEnabled значение true
37   Записывает в bOversize значение bInOversize
38   Записывает в Unit значение EDisplayClusterViewport_FrustumUnit::Percent
```

<a id="sym-803154"></a>

## FDisplayClusterViewport_PostRenderSettings::FDisplayClusterViewport_PostRenderSettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/Containers/DisplayClusterViewport_PostRenderSettings.h, строка 17 · function

```
FDisplayClusterViewport_PostRenderSettings::FDisplayClusterViewport_PostRenderSettings()
```

AST · строки 17–18

```
18 Пустое тело функции.
```

<a id="sym-803155"></a>

## FDisplayClusterViewport_PostRenderSettings::~FDisplayClusterViewport_PostRenderSettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/Containers/DisplayClusterViewport_PostRenderSettings.h, строка 20 · function

```
FDisplayClusterViewport_PostRenderSettings::~FDisplayClusterViewport_PostRenderSettings()
```

AST · строки 20–21

```
21 Пустое тело функции.
```

<a id="sym-803156"></a>

## FDisplayClusterViewport_PostRenderSettings::SetParameters

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/Containers/DisplayClusterViewport_PostRenderSettings.h, строка 23 · function

```
void FDisplayClusterViewport_PostRenderSettings::SetParameters(const FDisplayClusterViewport_PostRenderSettings & InPostRenderSettings)
```

AST · строки 23–28

```
25 Вызывает Replace.SetParameters(InPostRenderSettings.Replace)
26 Записывает в PostprocessBlur значение InPostRenderSettings.PostprocessBlur
27 Записывает в GenerateMips значение InPostRenderSettings.GenerateMips
```

<a id="sym-803157"></a>

## FDisplayClusterViewport_PostRenderSettings::BeginUpdateSettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/Containers/DisplayClusterViewport_PostRenderSettings.h, строка 30 · function

```
void FDisplayClusterViewport_PostRenderSettings::BeginUpdateSettings()
```

AST · строки 30–35

```
32 Вызывает Replace.Reset()
33 Вызывает PostprocessBlur.Reset()
34 Вызывает GenerateMips.Reset()
```

<a id="sym-803158"></a>

## FDisplayClusterViewport_RenderSettings::BeginUpdateSettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/Containers/DisplayClusterViewport_RenderSettings.h, строка 97 · function

```
void FDisplayClusterViewport_RenderSettings::BeginUpdateSettings()
```

AST · строки 97–112

```
99 Записывает в bVisible значение true
100 Записывает в bEnable значение true
101 Записывает в bSkipRendering значение false
102 Записывает в bFreezeRendering значение false
103 Записывает в bWarpBlendRenderAlphaChannel значение false
105 Записывает в OverscanSettings значение FDisplayClusterViewport_OverscanSettings()
106 Записывает в CustomFrustumSettings значение FDisplayClusterViewport_CustomFrustumSettings()
108 Записывает в CaptureMode значение EDisplayClusterViewportCaptureMode::Default
110 Записывает в ViewportOverrideMode значение EDisplayClusterViewportOverrideMode::None
111 Вызывает ViewportOverrideId.Empty()
```

<a id="sym-803159"></a>

## FDisplayClusterViewport_RenderSettings::FinishUpdateSettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/Containers/DisplayClusterViewport_RenderSettings.h, строка 115 · function

```
void FDisplayClusterViewport_RenderSettings::FinishUpdateSettings()
```

AST · строки 115–116

```
116 Пустое тело функции.
```

<a id="sym-803160"></a>

## FDisplayClusterViewport_RenderSettings::IsViewportHasParent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/Containers/DisplayClusterViewport_RenderSettings.h, строка 119 · function

```
bool FDisplayClusterViewport_RenderSettings::IsViewportHasParent() const
```

AST · строки 119–122

```
121 Возвращает !ParentViewportId.IsEmpty()
```

<a id="sym-803161"></a>

## FDisplayClusterViewport_RenderSettings::GetParentViewportId

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/Containers/DisplayClusterViewport_RenderSettings.h, строка 125 · function

```
const FString & FDisplayClusterViewport_RenderSettings::GetParentViewportId() const
```

Границы Ctags · строки 125–128

```
127 Возвращает ParentViewportId
```

<a id="sym-803162"></a>

## FDisplayClusterViewport_RenderSettings::AssignParentViewport

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/Containers/DisplayClusterViewport_RenderSettings.h, строка 138 · function

```
void FDisplayClusterViewport_RenderSettings::AssignParentViewport(const FString & InParentViewportId,const FDisplayClusterViewport_RenderSettings & InParentSettings)
```

AST · строки 138–150

```
140 Записывает в ParentViewportId значение InParentViewportId
143 Записывает в CameraId значение InParentSettings.CameraId
144 Записывает в Rect значение InParentSettings.Rect
146 Записывает в bForceMono значение InParentSettings.bForceMono
148 Записывает в GPUIndex значение (GPUIndex < 0) ? InParentSettings.GPUIndex : GPUIndex
149 Записывает в StereoGPUIndex значение (StereoGPUIndex < 0) ? InParentSettings.StereoGPUIndex : StereoGPUIndex
```

<a id="sym-803163"></a>

## FDisplayClusterViewport_RenderSettings::IsViewportOverridden

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/Containers/DisplayClusterViewport_RenderSettings.h, строка 153 · function

```
bool FDisplayClusterViewport_RenderSettings::IsViewportOverridden() const
```

AST · строки 153–156

```
155 Возвращает ViewportOverrideMode != EDisplayClusterViewportOverrideMode::None && !ViewportOverrideId.IsEmpty()
```

<a id="sym-803164"></a>

## FDisplayClusterViewport_RenderSettings::GetViewportOverrideMode

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/Containers/DisplayClusterViewport_RenderSettings.h, строка 159 · function

```
EDisplayClusterViewportOverrideMode FDisplayClusterViewport_RenderSettings::GetViewportOverrideMode() const
```

AST · строки 159–162

```
161 Возвращает IsViewportOverridden() ? ViewportOverrideMode : EDisplayClusterViewportOverrideMode::None
```

<a id="sym-803165"></a>

## FDisplayClusterViewport_RenderSettings::GetViewportOverrideId

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/Containers/DisplayClusterViewport_RenderSettings.h, строка 165 · function

```
const FString & FDisplayClusterViewport_RenderSettings::GetViewportOverrideId() const
```

Границы Ctags · строки 165–168

```
167 Возвращает ViewportOverrideId
```

<a id="sym-803166"></a>

## FDisplayClusterViewport_RenderSettings::SetViewportOverride

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/Containers/DisplayClusterViewport_RenderSettings.h, строка 175 · function

```
void FDisplayClusterViewport_RenderSettings::SetViewportOverride(const FString & InViewportOverrideId,const EDisplayClusterViewportOverrideMode InViewportOverrideMode=EDisplayClusterViewportOverrideMode::All)
```

AST · строки 175–179

```
177 Записывает в ViewportOverrideMode значение InViewportOverrideMode
178 Записывает в ViewportOverrideId значение InViewportOverrideId
```

<a id="sym-803167"></a>

## FDisplayClusterViewport_RenderSettings::HasAnyMediaStates

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/Containers/DisplayClusterViewport_RenderSettings.h, строка 182 · function

```
bool FDisplayClusterViewport_RenderSettings::HasAnyMediaStates(const EDisplayClusterViewportMediaState InMediaStates) const
```

Возвращает результат EnumHasAnyFlags с аргументами MediaState, InMediaStates. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 182–185

```
184 Возвращает EnumHasAnyFlags(MediaState, InMediaStates)
```

<a id="sym-803168"></a>

## FDisplayClusterViewport_RenderSettings::GetMediaStates

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/Containers/DisplayClusterViewport_RenderSettings.h, строка 188 · function

```
EDisplayClusterViewportMediaState FDisplayClusterViewport_RenderSettings::GetMediaStates() const
```

AST · строки 188–191

```
190 Возвращает MediaState
```

<a id="sym-803169"></a>

## FDisplayClusterViewport_RenderSettings::AssignMediaStates

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/Containers/DisplayClusterViewport_RenderSettings.h, строка 194 · function

```
void FDisplayClusterViewport_RenderSettings::AssignMediaStates(const EDisplayClusterViewportMediaState InMediaStates)
```

Выполняет присваивание MediaState из InMediaStates. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 194–197

```
196 Записывает в MediaState значение InMediaStates
```

<a id="sym-803170"></a>

## FDisplayClusterViewport_RenderSettingsICVFX::BeginUpdateSettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/Containers/DisplayClusterViewport_RenderSettingsICVFX.h, строка 26 · function

```
void FDisplayClusterViewport_RenderSettingsICVFX::BeginUpdateSettings()
```

AST · строки 26–34

```
28 Записывает в Flags значение EDisplayClusterViewportICVFXFlags::None
30 Вызывает ICVFX.Reset()
33 Вызывает EnumRemoveFlags(RuntimeFlags, EDisplayClusterViewportRuntimeICVFXFlags::Target)
```

<a id="sym-803171"></a>

## FDisplayClusterViewport_RenderSettingsICVFX::SetParameters

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/Containers/DisplayClusterViewport_RenderSettingsICVFX.h, строка 37 · function

```
void FDisplayClusterViewport_RenderSettingsICVFX::SetParameters(const FDisplayClusterViewport_RenderSettingsICVFX & InParameters)
```

AST · строки 37–43

```
39 Записывает в Flags значение InParameters.Flags
40 Записывает в RuntimeFlags значение InParameters.RuntimeFlags
42 Вызывает ICVFX.SetParameters(InParameters.ICVFX)
```

<a id="sym-803172"></a>

## ENUM_CLASS_FLAGS

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/Containers/DisplayClusterViewport_TileSettings.h, строка 66 · prototype

```
ENUM_CLASS_FLAGS(EDisplayClusterViewportTileFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-803173"></a>

## FDisplayClusterViewport_TileSettings::FDisplayClusterViewport_TileSettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/Containers/DisplayClusterViewport_TileSettings.h, строка 75 · prototype

```
FDisplayClusterViewport_TileSettings::FDisplayClusterViewport_TileSettings()
```

Явное объявление · строки 75–75

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-803174"></a>

## FDisplayClusterViewport_TileSettings::FDisplayClusterViewport_TileSettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/Containers/DisplayClusterViewport_TileSettings.h, строка 78 · function

```
FDisplayClusterViewport_TileSettings::FDisplayClusterViewport_TileSettings(const FIntPoint & InSize,const FDisplayClusterViewport_OverscanSettings & InOverscanSettings,const EDisplayClusterViewportTileFlags InTileFlags)
```

AST · строки 78–83

```
79 Инициализирует — : Type(EDisplayClusterViewportTileType::Source) , Size(InSize) , OverscanSettings(InOverscanSettings) , TileFlags(InTileFlags)
83 Пустое тело функции.
```

<a id="sym-803175"></a>

## FDisplayClusterViewport_TileSettings::FDisplayClusterViewport_TileSettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/Containers/DisplayClusterViewport_TileSettings.h, строка 86 · function

```
FDisplayClusterViewport_TileSettings::FDisplayClusterViewport_TileSettings(const FString & InSourceViewportId,const FIntPoint & InPos,const FIntPoint & InSize,const EDisplayClusterViewportTileFlags InTileFlags)
```

AST · строки 86–92

```
87 Инициализирует — : Type(EDisplayClusterViewportTileType::Tile) , Size(InSize) , Pos(InPos) , SourceViewportId(InSourceViewportId) , TileFlags(InTileFlags)
92 Пустое тело функции.
```

<a id="sym-803176"></a>

## FDisplayClusterViewport_TileSettings::GetType

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/Containers/DisplayClusterViewport_TileSettings.h, строка 95 · function

```
EDisplayClusterViewportTileType FDisplayClusterViewport_TileSettings::GetType() const
```

AST · строки 95–98

```
97 Возвращает Type
```

<a id="sym-803177"></a>

## FDisplayClusterViewport_TileSettings::IsInternalViewport

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/Containers/DisplayClusterViewport_TileSettings.h, строка 101 · function

```
bool FDisplayClusterViewport_TileSettings::IsInternalViewport() const
```

Результат определяет оператор == для левого операнда Type и правого операнда EDisplayClusterViewportTileType::Tile.

AST · строки 101–104

```
103 Возвращает Type == EDisplayClusterViewportTileType::Tile
```

<a id="sym-803178"></a>

## FDisplayClusterViewport_TileSettings::GetSize

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/Containers/DisplayClusterViewport_TileSettings.h, строка 107 · function

```
const FIntPoint & FDisplayClusterViewport_TileSettings::GetSize() const
```

Границы Ctags · строки 107–110

```
109 Возвращает Size
```

<a id="sym-803179"></a>

## FDisplayClusterViewport_TileSettings::GetPos

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/Containers/DisplayClusterViewport_TileSettings.h, строка 113 · function

```
const FIntPoint & FDisplayClusterViewport_TileSettings::GetPos() const
```

Границы Ctags · строки 113–116

```
115 Возвращает Pos
```

<a id="sym-803180"></a>

## FDisplayClusterViewport_TileSettings::GetSourceViewportId

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/Containers/DisplayClusterViewport_TileSettings.h, строка 119 · function

```
const FString & FDisplayClusterViewport_TileSettings::GetSourceViewportId() const
```

Границы Ctags · строки 119–122

```
121 Возвращает SourceViewportId
```

<a id="sym-803181"></a>

## FDisplayClusterViewport_TileSettings::GetOverscanSettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/Containers/DisplayClusterViewport_TileSettings.h, строка 125 · function

```
const FDisplayClusterViewport_OverscanSettings & FDisplayClusterViewport_TileSettings::GetOverscanSettings() const
```

Границы Ctags · строки 125–128

```
127 Возвращает OverscanSettings
```

<a id="sym-803182"></a>

## FDisplayClusterViewport_TileSettings::GetTileFlags

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/Containers/DisplayClusterViewport_TileSettings.h, строка 131 · function

```
EDisplayClusterViewportTileFlags FDisplayClusterViewport_TileSettings::GetTileFlags() const
```

AST · строки 131–134

```
133 Возвращает TileFlags
```

<a id="sym-803183"></a>

## FDisplayClusterViewport_TileSettings::HasAnyTileFlags

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/Containers/DisplayClusterViewport_TileSettings.h, строка 137 · function

```
const bool FDisplayClusterViewport_TileSettings::HasAnyTileFlags(const EDisplayClusterViewportTileFlags RequestedTileFlags) const
```

Возвращает результат EnumHasAnyFlags с аргументами TileFlags, RequestedTileFlags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–140

```
139 Возвращает EnumHasAnyFlags(TileFlags, RequestedTileFlags)
```

<a id="sym-803184"></a>

## FDisplayClusterViewport_TileSettings::SetTileStateToBeUsed

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/Containers/DisplayClusterViewport_TileSettings.h, строка 143 · function

```
void FDisplayClusterViewport_TileSettings::SetTileStateToBeUsed(bool bUsed)
```

AST · строки 143–154

```
145 Если (bUsed && Type == EDisplayClusterViewportTileType::UnusedTile)
147   Записывает в Type значение EDisplayClusterViewportTileType::Tile
150 Если (!bUsed && Type == EDisplayClusterViewportTileType::Tile)
152   Записывает в Type значение EDisplayClusterViewportTileType::UnusedTile
```

<a id="sym-803185"></a>

## IDisplayClusterViewport::~IDisplayClusterViewport

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewport.h, строка 32 · prototype

```
IDisplayClusterViewport::~IDisplayClusterViewport()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-803186"></a>

## IDisplayClusterViewport::ToSharedPtr

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewport.h, строка 36 · prototype

```
TSharedPtr<IDisplayClusterViewport,ESPMode::ThreadSafe> IDisplayClusterViewport::ToSharedPtr()
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803187"></a>

## IDisplayClusterViewport::ToSharedPtr

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewport.h, строка 37 · prototype

```
TSharedPtr<const IDisplayClusterViewport,ESPMode::ThreadSafe> IDisplayClusterViewport::ToSharedPtr() const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803188"></a>

## IDisplayClusterViewport::ToSharedRef

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewport.h, строка 40 · prototype

```
TSharedRef<class FDisplayClusterViewport,ESPMode::ThreadSafe> IDisplayClusterViewport::ToSharedRef()
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803189"></a>

## IDisplayClusterViewport::ToSharedRef

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewport.h, строка 41 · prototype

```
TSharedRef<const class FDisplayClusterViewport,ESPMode::ThreadSafe> IDisplayClusterViewport::ToSharedRef() const
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803190"></a>

## IDisplayClusterViewport::GetViewportFlags

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewport.h, строка 44 · prototype

```
EDisplayClusterViewportFlags IDisplayClusterViewport::GetViewportFlags() const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803191"></a>

## IDisplayClusterViewport::GetBaseId

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewport.h, строка 51 · prototype

```
FString IDisplayClusterViewport::GetBaseId() const
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803192"></a>

## IDisplayClusterViewport::GetId

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewport.h, строка 54 · prototype

```
FString IDisplayClusterViewport::GetId() const
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803193"></a>

## IDisplayClusterViewport::GetClusterNodeId

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewport.h, строка 57 · prototype

```
FString IDisplayClusterViewport::GetClusterNodeId() const
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803194"></a>

## IDisplayClusterViewport::GetConfiguration

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewport.h, строка 60 · prototype

```
IDisplayClusterViewportConfiguration & IDisplayClusterViewport::GetConfiguration()
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803195"></a>

## IDisplayClusterViewport::GetConfiguration

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewport.h, строка 63 · prototype

```
const IDisplayClusterViewportConfiguration & IDisplayClusterViewport::GetConfiguration() const
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803196"></a>

## IDisplayClusterViewport::GetConfigurationRef

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewport.h, строка 66 · prototype

```
const TSharedRef<IDisplayClusterViewportConfiguration,ESPMode::ThreadSafe> IDisplayClusterViewport::GetConfigurationRef()
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803197"></a>

## IDisplayClusterViewport::GetConfigurationRef

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewport.h, строка 69 · prototype

```
const TSharedRef<const IDisplayClusterViewportConfiguration,ESPMode::ThreadSafe> IDisplayClusterViewport::GetConfigurationRef() const
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803198"></a>

## IDisplayClusterViewport::GetViewportPreview

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewport.h, строка 72 · prototype

```
IDisplayClusterViewportPreview & IDisplayClusterViewport::GetViewportPreview() const
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803199"></a>

## IDisplayClusterViewport::GetViewportProxy

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewport.h, строка 75 · prototype

```
TSharedRef<class IDisplayClusterViewportProxy,ESPMode::ThreadSafe> IDisplayClusterViewport::GetViewportProxy() const
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803200"></a>

## IDisplayClusterViewport::GetRenderSettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewport.h, строка 78 · prototype

```
const FDisplayClusterViewport_RenderSettings & IDisplayClusterViewport::GetRenderSettings() const
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803201"></a>

## IDisplayClusterViewport::GetRenderSettingsICVFX

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewport.h, строка 81 · prototype

```
const FDisplayClusterViewport_RenderSettingsICVFX & IDisplayClusterViewport::GetRenderSettingsICVFX() const
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803202"></a>

## IDisplayClusterViewport::GetPostRenderSettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewport.h, строка 84 · prototype

```
const FDisplayClusterViewport_PostRenderSettings & IDisplayClusterViewport::GetPostRenderSettings() const
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803203"></a>

## IDisplayClusterViewport::UseSameOCIO

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewport.h, строка 87 · prototype

```
bool IDisplayClusterViewport::UseSameOCIO(const IDisplayClusterViewport * InViewport) const
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803204"></a>

## IDisplayClusterViewport::CalculateProjectionMatrix

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewport.h, строка 101 · prototype

```
void IDisplayClusterViewport::CalculateProjectionMatrix(const uint32 InContextNum,float Left,float Right,float Top,float Bottom,float ZNear,float ZFar,bool bIsAnglesInput)
```

Явное объявление · строки 101–101

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803205"></a>

## IDisplayClusterViewport::CalculateView

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewport.h, строка 112 · prototype

```
bool IDisplayClusterViewport::CalculateView(const uint32 InContextNum,FVector & InOutViewLocation,FRotator & InOutViewRotation,const float WorldToMeters)
```

Явное объявление · строки 112–112

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803206"></a>

## IDisplayClusterViewport::GetProjectionMatrix

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewport.h, строка 122 · prototype

```
bool IDisplayClusterViewport::GetProjectionMatrix(const uint32 InContextNum,FMatrix & OutPrjMatrix)
```

Явное объявление · строки 122–122

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803207"></a>

## IDisplayClusterViewport::CalculateViewData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewport.h, строка 137 · prototype

```
bool IDisplayClusterViewport::CalculateViewData(const uint32 InContextNum,const FVector & InViewLocation,const FRotator & InViewRotation,const float WorldToMeters)
```

Явное объявление · строки 137–137

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803208"></a>

## IDisplayClusterViewport::SetupViewPoint

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewport.h, строка 145 · prototype

```
bool IDisplayClusterViewport::SetupViewPoint(const uint32 InContextNum,struct FMinimalViewInfo & InOutViewInfo)
```

Явное объявление · строки 145–145

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803209"></a>

## IDisplayClusterViewport::GetViewPointCameraComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewport.h, строка 150 · prototype

```
class:UDisplayClusterCameraComponent * IDisplayClusterViewport::GetViewPointCameraComponent(const EDisplayClusterRootActorType InRootActorType) const
```

Явное объявление · строки 150–150

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803210"></a>

## IDisplayClusterViewport::GetDisplayDeviceComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewport.h, строка 155 · prototype

```
class:UDisplayClusterDisplayDeviceBaseComponent * IDisplayClusterViewport::GetDisplayDeviceComponent(const EDisplayClusterRootActorType InRootActorType) const
```

Явное объявление · строки 155–155

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803211"></a>

## IDisplayClusterViewport::GetViewPointCameraEye

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewport.h, строка 161 · prototype

```
bool IDisplayClusterViewport::GetViewPointCameraEye(const uint32 InContextNum,FVector & OutViewLocation,FRotator & OutViewRotation,FVector & OutViewOffset)
```

Явное объявление · строки 161–161

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803212"></a>

## IDisplayClusterViewport::GetStereoEyeOffsetDistance

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewport.h, строка 167 · prototype

```
float IDisplayClusterViewport::GetStereoEyeOffsetDistance(const uint32 InContextNum)
```

Явное объявление · строки 167–167

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803213"></a>

## IDisplayClusterViewport::GetProjectionPolicy

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewport.h, строка 170 · prototype

```
const TSharedPtr<class IDisplayClusterProjectionPolicy,ESPMode::ThreadSafe> & IDisplayClusterViewport::GetProjectionPolicy() const
```

Явное объявление · строки 170–170

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803214"></a>

## IDisplayClusterViewport::GetContexts

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewport.h, строка 173 · prototype

```
const TArray<FDisplayClusterViewport_Context> & IDisplayClusterViewport::GetContexts() const
```

Явное объявление · строки 173–173

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803215"></a>

## IDisplayClusterViewport::GetPrevFrameContexts

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewport.h, строка 176 · prototype

```
const TArray<FDisplayClusterViewport_Context> & IDisplayClusterViewport::GetPrevFrameContexts() const
```

Явное объявление · строки 176–176

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803216"></a>

## IDisplayClusterViewport::GetFrameData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewport.h, строка 179 · prototype

```
const FDisplayClusterViewportFrameData & IDisplayClusterViewport::GetFrameData() const
```

Явное объявление · строки 179–179

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803217"></a>

## IDisplayClusterViewport::GetPrevFrameData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewport.h, строка 182 · prototype

```
const FDisplayClusterViewportFrameData & IDisplayClusterViewport::GetPrevFrameData() const
```

Явное объявление · строки 182–182

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803218"></a>

## IDisplayClusterViewport::GetOrCreateViewState

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewport.h, строка 191 · prototype

```
TSharedPtr<FSceneViewStateReference,ESPMode::ThreadSafe> IDisplayClusterViewport::GetOrCreateViewState(uint32 InContextNum)
```

Явное объявление · строки 191–191

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803219"></a>

## IDisplayClusterViewport::GetClippingPlanes

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewport.h, строка 197 · prototype

```
FVector2D IDisplayClusterViewport::GetClippingPlanes() const
```

Явное объявление · строки 197–197

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803220"></a>

## IDisplayClusterViewport::GetOCIOConversionSettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewport.h, строка 204 · prototype

```
bool IDisplayClusterViewport::GetOCIOConversionSettings(FOpenColorIOColorConversionSettings & OutOCIOConversionSettings) const
```

Явное объявление · строки 204–204

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803221"></a>

## IDisplayClusterViewport::GetViewport_CustomPostProcessSettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewport.h, строка 209 · prototype

```
const IDisplayClusterViewport_CustomPostProcessSettings & IDisplayClusterViewport::GetViewport_CustomPostProcessSettings() const
```

Явное объявление · строки 209–209

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803222"></a>

## IDisplayClusterViewport::GetViewport_CustomPostProcessSettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewport.h, строка 214 · prototype

```
IDisplayClusterViewport_CustomPostProcessSettings & IDisplayClusterViewport::GetViewport_CustomPostProcessSettings()
```

Явное объявление · строки 214–214

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803223"></a>

## IDisplayClusterViewport::SetupSceneView

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewport.h, строка 219 · prototype

```
void IDisplayClusterViewport::SetupSceneView(uint32 ContextNum,class UWorld * World,class FSceneViewFamily & InViewFamily,FSceneView & InView) const
```

Явное объявление · строки 219–219

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803224"></a>

## IDisplayClusterViewport::SetRenderSettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewport.h, строка 225 · prototype

```
void IDisplayClusterViewport::SetRenderSettings(const FDisplayClusterViewport_RenderSettings & InRenderSettings)
```

Явное объявление · строки 225–225

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803225"></a>

## IDisplayClusterViewport::SetContexts

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewport.h, строка 231 · prototype

```
void IDisplayClusterViewport::SetContexts(TArray<FDisplayClusterViewport_Context> & InContexts)
```

Явное объявление · строки 231–231

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803226"></a>

## IDisplayClusterViewport::MakeProjectionMatrix

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewport.h, строка 234 · prototype

```
FMatrix IDisplayClusterViewport::MakeProjectionMatrix(float InLeft,float InRight,float InTop,float InBottom,float ZNear,float ZFar)
```

[Разбор связанной реализации](symbols-0802.md#sym-801542)

Комментарий исходника

```
Make asymmetrical projection matrix for nDisplay.
```

<a id="sym-803227"></a>

## IDisplayClusterViewport::GetCameraComponentView

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewport.h, строка 246 · prototype

```
bool IDisplayClusterViewport::GetCameraComponentView(UCameraComponent * InCameraComponent,const float InDeltaTime,const bool bUseCameraPostprocess,FMinimalViewInfo & InOutViewInfo,float * OutCustomNearClippingPlane=nullptr)
```

[Разбор связанной реализации](symbols-0802.md#sym-801583)

Комментарий исходника

```
Get View from CameraComponent

@param InCameraComponent          - Ptr to the camera component used for rendering. if this ptr is nullptr, then the active player camera is used
@param InDeltaTime                - delta time in current frame
@param bUseCameraPostprocess      - If false, then InOutViewInfo.PostProcessBlendWeight is set to 0.
@param InOutViewInfo              - ViewPoint data
@param OutCustomNearClippingPlane - Custom NCP, or a value less than zero if not defined.

@return false if the viewpoint data cannot be retrieved.
```

<a id="sym-803228"></a>

## IDisplayClusterViewport::GetPlayerCameraView

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewport.h, строка 257 · prototype

```
bool IDisplayClusterViewport::GetPlayerCameraView(UWorld * InWorld,const bool bUseCameraPostprocess,FMinimalViewInfo & InOutViewInfo,float * OutCustomNearClippingPlane=nullptr)
```

[Разбор связанной реализации](symbols-0802.md#sym-801584)

Комментарий исходника

```
Get View from current player camera

@param InWorld                    - (in)       In this world, an active game camera will be searched for.
@param bUseCameraPostprocess      - (in)       if false, then InOutViewInfo.PostProcessBlendWeight is set to 0.
@param InOutViewInfo              - (in,out)   ViewPoint data
@param OutCustomNearClippingPlane - (opt, out) Custom NCP, or a value less than zero if not defined.

@return false if the viewpoint data cannot be retrieved.
```

<a id="sym-803229"></a>

## IDisplayClusterViewport::GetOwner

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewport.h, строка 262 · function

```
class:IDisplayClusterViewportManager & IDisplayClusterViewport::GetOwner() const
```

Границы Ctags · строки 262–267

```
264 Вызывает check(false)
266 Возвращает *GetConfiguration().GetViewportManager()
```

<a id="sym-803230"></a>

## IDisplayClusterViewport::CalculateView

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewport.h, строка 282 · function

```
bool IDisplayClusterViewport::CalculateView(const uint32 InContextNum,FVector & InOutViewLocation,FRotator & InOutViewRotation,const FVector & ViewOffset,const float WorldToMeters,const float NCP,const float FCP)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 282–285

```
284 Возвращает false
```

<a id="sym-803231"></a>

## IDisplayClusterViewport::GetViewPointCameraComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewport.h, строка 290 · function

```
class:UDisplayClusterCameraComponent * IDisplayClusterViewport::GetViewPointCameraComponent() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 290–293

```
292 Возвращает nullptr
```

<a id="sym-803232"></a>

## IDisplayClusterViewport::GetViewportManager

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewport.h, строка 297 · function

```
class:IDisplayClusterViewportManager * IDisplayClusterViewport::GetViewportManager() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 297–300

```
299 Возвращает nullptr
```

<a id="sym-803233"></a>

## IDisplayClusterViewport::GetRootActor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewport.h, строка 304 · function

```
class:ADisplayClusterRootActor * IDisplayClusterViewport::GetRootActor() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 304–307

```
306 Возвращает nullptr
```

<a id="sym-803234"></a>

## IDisplayClusterViewport::GetRenderMode

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewport.h, строка 311 · function

```
EDisplayClusterRenderFrameMode IDisplayClusterViewport::GetRenderMode() const
```

AST · строки 311–314

```
313 Возвращает EDisplayClusterRenderFrameMode::Unknown
```

<a id="sym-803235"></a>

## IDisplayClusterViewport::GetCurrentWorld

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewport.h, строка 318 · function

```
class:UWorld * IDisplayClusterViewport::GetCurrentWorld() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 318–321

```
320 Возвращает nullptr
```

<a id="sym-803236"></a>

## IDisplayClusterViewport::IsSceneOpened

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewport.h, строка 325 · function

```
bool IDisplayClusterViewport::IsSceneOpened() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 325–328

```
327 Возвращает false
```

<a id="sym-803237"></a>

## IDisplayClusterViewport::IsCurrentWorldHasAnyType

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewport.h, строка 332 · function

```
bool IDisplayClusterViewport::IsCurrentWorldHasAnyType(const EWorldType::Type InWorldType1,const EWorldType::Type InWorldType2=EWorldType::None,const EWorldType::Type InWorldType3=EWorldType::None) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 332–335

```
334 Возвращает false
```

<a id="sym-803238"></a>

## IDisplayClusterViewport::SetupViewPoint

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewport.h, строка 344 · function

```
bool IDisplayClusterViewport::SetupViewPoint(struct FMinimalViewInfo & InOutViewInfo)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 344–347

```
346 Возвращает false
```

<a id="sym-803239"></a>

## IDisplayClusterViewportConfiguration::~IDisplayClusterViewportConfiguration

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportConfiguration.h, строка 23 · prototype

```
IDisplayClusterViewportConfiguration::~IDisplayClusterViewportConfiguration()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-803240"></a>

## IDisplayClusterViewportConfiguration::SetRootActor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportConfiguration.h, строка 31 · prototype

```
void IDisplayClusterViewportConfiguration::SetRootActor(const EDisplayClusterRootActorType InRootActorType,const ADisplayClusterRootActor * InRootActor)
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803241"></a>

## IDisplayClusterViewportConfiguration::SetExclusiveLockOnRootActors

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportConfiguration.h, строка 40 · prototype

```
void IDisplayClusterViewportConfiguration::SetExclusiveLockOnRootActors(const bool bLocked)
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803242"></a>

## IDisplayClusterViewportConfiguration::IsRootActorLockedByThis

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportConfiguration.h, строка 48 · prototype

```
bool IDisplayClusterViewportConfiguration::IsRootActorLockedByThis(const ADisplayClusterRootActor * InRootActor) const
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803243"></a>

## IDisplayClusterViewportConfiguration::SetPreviewSettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportConfiguration.h, строка 55 · prototype

```
void IDisplayClusterViewportConfiguration::SetPreviewSettings(const FDisplayClusterViewport_PreviewSettings & InPreviewSettings)
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803244"></a>

## IDisplayClusterViewportConfiguration::GetPreviewSettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportConfiguration.h, строка 58 · prototype

```
const FDisplayClusterViewport_PreviewSettings & IDisplayClusterViewportConfiguration::GetPreviewSettings() const
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803245"></a>

## IDisplayClusterViewportConfiguration::SetExternalOverscan

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportConfiguration.h, строка 68 · prototype

```
void IDisplayClusterViewportConfiguration::SetExternalOverscan(bool bInEnable,const float * InOverscanOverride=nullptr)
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803246"></a>

## IDisplayClusterViewportConfiguration::SetRenderResolutionScale

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportConfiguration.h, строка 75 · prototype

```
void IDisplayClusterViewportConfiguration::SetRenderResolutionScale(const float InScale)
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803247"></a>

## IDisplayClusterViewportConfiguration::UpdateConfigurationForClusterNode

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportConfiguration.h, строка 86 · prototype

```
bool IDisplayClusterViewportConfiguration::UpdateConfigurationForClusterNode(EDisplayClusterRenderFrameMode InRenderMode,const UWorld * InWorld,const FString & InClusterNodeId,const uint32 * InFrameNumberOverride=nullptr)
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803248"></a>

## IDisplayClusterViewportConfiguration::UpdateConfigurationForViewportsList

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportConfiguration.h, строка 101 · prototype

```
bool IDisplayClusterViewportConfiguration::UpdateConfigurationForViewportsList(EDisplayClusterRenderFrameMode InRenderMode,const UWorld * InWorld,const TArray<FString> & InViewportNames,const uint32 * InFrameNumberOverride=nullptr)
```

Явное объявление · строки 101–101

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803249"></a>

## IDisplayClusterViewportConfiguration::ReleaseConfiguration

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportConfiguration.h, строка 108 · prototype

```
void IDisplayClusterViewportConfiguration::ReleaseConfiguration()
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803250"></a>

## IDisplayClusterViewportConfiguration::GetProxy

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportConfiguration.h, строка 112 · prototype

```
const class IDisplayClusterViewportConfigurationProxy & IDisplayClusterViewportConfiguration::GetProxy() const
```

Явное объявление · строки 112–112

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803251"></a>

## IDisplayClusterViewportConfiguration::GetViewportManager

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportConfiguration.h, строка 115 · prototype

```
IDisplayClusterViewportManager * IDisplayClusterViewportConfiguration::GetViewportManager() const
```

Явное объявление · строки 115–115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803252"></a>

## IDisplayClusterViewportConfiguration::GetCurrentWorld

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportConfiguration.h, строка 120 · prototype

```
UWorld * IDisplayClusterViewportConfiguration::GetCurrentWorld() const
```

Явное объявление · строки 120–120

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803253"></a>

## IDisplayClusterViewportConfiguration::GetRootActorWorldDeltaSeconds

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportConfiguration.h, строка 123 · prototype

```
float IDisplayClusterViewportConfiguration::GetRootActorWorldDeltaSeconds(const EDisplayClusterRootActorType InRootActorType=EDisplayClusterRootActorType::Scene) const
```

Явное объявление · строки 123–123

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803254"></a>

## IDisplayClusterViewportConfiguration::GetRootActor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportConfiguration.h, строка 131 · prototype

```
ADisplayClusterRootActor * IDisplayClusterViewportConfiguration::GetRootActor(const EDisplayClusterRootActorType InRootActorType) const
```

Явное объявление · строки 131–131

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803255"></a>

## IDisplayClusterViewportConfiguration::GetConfigurationData

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportConfiguration.h, строка 136 · prototype

```
const UDisplayClusterConfigurationData * IDisplayClusterViewportConfiguration::GetConfigurationData() const
```

Явное объявление · строки 136–136

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803256"></a>

## IDisplayClusterViewportConfiguration::GetStageSettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportConfiguration.h, строка 141 · prototype

```
const FDisplayClusterConfigurationICVFX_StageSettings * IDisplayClusterViewportConfiguration::GetStageSettings() const
```

Явное объявление · строки 141–141

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803257"></a>

## IDisplayClusterViewportConfiguration::GetConfigurationRenderFrameSettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportConfiguration.h, строка 146 · prototype

```
const FDisplayClusterConfigurationRenderFrame * IDisplayClusterViewportConfiguration::GetConfigurationRenderFrameSettings() const
```

Явное объявление · строки 146–146

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803258"></a>

## IDisplayClusterViewportConfiguration::IsCurrentWorldHasAnyType

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportConfiguration.h, строка 151 · prototype

```
bool IDisplayClusterViewportConfiguration::IsCurrentWorldHasAnyType(const EWorldType::Type InWorldType1,const EWorldType::Type InWorldType2=EWorldType::None,const EWorldType::Type InWorldType3=EWorldType::None) const
```

Явное объявление · строки 151–151

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803259"></a>

## IDisplayClusterViewportConfiguration::IsRootActorWorldHasAnyType

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportConfiguration.h, строка 160 · prototype

```
bool IDisplayClusterViewportConfiguration::IsRootActorWorldHasAnyType(const EDisplayClusterRootActorType InRootActorType,const EWorldType::Type InWorldType1,const EWorldType::Type InWorldType2=EWorldType::None,const EWorldType::Type InWorldType3=EWorldType::None) const
```

Явное объявление · строки 160–160

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803260"></a>

## IDisplayClusterViewportConfiguration::IsSceneOpened

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportConfiguration.h, строка 170 · prototype

```
bool IDisplayClusterViewportConfiguration::IsSceneOpened() const
```

Явное объявление · строки 170–170

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803261"></a>

## IDisplayClusterViewportConfiguration::IsICVFXEnabled

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportConfiguration.h, строка 173 · prototype

```
bool IDisplayClusterViewportConfiguration::IsICVFXEnabled() const
```

Явное объявление · строки 173–173

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803262"></a>

## IDisplayClusterViewportConfiguration::IsMediaAvailable

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportConfiguration.h, строка 181 · prototype

```
bool IDisplayClusterViewportConfiguration::IsMediaAvailable() const
```

Явное объявление · строки 181–181

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803263"></a>

## IDisplayClusterViewportConfiguration::IsPreviewRendering

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportConfiguration.h, строка 184 · prototype

```
bool IDisplayClusterViewportConfiguration::IsPreviewRendering() const
```

Явное объявление · строки 184–184

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803264"></a>

## IDisplayClusterViewportConfiguration::IsClusterRendering

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportConfiguration.h, строка 187 · prototype

```
bool IDisplayClusterViewportConfiguration::IsClusterRendering() const
```

Явное объявление · строки 187–187

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803265"></a>

## IDisplayClusterViewportConfiguration::IsMoviePipelineRendering

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportConfiguration.h, строка 190 · prototype

```
bool IDisplayClusterViewportConfiguration::IsMoviePipelineRendering() const
```

Явное объявление · строки 190–190

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803266"></a>

## IDisplayClusterViewportConfiguration::IsTechvisEnabled

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportConfiguration.h, строка 193 · prototype

```
bool IDisplayClusterViewportConfiguration::IsTechvisEnabled() const
```

Явное объявление · строки 193–193

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803267"></a>

## IDisplayClusterViewportConfiguration::IsPreviewInGameEnabled

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportConfiguration.h, строка 196 · prototype

```
bool IDisplayClusterViewportConfiguration::IsPreviewInGameEnabled() const
```

Явное объявление · строки 196–196

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803268"></a>

## IDisplayClusterViewportConfiguration::IsRootActorExclusivelyLocked

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportConfiguration.h, строка 208 · prototype

```
bool IDisplayClusterViewportConfiguration::IsRootActorExclusivelyLocked() const
```

Явное объявление · строки 208–208

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803269"></a>

## IDisplayClusterViewportConfiguration::IsClusterNodeRenderingOffscreen

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportConfiguration.h, строка 222 · prototype

```
bool IDisplayClusterViewportConfiguration::IsClusterNodeRenderingOffscreen() const
```

Явное объявление · строки 222–222

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803270"></a>

## IDisplayClusterViewportConfiguration::GetRenderModeForPIE

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportConfiguration.h, строка 225 · prototype

```
EDisplayClusterRenderFrameMode IDisplayClusterViewportConfiguration::GetRenderModeForPIE() const
```

Явное объявление · строки 225–225

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803271"></a>

## IDisplayClusterViewportConfiguration::GetClusterNodeId

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportConfiguration.h, строка 228 · prototype

```
const FString & IDisplayClusterViewportConfiguration::GetClusterNodeId() const
```

Явное объявление · строки 228–228

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803272"></a>

## IDisplayClusterViewportConfiguration::GetWorldToMeters

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportConfiguration.h, строка 231 · prototype

```
const float IDisplayClusterViewportConfiguration::GetWorldToMeters() const
```

Явное объявление · строки 231–231

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803273"></a>

## IDisplayClusterViewportConfiguration::GetViewPerViewportAmount

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportConfiguration.h, строка 234 · prototype

```
int32 IDisplayClusterViewportConfiguration::GetViewPerViewportAmount() const
```

Явное объявление · строки 234–234

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803274"></a>

## IDisplayClusterViewportConfigurationProxy::~IDisplayClusterViewportConfigurationProxy

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportConfigurationProxy.h, строка 16 · prototype

```
IDisplayClusterViewportConfigurationProxy::~IDisplayClusterViewportConfigurationProxy()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-803275"></a>

## IDisplayClusterViewportConfigurationProxy::GetViewportManagerProxy_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportConfigurationProxy.h, строка 20 · prototype

```
IDisplayClusterViewportManagerProxy * IDisplayClusterViewportConfigurationProxy::GetViewportManagerProxy_RenderThread() const
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803276"></a>

## IDisplayClusterViewportConfigurationProxy::IsPreviewRendering_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportConfigurationProxy.h, строка 23 · prototype

```
bool IDisplayClusterViewportConfigurationProxy::IsPreviewRendering_RenderThread() const
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803277"></a>

## IDisplayClusterViewportConfigurationProxy::IsICVFXEnabled_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportConfigurationProxy.h, строка 26 · prototype

```
bool IDisplayClusterViewportConfigurationProxy::IsICVFXEnabled_RenderThread() const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803278"></a>

## IDisplayClusterViewportConfigurationProxy::GetRenderMode_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportConfigurationProxy.h, строка 29 · prototype

```
EDisplayClusterRenderFrameMode IDisplayClusterViewportConfigurationProxy::GetRenderMode_RenderThread() const
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803279"></a>

## IDisplayClusterViewportConfigurationProxy::GetClusterNodeId_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportConfigurationProxy.h, строка 32 · prototype

```
const FString & IDisplayClusterViewportConfigurationProxy::GetClusterNodeId_RenderThread() const
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803280"></a>

## IDisplayClusterViewportManager::Release

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportManager.h, строка 33 · prototype

```
void IDisplayClusterViewportManager::Release()
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803281"></a>

## IDisplayClusterViewportManager::~IDisplayClusterViewportManager

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportManager.h, строка 35 · prototype

```
IDisplayClusterViewportManager::~IDisplayClusterViewportManager()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-803282"></a>

## IDisplayClusterViewportManager::CreateViewportManager

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportManager.h, строка 42 · prototype

```
TSharedRef<IDisplayClusterViewportManager,ESPMode::ThreadSafe> IDisplayClusterViewportManager::CreateViewportManager()
```

[Разбор связанной реализации](symbols-0802.md#sym-801167)

Комментарий исходника

```
Static viewport manager instance constructor.
This function is needed for external modules that may need their own instance of ViewportManager, 
which will be used to generate preview images with their own rendering settings.
```

<a id="sym-803283"></a>

## IDisplayClusterViewportManager::ToSharedPtr

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportManager.h, строка 45 · prototype

```
TSharedPtr<IDisplayClusterViewportManager,ESPMode::ThreadSafe> IDisplayClusterViewportManager::ToSharedPtr()
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803284"></a>

## IDisplayClusterViewportManager::ToSharedPtr

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportManager.h, строка 46 · prototype

```
TSharedPtr<const IDisplayClusterViewportManager,ESPMode::ThreadSafe> IDisplayClusterViewportManager::ToSharedPtr() const
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803285"></a>

## IDisplayClusterViewportManager::ToSharedRef

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportManager.h, строка 49 · prototype

```
TSharedRef<class FDisplayClusterViewportManager,ESPMode::ThreadSafe> IDisplayClusterViewportManager::ToSharedRef()
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803286"></a>

## IDisplayClusterViewportManager::ToSharedRef

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportManager.h, строка 50 · prototype

```
TSharedRef<const class FDisplayClusterViewportManager,ESPMode::ThreadSafe> IDisplayClusterViewportManager::ToSharedRef() const
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803287"></a>

## IDisplayClusterViewportManager::GetProxy

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportManager.h, строка 53 · prototype

```
const IDisplayClusterViewportManagerProxy * IDisplayClusterViewportManager::GetProxy() const
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803288"></a>

## IDisplayClusterViewportManager::GetProxy

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportManager.h, строка 54 · prototype

```
IDisplayClusterViewportManagerProxy * IDisplayClusterViewportManager::GetProxy()
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803289"></a>

## IDisplayClusterViewportManager::GetConfiguration

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportManager.h, строка 57 · prototype

```
IDisplayClusterViewportConfiguration & IDisplayClusterViewportManager::GetConfiguration()
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803290"></a>

## IDisplayClusterViewportManager::GetConfiguration

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportManager.h, строка 58 · prototype

```
const IDisplayClusterViewportConfiguration & IDisplayClusterViewportManager::GetConfiguration() const
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803291"></a>

## IDisplayClusterViewportManager::GetConfigurationRef

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportManager.h, строка 61 · prototype

```
const TSharedRef<IDisplayClusterViewportConfiguration,ESPMode::ThreadSafe> IDisplayClusterViewportManager::GetConfigurationRef()
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803292"></a>

## IDisplayClusterViewportManager::GetConfigurationRef

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportManager.h, строка 62 · prototype

```
const TSharedRef<const IDisplayClusterViewportConfiguration,ESPMode::ThreadSafe> IDisplayClusterViewportManager::GetConfigurationRef() const
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803293"></a>

## IDisplayClusterViewportManager::GetViewportManagerPreview

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportManager.h, строка 66 · prototype

```
IDisplayClusterViewportManagerPreview & IDisplayClusterViewportManager::GetViewportManagerPreview()
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803294"></a>

## IDisplayClusterViewportManager::GetViewportManagerPreview

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportManager.h, строка 67 · prototype

```
const IDisplayClusterViewportManagerPreview & IDisplayClusterViewportManager::GetViewportManagerPreview() const
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803295"></a>

## IDisplayClusterViewportManager::BeginNewFrame

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportManager.h, строка 79 · prototype

```
bool IDisplayClusterViewportManager::BeginNewFrame(FViewport * InViewport,FDisplayClusterRenderFrame & OutRenderFrame)
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803296"></a>

## IDisplayClusterViewportManager::InitializeNewFrame

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportManager.h, строка 86 · prototype

```
void IDisplayClusterViewportManager::InitializeNewFrame()
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803297"></a>

## IDisplayClusterViewportManager::FinalizeNewFrame

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportManager.h, строка 93 · prototype

```
void IDisplayClusterViewportManager::FinalizeNewFrame()
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803298"></a>

## IDisplayClusterViewportManager::CreateViewFamilyConstructionValues

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportManager.h, строка 106 · prototype

```
FSceneViewFamily::ConstructionValues IDisplayClusterViewportManager::CreateViewFamilyConstructionValues(const FDisplayClusterRenderFrameTarget & InFrameTarget,FSceneInterface * InScene,FEngineShowFlags InEngineShowFlags,const bool bInAdditionalViewFamily) const
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803299"></a>

## IDisplayClusterViewportManager::SetupEngineShowFlags

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportManager.h, строка 114 · prototype

```
void IDisplayClusterViewportManager::SetupEngineShowFlags(const EDisplayClusterViewportCaptureMode InMode,FEngineShowFlags & InOutEngineShowFlags)
```

[Разбор связанной реализации](symbols-0802.md#sym-801169)

Комментарий исходника

```
This function sets the engine flags corresponding to the rendering mode.
```

<a id="sym-803300"></a>

## IDisplayClusterViewportManager::SetupSceneView

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportManager.h, строка 117 · prototype

```
void IDisplayClusterViewportManager::SetupSceneView(const EDisplayClusterViewportCaptureMode InMode,FSceneViewFamily & InOutViewFamily,FSceneView & InOutView)
```

[Разбор связанной реализации](symbols-0802.md#sym-801168)

Комментарий исходника

```
Sets the ViewFamily and SceneView properties correspond to the rendering mode.
```

<a id="sym-803301"></a>

## IDisplayClusterViewportManager::ConfigureViewFamily

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportManager.h, строка 128 · prototype

```
void IDisplayClusterViewportManager::ConfigureViewFamily(const FDisplayClusterRenderFrameTarget & InFrameTarget,const FDisplayClusterRenderFrameTargetViewFamily & InFrameViewFamily,FSceneViewFamilyContext & InOutViewFamily)
```

Явное объявление · строки 128–128

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803302"></a>

## IDisplayClusterViewportManager::PostConfigureViewFamily

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportManager.h, строка 147 · prototype

```
void IDisplayClusterViewportManager::PostConfigureViewFamily(const FDisplayClusterRenderFrameTarget & InFrameTarget,const FDisplayClusterRenderFrameTargetViewFamily & InFrameViewFamily,FSceneViewFamilyContext & InOutViewFamily,const TArray<FSceneView * > & InOutViews,const EDisplayClusterViewportRenderingFlags InRenderingFlags=EDisplayClusterViewportRenderingFlags::None,const float InDPIScale=1.f)
```

Явное объявление · строки 147–147

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803303"></a>

## IDisplayClusterViewportManager::RenderFrame

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportManager.h, строка 156 · prototype

```
void IDisplayClusterViewportManager::RenderFrame(FViewport * InViewport)
```

Явное объявление · строки 156–156

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803304"></a>

## IDisplayClusterViewportManager::AddReferencedObjects

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportManager.h, строка 159 · prototype

```
void IDisplayClusterViewportManager::AddReferencedObjects(FReferenceCollector & Collector)
```

Явное объявление · строки 159–159

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803305"></a>

## IDisplayClusterViewportManager::FindViewport

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportManager.h, строка 170 · prototype

```
IDisplayClusterViewport * IDisplayClusterViewportManager::FindViewport(const FString & InViewportId) const
```

Явное объявление · строки 170–170

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803306"></a>

## IDisplayClusterViewportManager::FindViewport

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportManager.h, строка 181 · prototype

```
IDisplayClusterViewport * IDisplayClusterViewportManager::FindViewport(const int32 StereoViewIndex,uint32 * OutContextNum=nullptr) const
```

Явное объявление · строки 181–181

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803307"></a>

## IDisplayClusterViewportManager::GetCurrentRenderFrameViewports

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportManager.h, строка 189 · prototype

```
const TArrayView<TSharedPtr<IDisplayClusterViewport,ESPMode::ThreadSafe>> IDisplayClusterViewportManager::GetCurrentRenderFrameViewports() const
```

Явное объявление · строки 189–189

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803308"></a>

## IDisplayClusterViewportManager::GetEntireClusterViewports

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportManager.h, строка 197 · prototype

```
const TArrayView<TSharedPtr<IDisplayClusterViewport,ESPMode::ThreadSafe>> IDisplayClusterViewportManager::GetEntireClusterViewports() const
```

Явное объявление · строки 197–197

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803309"></a>

## IDisplayClusterViewportManager::GetEntireClusterViewportsForWarpPolicy

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportManager.h, строка 206 · prototype

```
TArray<TSharedPtr<IDisplayClusterViewport,ESPMode::ThreadSafe>> IDisplayClusterViewportManager::GetEntireClusterViewportsForWarpPolicy(const TSharedPtr<IDisplayClusterWarpPolicy> & InWarpPolicy) const
```

Явное объявление · строки 206–206

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803310"></a>

## IDisplayClusterViewportManager::MarkComponentGeometryDirty

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportManager.h, строка 214 · prototype

```
void IDisplayClusterViewportManager::MarkComponentGeometryDirty(const FName InComponentName=NAME_None)
```

Явное объявление · строки 214–214

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803311"></a>

## IDisplayClusterViewportManager::CalcSceneView

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportManager.h, строка 228 · prototype

```
class:FSceneView * IDisplayClusterViewportManager::CalcSceneView(class ULocalPlayer * LocalPlayer,class FSceneViewFamily * ViewFamily,FVector & OutViewLocation,FRotator & OutViewRotation,class FViewport * Viewport,class FViewElementDrawer * ViewDrawer,int32 StereoViewIndex)
```

Явное объявление · строки 228–228

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803312"></a>

## IDisplayClusterViewportManager::GetViewports

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportManager.h, строка 240 · function

```
const TArrayView<IDisplayClusterViewport * > IDisplayClusterViewportManager::GetViewports() const
```

AST · строки 240–243

```
242 Возвращает TArrayView<IDisplayClusterViewport*>()
```

<a id="sym-803313"></a>

## IDisplayClusterViewportManager::GetRenderMode

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportManager.h, строка 249 · function

```
EDisplayClusterRenderFrameMode IDisplayClusterViewportManager::GetRenderMode() const
```

AST · строки 249–252

```
251 Возвращает EDisplayClusterRenderFrameMode::Unknown
```

<a id="sym-803314"></a>

## IDisplayClusterViewportManager::GetCurrentWorld

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportManager.h, строка 255 · function

```
UWorld * IDisplayClusterViewportManager::GetCurrentWorld() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 255–258

```
257 Возвращает nullptr
```

<a id="sym-803315"></a>

## IDisplayClusterViewportManager::GetRootActor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportManager.h, строка 261 · function

```
ADisplayClusterRootActor * IDisplayClusterViewportManager::GetRootActor() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 261–264

```
263 Возвращает nullptr
```

<a id="sym-803316"></a>

## IDisplayClusterViewportManager::IsSceneOpened

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportManager.h, строка 271 · function

```
bool IDisplayClusterViewportManager::IsSceneOpened() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 271–274

```
273 Возвращает false
```

<a id="sym-803317"></a>

## IDisplayClusterViewportManager::UpdateConfiguration

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportManager.h, строка 289 · function

```
bool IDisplayClusterViewportManager::UpdateConfiguration(EDisplayClusterRenderFrameMode InRenderMode,const FString & InClusterNodeId,class ADisplayClusterRootActor * InRootActorPtr,const struct FDisplayClusterPreviewSettings * InPreviewSettings=nullptr)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 289–292

```
291 Возвращает false
```

<a id="sym-803318"></a>

## IDisplayClusterViewportManager::UpdateCustomConfiguration

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportManager.h, строка 306 · function

```
bool IDisplayClusterViewportManager::UpdateCustomConfiguration(EDisplayClusterRenderFrameMode InRenderMode,const TArray<FString> & InViewportNames,class ADisplayClusterRootActor * InRootActorPtr)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 306–309

```
308 Возвращает false
```

<a id="sym-803319"></a>

## IDisplayClusterViewportManager::BeginNewFrame

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportManager.h, строка 322 · function

```
bool IDisplayClusterViewportManager::BeginNewFrame(FViewport * InViewport,UWorld * InWorld,FDisplayClusterRenderFrame & OutRenderFrame)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 322–325

```
324 Возвращает false
```

<a id="sym-803320"></a>

## IDisplayClusterViewportManager::RenderInEditor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportManager.h, строка 342 · function

```
bool IDisplayClusterViewportManager::RenderInEditor(FDisplayClusterRenderFrame & InRenderFrame,FViewport * InViewport,const uint32 InFirstViewportNum,const int32 InViewportsAmount,int32 & OutViewportsAmount,bool & bOutFrameRendered)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 342–345

```
344 Возвращает false
```

<a id="sym-803321"></a>

## IDisplayClusterViewportManagerPreview::~IDisplayClusterViewportManagerPreview

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportManagerPreview.h, строка 17 · prototype

```
IDisplayClusterViewportManagerPreview::~IDisplayClusterViewportManagerPreview()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-803322"></a>

## IDisplayClusterViewportManagerPreview::ToSharedPtr

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportManagerPreview.h, строка 21 · prototype

```
TSharedPtr<IDisplayClusterViewportManagerPreview,ESPMode::ThreadSafe> IDisplayClusterViewportManagerPreview::ToSharedPtr()
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803323"></a>

## IDisplayClusterViewportManagerPreview::ToSharedPtr

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportManagerPreview.h, строка 22 · prototype

```
TSharedPtr<const IDisplayClusterViewportManagerPreview,ESPMode::ThreadSafe> IDisplayClusterViewportManagerPreview::ToSharedPtr() const
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803324"></a>

## IDisplayClusterViewportManagerPreview::GetConfiguration

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportManagerPreview.h, строка 25 · prototype

```
IDisplayClusterViewportConfiguration & IDisplayClusterViewportManagerPreview::GetConfiguration()
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803325"></a>

## IDisplayClusterViewportManagerPreview::GetConfiguration

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportManagerPreview.h, строка 26 · prototype

```
const IDisplayClusterViewportConfiguration & IDisplayClusterViewportManagerPreview::GetConfiguration() const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803326"></a>

## IDisplayClusterViewportManagerPreview::UpdateEntireClusterPreviewRender

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportManagerPreview.h, строка 37 · prototype

```
void IDisplayClusterViewportManagerPreview::UpdateEntireClusterPreviewRender(bool bEnablePreviewRendering)
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803327"></a>

## IDisplayClusterViewportManagerPreview::ResetEntireClusterPreviewRendering

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportManagerPreview.h, строка 40 · prototype

```
void IDisplayClusterViewportManagerPreview::ResetEntireClusterPreviewRendering()
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803328"></a>

## IDisplayClusterViewportManagerPreview::InitializeClusterNodePreview

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportManagerPreview.h, строка 52 · prototype

```
bool IDisplayClusterViewportManagerPreview::InitializeClusterNodePreview(const EDisplayClusterRenderFrameMode InRenderMode,UWorld * InWorld,const FString & InClusterNodeId,FViewport * InViewport)
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803329"></a>

## IDisplayClusterViewportManagerPreview::RenderClusterNodePreview

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportManagerPreview.h, строка 63 · prototype

```
int32 IDisplayClusterViewportManagerPreview::RenderClusterNodePreview(const int32 InViewportsAmmount,FViewport * InViewport=nullptr,FCanvas * SceneCanvas=nullptr)
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803330"></a>

## IDisplayClusterViewportManagerPreview::GetEntireClusterPreviewViewports

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportManagerPreview.h, строка 71 · prototype

```
const TArray<TSharedPtr<IDisplayClusterViewportPreview,ESPMode::ThreadSafe>> IDisplayClusterViewportManagerPreview::GetEntireClusterPreviewViewports() const
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803331"></a>

## IDisplayClusterViewportManagerPreview::DECLARE_DELEGATE

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportManagerPreview.h, строка 73 · prototype

```
IDisplayClusterViewportManagerPreview::DECLARE_DELEGATE(FOnOnEntireClusterPreviewGenerated)
```

Явное объявление · строки 73–73

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnOnEntireClusterPreviewGenerated). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-803332"></a>

## IDisplayClusterViewportManagerPreview::GetOnEntireClusterPreviewGenerated

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportManagerPreview.h, строка 75 · prototype

```
FOnOnEntireClusterPreviewGenerated & IDisplayClusterViewportManagerPreview::GetOnEntireClusterPreviewGenerated()
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803333"></a>

## IDisplayClusterViewportManagerPreview::DECLARE_DELEGATE_OneParam

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportManagerPreview.h, строка 77 · prototype

```
IDisplayClusterViewportManagerPreview::DECLARE_DELEGATE_OneParam(FOnOnClusterNodePreviewGenerated,const FString &)
```

Явное объявление · строки 77–77

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnOnClusterNodePreviewGenerated,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-803334"></a>

## IDisplayClusterViewportManagerPreview::GetOnClusterNodePreviewGenerated

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportManagerPreview.h, строка 79 · prototype

```
FOnOnClusterNodePreviewGenerated & IDisplayClusterViewportManagerPreview::GetOnClusterNodePreviewGenerated()
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803335"></a>

## IDisplayClusterViewportManagerProxy::~IDisplayClusterViewportManagerProxy

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportManagerProxy.h, строка 14 · prototype

```
IDisplayClusterViewportManagerProxy::~IDisplayClusterViewportManagerProxy()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-803336"></a>

## IDisplayClusterViewportManagerProxy::ToSharedPtr

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportManagerProxy.h, строка 18 · prototype

```
TSharedPtr<IDisplayClusterViewportManagerProxy,ESPMode::ThreadSafe> IDisplayClusterViewportManagerProxy::ToSharedPtr()
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803337"></a>

## IDisplayClusterViewportManagerProxy::ToSharedPtr

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportManagerProxy.h, строка 19 · prototype

```
TSharedPtr<const IDisplayClusterViewportManagerProxy,ESPMode::ThreadSafe> IDisplayClusterViewportManagerProxy::ToSharedPtr() const
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803338"></a>

## IDisplayClusterViewportManagerProxy::GetConfigurationProxy

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportManagerProxy.h, строка 22 · prototype

```
const IDisplayClusterViewportConfigurationProxy & IDisplayClusterViewportManagerProxy::GetConfigurationProxy() const
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803339"></a>

## IDisplayClusterViewportManagerProxy::FindViewport_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportManagerProxy.h, строка 32 · prototype

```
IDisplayClusterViewportProxy * IDisplayClusterViewportManagerProxy::FindViewport_RenderThread(const FString & InViewportId) const
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803340"></a>

## IDisplayClusterViewportManagerProxy::FindViewport_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportManagerProxy.h, строка 43 · prototype

```
IDisplayClusterViewportProxy * IDisplayClusterViewportManagerProxy::FindViewport_RenderThread(const int32 StereoViewIndex,uint32 * OutContextNum=nullptr) const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803341"></a>

## IDisplayClusterViewportManagerProxy::GetViewports_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportManagerProxy.h, строка 51 · prototype

```
const TArrayView<TSharedPtr<IDisplayClusterViewportProxy,ESPMode::ThreadSafe>> IDisplayClusterViewportManagerProxy::GetViewports_RenderThread() const
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803342"></a>

## IDisplayClusterViewportManagerProxy::GetFrameTargets_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportManagerProxy.h, строка 63 · prototype

```
bool IDisplayClusterViewportManagerProxy::GetFrameTargets_RenderThread(TArray<FRHITexture * > & OutFrameResources,TArray<FIntPoint> & OutTargetOffsets,TArray<FRHITexture * > * OutAdditionalFrameResources=nullptr) const
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803343"></a>

## IDisplayClusterViewportManagerProxy::ResolveFrameTargetToBackBuffer_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportManagerProxy.h, строка 75 · prototype

```
bool IDisplayClusterViewportManagerProxy::ResolveFrameTargetToBackBuffer_RenderThread(FRHICommandListImmediate & RHICmdList,const uint32 InContextNum,const int32 DestArrayIndex,FRHITexture * DstBackBuffer,FVector2D WindowSize) const
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803344"></a>

## IDisplayClusterViewportManagerProxy::GetRenderMode

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportManagerProxy.h, строка 81 · function

```
EDisplayClusterRenderFrameMode IDisplayClusterViewportManagerProxy::GetRenderMode() const
```

AST · строки 81–84

```
83 Возвращает EDisplayClusterRenderFrameMode::Unknown
```

<a id="sym-803345"></a>

## IDisplayClusterViewportPreview::~IDisplayClusterViewportPreview

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportPreview.h, строка 18 · prototype

```
IDisplayClusterViewportPreview::~IDisplayClusterViewportPreview()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-803346"></a>

## IDisplayClusterViewportPreview::ToSharedPtr

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportPreview.h, строка 22 · prototype

```
TSharedPtr<IDisplayClusterViewportPreview,ESPMode::ThreadSafe> IDisplayClusterViewportPreview::ToSharedPtr()
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803347"></a>

## IDisplayClusterViewportPreview::ToSharedPtr

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportPreview.h, строка 23 · prototype

```
TSharedPtr<const IDisplayClusterViewportPreview,ESPMode::ThreadSafe> IDisplayClusterViewportPreview::ToSharedPtr() const
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803348"></a>

## IDisplayClusterViewportPreview::GetConfiguration

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportPreview.h, строка 26 · prototype

```
IDisplayClusterViewportConfiguration & IDisplayClusterViewportPreview::GetConfiguration()
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803349"></a>

## IDisplayClusterViewportPreview::GetConfiguration

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportPreview.h, строка 27 · prototype

```
const IDisplayClusterViewportConfiguration & IDisplayClusterViewportPreview::GetConfiguration() const
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803350"></a>

## IDisplayClusterViewportPreview::GetId

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportPreview.h, строка 30 · prototype

```
FString IDisplayClusterViewportPreview::GetId() const
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803351"></a>

## IDisplayClusterViewportPreview::GetClusterNodeId

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportPreview.h, строка 33 · prototype

```
FString IDisplayClusterViewportPreview::GetClusterNodeId() const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803352"></a>

## IDisplayClusterViewportPreview::GetOwningViewport

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportPreview.h, строка 36 · prototype

```
TSharedPtr<IDisplayClusterViewport,ESPMode::ThreadSafe> IDisplayClusterViewportPreview::GetOwningViewport() const
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803353"></a>

## IDisplayClusterViewportPreview::HasAnyFlags

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportPreview.h, строка 39 · prototype

```
bool IDisplayClusterViewportPreview::HasAnyFlags(const EDisplayClusterViewportPreviewFlags InPreviewFlags) const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803354"></a>

## IDisplayClusterViewportPreview::GetPreviewTextureRenderTarget2D

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportPreview.h, строка 42 · prototype

```
UTextureRenderTarget2D * IDisplayClusterViewportPreview::GetPreviewTextureRenderTarget2D() const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803355"></a>

## IDisplayClusterViewportPreview::GetPreviewMeshComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportPreview.h, строка 45 · prototype

```
UMeshComponent * IDisplayClusterViewportPreview::GetPreviewMeshComponent() const
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803356"></a>

## IDisplayClusterViewportPreview::GetPreviewEditableMeshComponent

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportPreview.h, строка 48 · prototype

```
UMeshComponent * IDisplayClusterViewportPreview::GetPreviewEditableMeshComponent() const
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803357"></a>

## IDisplayClusterViewportPreview::GetViewport

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportPreview.h, строка 52 · function

```
IDisplayClusterViewport * IDisplayClusterViewportPreview::GetViewport() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 52–53

```
53 Возвращает nullptr
```

<a id="sym-803358"></a>

## IDisplayClusterViewportProxy::~IDisplayClusterViewportProxy

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportProxy.h, строка 29 · prototype

```
IDisplayClusterViewportProxy::~IDisplayClusterViewportProxy()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-803359"></a>

## IDisplayClusterViewportProxy::ToSharedPtr

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportProxy.h, строка 33 · prototype

```
TSharedPtr<IDisplayClusterViewportProxy,ESPMode::ThreadSafe> IDisplayClusterViewportProxy::ToSharedPtr()
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803360"></a>

## IDisplayClusterViewportProxy::ToSharedPtr

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportProxy.h, строка 34 · prototype

```
TSharedPtr<const IDisplayClusterViewportProxy,ESPMode::ThreadSafe> IDisplayClusterViewportProxy::ToSharedPtr() const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803361"></a>

## IDisplayClusterViewportProxy::ToSharedRef

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportProxy.h, строка 37 · prototype

```
TSharedRef<IDisplayClusterViewportProxy,ESPMode::ThreadSafe> IDisplayClusterViewportProxy::ToSharedRef()
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803362"></a>

## IDisplayClusterViewportProxy::ToSharedRef

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportProxy.h, строка 38 · prototype

```
TSharedRef<const IDisplayClusterViewportProxy,ESPMode::ThreadSafe> IDisplayClusterViewportProxy::ToSharedRef() const
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803363"></a>

## IDisplayClusterViewportProxy::GetViewportFlags

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportProxy.h, строка 41 · prototype

```
EDisplayClusterViewportFlags IDisplayClusterViewportProxy::GetViewportFlags() const
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803364"></a>

## IDisplayClusterViewportProxy::GetBaseId

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportProxy.h, строка 48 · prototype

```
FString IDisplayClusterViewportProxy::GetBaseId() const
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803365"></a>

## IDisplayClusterViewportProxy::GetId

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportProxy.h, строка 51 · prototype

```
FString IDisplayClusterViewportProxy::GetId() const
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803366"></a>

## IDisplayClusterViewportProxy::GetClusterNodeId

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportProxy.h, строка 54 · prototype

```
FString IDisplayClusterViewportProxy::GetClusterNodeId() const
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803367"></a>

## IDisplayClusterViewportProxy::GetConfigurationProxy

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportProxy.h, строка 57 · prototype

```
const IDisplayClusterViewportConfigurationProxy & IDisplayClusterViewportProxy::GetConfigurationProxy() const
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803368"></a>

## IDisplayClusterViewportProxy::GetProjectionPolicy_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportProxy.h, строка 60 · prototype

```
const TSharedPtr<class IDisplayClusterProjectionPolicy,ESPMode::ThreadSafe> & IDisplayClusterViewportProxy::GetProjectionPolicy_RenderThread() const
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803369"></a>

## IDisplayClusterViewportProxy::GetRenderSettings_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportProxy.h, строка 63 · prototype

```
const FDisplayClusterViewport_RenderSettings & IDisplayClusterViewportProxy::GetRenderSettings_RenderThread() const
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803370"></a>

## IDisplayClusterViewportProxy::GetRenderSettingsICVFX_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportProxy.h, строка 66 · prototype

```
const FDisplayClusterViewport_RenderSettingsICVFX & IDisplayClusterViewportProxy::GetRenderSettingsICVFX_RenderThread() const
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803371"></a>

## IDisplayClusterViewportProxy::GetPostRenderSettings_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportProxy.h, строка 69 · prototype

```
const FDisplayClusterViewport_PostRenderSettings & IDisplayClusterViewportProxy::GetPostRenderSettings_RenderThread() const
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803372"></a>

## IDisplayClusterViewportProxy::GetContexts_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportProxy.h, строка 72 · prototype

```
const TArray<FDisplayClusterViewport_Context> & IDisplayClusterViewportProxy::GetContexts_RenderThread() const
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803373"></a>

## IDisplayClusterViewportProxy::GetFrameData_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportProxy.h, строка 75 · prototype

```
const FDisplayClusterViewportFrameData & IDisplayClusterViewportProxy::GetFrameData_RenderThread() const
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803374"></a>

## IDisplayClusterViewportProxy::GetPrevFrameData_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportProxy.h, строка 78 · prototype

```
const FDisplayClusterViewportFrameData & IDisplayClusterViewportProxy::GetPrevFrameData_RenderThread() const
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803375"></a>

## IDisplayClusterViewportProxy::GetResourceColorEncoding_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportProxy.h, строка 85 · prototype

```
FDisplayClusterColorEncoding IDisplayClusterViewportProxy::GetResourceColorEncoding_RenderThread(const EDisplayClusterViewportResourceType InResourceType) const
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803376"></a>

## IDisplayClusterViewportProxy::GetResources_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportProxy.h, строка 94 · prototype

```
bool IDisplayClusterViewportProxy::GetResources_RenderThread(const EDisplayClusterViewportResourceType InResourceType,TArray<FRHITexture * > & OutResources) const
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803377"></a>

## IDisplayClusterViewportProxy::GetResourcesWithRects_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportProxy.h, строка 104 · prototype

```
bool IDisplayClusterViewportProxy::GetResourcesWithRects_RenderThread(const EDisplayClusterViewportResourceType InResourceType,TArray<FRHITexture * > & OutResources,TArray<FIntRect> & OutRects) const
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803378"></a>

## IDisplayClusterViewportProxy::SetResourcesOverride_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportProxy.h, строка 117 · prototype

```
bool IDisplayClusterViewportProxy::SetResourcesOverride_RenderThread(const EDisplayClusterViewportResourceType InResourceType,const TArray<FRHITexture * > & InResources,const TArray<FIntRect> * InOptRects=nullptr) const
```

Явное объявление · строки 117–117

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803379"></a>

## IDisplayClusterViewportProxy::GetResourcesOverride_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportProxy.h, строка 128 · prototype

```
bool IDisplayClusterViewportProxy::GetResourcesOverride_RenderThread(const EDisplayClusterViewportResourceType InResourceType,TArray<FRHITexture * > & OutResources,TArray<FIntRect> * OutOptRects=nullptr) const
```

Явное объявление · строки 128–128

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803380"></a>

## IDisplayClusterViewportProxy::ResolveResources_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportProxy.h, строка 139 · prototype

```
bool IDisplayClusterViewportProxy::ResolveResources_RenderThread(FRHICommandListImmediate & RHICmdList,const EDisplayClusterViewportResourceType InputResourceType,const EDisplayClusterViewportResourceType OutputResourceType,const int32 InContextNum=INDEX_NONE) const
```

Явное объявление · строки 139–139

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803381"></a>

## IDisplayClusterViewportProxy::ResolveResources_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportProxy.h, строка 151 · prototype

```
bool IDisplayClusterViewportProxy::ResolveResources_RenderThread(FRHICommandListImmediate & RHICmdList,IDisplayClusterViewportProxy * InputResourceViewportProxy,const EDisplayClusterViewportResourceType InputResourceType,const EDisplayClusterViewportResourceType OutputResourceType,const int32 InContextNum=INDEX_NONE) const
```

Явное объявление · строки 151–151

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803382"></a>

## IDisplayClusterViewportProxy::SetRenderSettings_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportProxy.h, строка 157 · prototype

```
void IDisplayClusterViewportProxy::SetRenderSettings_RenderThread(const FDisplayClusterViewport_RenderSettings & InRenderSettings) const
```

Явное объявление · строки 157–157

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803383"></a>

## IDisplayClusterViewportProxy::SetContexts_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportProxy.h, строка 163 · prototype

```
void IDisplayClusterViewportProxy::SetContexts_RenderThread(const TArray<FDisplayClusterViewport_Context> & InContexts) const
```

Явное объявление · строки 163–163

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803384"></a>

## IDisplayClusterViewportProxy::GetOutputResourceType_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportProxy.h, строка 169 · function

```
EDisplayClusterViewportResourceType IDisplayClusterViewportProxy::GetOutputResourceType_RenderThread() const
```

AST · строки 169–172

```
171 Возвращает EDisplayClusterViewportResourceType::OutputTargetableResource
```

<a id="sym-803385"></a>

## IDisplayClusterViewportProxy::GetRenderMode

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportProxy.h, строка 178 · function

```
EDisplayClusterRenderFrameMode IDisplayClusterViewportProxy::GetRenderMode() const
```

AST · строки 178–181

```
180 Возвращает EDisplayClusterRenderFrameMode::Unknown
```

<a id="sym-803386"></a>

## IDisplayClusterViewportProxy::GetViewportManagerProxy_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportProxy.h, строка 185 · function

```
const class IDisplayClusterViewportManagerProxy * IDisplayClusterViewportProxy::GetViewportManagerProxy_RenderThread() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 185–188

```
187 Возвращает nullptr
```

<a id="sym-803387"></a>

## IDisplayClusterViewportProxy::GetRenderFrameSettings_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewportProxy.h, строка 192 · function

```
const struct FDisplayClusterRenderFrameSettings * IDisplayClusterViewportProxy::GetRenderFrameSettings_RenderThread() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 192–195

```
194 Возвращает nullptr
```

<a id="sym-803388"></a>

## IDisplayClusterViewport_CustomPostProcessSettings::~IDisplayClusterViewport_CustomPostProcessSettings

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewport_CustomPostProcessSettings.h, строка 16 · prototype

```
IDisplayClusterViewport_CustomPostProcessSettings::~IDisplayClusterViewport_CustomPostProcessSettings()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-803389"></a>

## IDisplayClusterViewport_CustomPostProcessSettings::AddCustomPostProcess

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewport_CustomPostProcessSettings.h, строка 39 · prototype

```
void IDisplayClusterViewport_CustomPostProcessSettings::AddCustomPostProcess(const ERenderPass InRenderPass,const FPostProcessSettings & InSettings,float BlendWeight,bool bSingleFrame)
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803390"></a>

## IDisplayClusterViewport_CustomPostProcessSettings::RemoveCustomPostProcess

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewport_CustomPostProcessSettings.h, строка 42 · prototype

```
void IDisplayClusterViewport_CustomPostProcessSettings::RemoveCustomPostProcess(const ERenderPass InRenderPass)
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803391"></a>

## IDisplayClusterViewport_CustomPostProcessSettings::ApplyCustomPostProcess

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewport_CustomPostProcessSettings.h, строка 54 · prototype

```
bool IDisplayClusterViewport_CustomPostProcessSettings::ApplyCustomPostProcess(IDisplayClusterViewport * InViewport,const uint32 InContextNum,const ERenderPass InRenderPass,FPostProcessSettings & InOutPPSettings,float * InOutBlendWeight=nullptr) const
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803392"></a>

## IDisplayClusterViewport_CustomPostProcessSettings::DoPostProcess

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/IDisplayClusterViewport_CustomPostProcessSettings.h, строка 59 · function

```
bool IDisplayClusterViewport_CustomPostProcessSettings::DoPostProcess(const ERenderPass InRenderPass,struct FPostProcessSettings * OutSettings,float * OutBlendWeight=nullptr) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 59–62

```
61 Возвращает false
```

<a id="sym-803393"></a>

## UE::DisplayClusterViewportHelpers::GetRootActorComponentByName

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/Misc/DisplayClusterViewportHelpers.h, строка 21 · function

```
TComp * UE::DisplayClusterViewportHelpers::GetRootActorComponentByName(const IDisplayClusterViewportConfiguration & InConfiguration,const EDisplayClusterRootActorType InRootActorType,const FString & InComponentName)
```

AST · строки 21–37

```
23 Если (InComponentName.IsEmpty())
25   Возвращает nullptr
28 Если (const ADisplayClusterRootActor* RequestedRootActor = InConfiguration.GetRootActor(InRootActorType))
30   Если (TComp* Component = RequestedRootActor->GetComponentByName<TComp>(InComponentName))
32     Возвращает Component
36 Возвращает nullptr
```

<a id="sym-803394"></a>

## UE::DisplayClusterViewportHelpers::GetOwnerRootActorComponentByName

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/Misc/DisplayClusterViewportHelpers.h, строка 45 · function

```
TComp * UE::DisplayClusterViewportHelpers::GetOwnerRootActorComponentByName(USceneComponent * ComponentOfRootActor,const FString & InComponentName)
```

AST · строки 45–67

```
47 Если (InComponentName.IsEmpty())
49   Возвращает nullptr
52 Если (AActor* OwnerActor = ComponentOfRootActor->GetOwner())
54   Если (OwnerActor->IsA<ADisplayClusterRootActor>())
56     Если (ADisplayClusterRootActor* OwnerRootActor = Cast<ADisplayClusterRootActor>(OwnerActor))
58       Если (TComp* OutComponent = OwnerRootActor->GetComponentByName<TComp>(InComponentName))
60         Возвращает OutComponent
66 Возвращает nullptr
```

<a id="sym-803395"></a>

## UE::DisplayClusterViewportHelpers::GetMatchingComponentFromRootActor

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/Misc/DisplayClusterViewportHelpers.h, строка 79 · function

```
const TComp & UE::DisplayClusterViewportHelpers::GetMatchingComponentFromRootActor(const IDisplayClusterViewportConfiguration & InConfiguration,const EDisplayClusterRootActorType InRootActorType,const TComp & InComponent)
```

Границы Ctags · строки 79–94

```
81 Если (const ADisplayClusterRootActor* RequestedRootActor = InConfiguration.GetRootActor(InRootActorType))
84   Если (RequestedRootActor != InComponent.GetOwner())
86     Если (const TComp* OutComponent = RequestedRootActor->GetComponentByName<TComp>(InComponent.GetName()))
88       Возвращает *OutComponent
93 Возвращает InComponent
```

<a id="sym-803396"></a>

## FDisplayClusterRenderFrameTargetView::IsViewportContextCanBeRendered

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/RenderFrame/DisplayClusterRenderFrame.h, строка 22 · function

```
bool FDisplayClusterRenderFrameTargetView::IsViewportContextCanBeRendered() const
```

AST · строки 22–25

```
24 Возвращает !bDisableRender && !bFreezeRendering
```

<a id="sym-803397"></a>

## FDisplayClusterRenderFrame::GetViewportManager

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Viewport/RenderFrame/DisplayClusterRenderFrame.h, строка 95 · function

```
IDisplayClusterViewportManager * FDisplayClusterRenderFrame::GetViewportManager() const
```

AST · строки 95–98

```
97 Возвращает ViewportManagerWeakPtr.IsValid() ? ViewportManagerWeakPtr.Pin().Get() : nullptr
```

<a id="sym-803398"></a>

## IDisplayClusterWarpPolicy::~IDisplayClusterWarpPolicy

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Warp/IDisplayClusterWarpPolicy.h, строка 22 · prototype

```
IDisplayClusterWarpPolicy::~IDisplayClusterWarpPolicy()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-803399"></a>

## IDisplayClusterWarpPolicy::ToSharedPtr

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Warp/IDisplayClusterWarpPolicy.h, строка 26 · prototype

```
TSharedPtr<IDisplayClusterWarpPolicy,ESPMode::ThreadSafe> IDisplayClusterWarpPolicy::ToSharedPtr()
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803400"></a>

## IDisplayClusterWarpPolicy::ToSharedPtr

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Warp/IDisplayClusterWarpPolicy.h, строка 27 · prototype

```
TSharedPtr<const IDisplayClusterWarpPolicy,ESPMode::ThreadSafe> IDisplayClusterWarpPolicy::ToSharedPtr() const
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803401"></a>

## IDisplayClusterWarpPolicy::GetId

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Warp/IDisplayClusterWarpPolicy.h, строка 32 · prototype

```
const FString & IDisplayClusterWarpPolicy::GetId() const
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803402"></a>

## IDisplayClusterWarpPolicy::GetType

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Warp/IDisplayClusterWarpPolicy.h, строка 37 · prototype

```
const FString & IDisplayClusterWarpPolicy::GetType() const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803403"></a>

## IDisplayClusterWarpPolicy::ShouldSupportICVFX

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Warp/IDisplayClusterWarpPolicy.h, строка 46 · function

```
bool IDisplayClusterWarpPolicy::ShouldSupportICVFX(const IDisplayClusterViewport * InViewport) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 46–49

```
48 Возвращает false
```

<a id="sym-803404"></a>

## IDisplayClusterWarpPolicy::HandleNewFrame

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Warp/IDisplayClusterWarpPolicy.h, строка 57 · function

```
void IDisplayClusterWarpPolicy::HandleNewFrame(const TArray<TSharedPtr<IDisplayClusterViewport,ESPMode::ThreadSafe>> & InViewports)
```

AST · строки 57–58

```
58 Пустое тело функции.
```

<a id="sym-803405"></a>

## IDisplayClusterWarpPolicy::Tick

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Warp/IDisplayClusterWarpPolicy.h, строка 68 · function

```
void IDisplayClusterWarpPolicy::Tick(IDisplayClusterViewportManager * InViewportManager,float DeltaSeconds)
```

AST · строки 68–69

```
69 Пустое тело функции.
```

<a id="sym-803406"></a>

## IDisplayClusterWarpPolicy::ShouldOverrideCalcFrustum

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Warp/IDisplayClusterWarpPolicy.h, строка 78 · function

```
bool IDisplayClusterWarpPolicy::ShouldOverrideCalcFrustum(IDisplayClusterViewport * InViewport)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 78–81

```
80 Возвращает false
```

<a id="sym-803407"></a>

## IDisplayClusterWarpPolicy::OverrideCalcFrustum

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Warp/IDisplayClusterWarpPolicy.h, строка 91 · function

```
bool IDisplayClusterWarpPolicy::OverrideCalcFrustum(IDisplayClusterViewport * InViewport,const uint32 ContextNum)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 91–94

```
93 Возвращает false
```

<a id="sym-803408"></a>

## IDisplayClusterWarpPolicy::BeginCalcFrustum

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Warp/IDisplayClusterWarpPolicy.h, строка 101 · function

```
void IDisplayClusterWarpPolicy::BeginCalcFrustum(IDisplayClusterViewport * InViewport,const uint32 ContextNum)
```

AST · строки 101–102

```
102 Пустое тело функции.
```

<a id="sym-803409"></a>

## IDisplayClusterWarpPolicy::EndCalcFrustum

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Warp/IDisplayClusterWarpPolicy.h, строка 109 · function

```
void IDisplayClusterWarpPolicy::EndCalcFrustum(IDisplayClusterViewport * InViewport,const uint32 ContextNum)
```

AST · строки 109–110

```
110 Пустое тело функции.
```

<a id="sym-803410"></a>

## IDisplayClusterWarpPolicy::HasPreviewEditableMesh

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Warp/IDisplayClusterWarpPolicy.h, строка 117 · function

```
bool IDisplayClusterWarpPolicy::HasPreviewEditableMesh(IDisplayClusterViewport * InViewport)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 117–120

```
119 Возвращает false
```

<a id="sym-803411"></a>

## IDisplayClusterWarpPolicy::OnUpdateDisplayDeviceMeshAndMaterialInstance

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Warp/IDisplayClusterWarpPolicy.h, строка 130 · function

```
void IDisplayClusterWarpPolicy::OnUpdateDisplayDeviceMeshAndMaterialInstance(IDisplayClusterViewportPreview & InViewportPreview,const EDisplayClusterDisplayDeviceMeshType InMeshType,const EDisplayClusterDisplayDeviceMaterialType InMaterialType,UMeshComponent * InMeshComponent,UMaterialInstanceDynamic * InMeshMaterialInstance) const
```

AST · строки 130–131

```
131 Пустое тело функции.
```

<a id="sym-803412"></a>

## IDisplayClusterWarpPolicyFactory::~IDisplayClusterWarpPolicyFactory

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Warp/IDisplayClusterWarpPolicyFactory.h, строка 15 · prototype

```
IDisplayClusterWarpPolicyFactory::~IDisplayClusterWarpPolicyFactory()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-803413"></a>

## IDisplayClusterWarpPolicyFactory::Create

Plugins/Runtime/nDisplay/Source/DisplayCluster/Public/Render/Warp/IDisplayClusterWarpPolicyFactory.h, строка 26 · prototype

```
TSharedPtr<IDisplayClusterWarpPolicy,ESPMode::ThreadSafe> IDisplayClusterWarpPolicyFactory::Create(const FString & InWarpPolicyType,const FString & InWarpPolicyName)
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803414"></a>

## FDisplayClusterColorGradingGenerator_ColorGradingRenderingSettings::CreateColorGradingGroup

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/DataModelGenerators/DisplayClusterColorGradingGenerator_RootActor.cpp, строка 36 · function

```
FColorGradingEditorDataModel::FColorGradingGroup FDisplayClusterColorGradingGenerator_ColorGradingRenderingSettings::CreateColorGradingGroup(const TSharedPtr<IPropertyHandle> & GroupPropertyHandle,bool bOverrideResetToDefault)
```

AST · строки 36–56

```
38 Объявляет — FColorGradingEditorDataModel::FColorGradingGroup ColorGradingGroup;
39 Записывает в ColorGradingGroup.DisplayName значение GroupPropertyHandle->GetPropertyDisplayName()
40 Записывает в ColorGradingGroup.GroupPropertyHandle значение GroupPropertyHandle
42 Вызывает ColorGradingGroup.ColorGradingElements.Add(CreateColorGradingElement(GroupPropertyHandle, TEXT("Global"), LOCTEXT("ColorGrading_GlobalLabel", "Global"), bOverrideResetToDefault))
43 Вызывает ColorGradingGroup.ColorGradingElements.Add(CreateColorGradingElement(GroupPropertyHandle, TEXT("Shadows"), LOCTEXT("ColorGrading_ShadowsLabel", "Shadows"), bOverrideResetToDefault))
44 Вызывает ColorGradingGroup.ColorGradingElements.Add(CreateColorGradingElement(GroupPropertyHandle, TEXT("Midtones"), LOCTEXT("ColorGrading_MidtonesLabel", "Midtones"), bOverrideResetToDefault))
45 Вызывает ColorGradingGroup.ColorGradingElements.Add(CreateColorGradingElement(GroupPropertyHandle, TEXT("Highlights"), LOCTEXT("ColorGrading_HighlightsLabel", "Highlights"), bOverrideResetToDefault))
47 Записывает в ColorGradingGroup.DetailsViewCategories значение { TEXT("DetailView_Exposure"), TEXT("DetailView_ColorGrading"), TEXT("DetailView_WhiteBalance"), TEXT("DetailView_Misc") }
55 Возвращает ColorGradingGroup
```

<a id="sym-803415"></a>

## FDisplayClusterColorGradingGenerator_ColorGradingRenderingSettings::CreateColorGradingElement

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/DataModelGenerators/DisplayClusterColorGradingGenerator_RootActor.cpp, строка 58 · function

```
FColorGradingEditorDataModel::FColorGradingElement FDisplayClusterColorGradingGenerator_ColorGradingRenderingSettings::CreateColorGradingElement(const TSharedPtr<IPropertyHandle> & GroupPropertyHandle,FName ElementPropertyName,FText ElementLabel,bool bOverrideResetToDefault)
```

AST · строки 58–99

```
64 Объявляет — FColorGradingEditorDataModel::FColorGradingElement ColorGradingElement;
65 Записывает в ColorGradingElement.DisplayName значение ElementLabel
67 Объявляет — TSharedPtr<IPropertyHandle> ElementPropertyHandle = GroupPropertyHandle->GetChildHandle(ElementPropertyName);
68 Если (ElementPropertyHandle.IsValid() && ElementPropertyHandle->IsValidHandle())
70   Записывает в ColorGradingElement.SaturationPropertyHandle значение ElementPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationViewport_ColorGradingSettings, Saturation))
71   Записывает в ColorGradingElement.ContrastPropertyHandle значение ElementPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationViewport_ColorGradingSettings, Contrast))
72   Записывает в ColorGradingElement.GammaPropertyHandle значение ElementPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationViewport_ColorGradingSettings, Gamma))
73   Записывает в ColorGradingElement.GainPropertyHandle значение ElementPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationViewport_ColorGradingSettings, Gain))
74   Записывает в ColorGradingElement.OffsetPropertyHandle значение ElementPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationViewport_ColorGradingSettings, Offset))
76   Если (bOverrideResetToDefault)
78     Объявляет — auto ResetPropertyColorValue = [](TSharedPtr<IPropertyHandle> InPropertyHandle, FVector4 InDefaultValue) { // Set the value with an interactive, non-transactable change first to avoid invoking any post edit change events on each component // (Vector properties use property handles to set each component's value), in case the object owning the property becomes invalid // on post edit change events (such as construction script created objects) InPropertyHandle->SetValue(InDefaultValue, EPropertyValueSetFlags::InteractiveChange | EPropertyValueSetFlags::NotTransactable); // Now update the value normally to invoke the usual notification/transaction pipeline InPropertyHandle->SetValue(InDefaultValue, EPropertyValueSetFlags::ResetToDefault); };
90     Записывает в ColorGradingElement.SaturationResetToDefaultOverride значение FResetToDefaultOverride::Create(FResetToDefaultHandler::CreateLambda(ResetPropertyColorValue, FVector4::One()))
91     Записывает в ColorGradingElement.ContrastResetToDefaultOverride значение FResetToDefaultOverride::Create(FResetToDefaultHandler::CreateLambda(ResetPropertyColorValue, FVector4::One()))
92     Записывает в ColorGradingElement.GammaResetToDefaultOverride значение FResetToDefaultOverride::Create(FResetToDefaultHandler::CreateLambda(ResetPropertyColorValue, FVector4::One()))
93     Записывает в ColorGradingElement.GainResetToDefaultOverride значение FResetToDefaultOverride::Create(FResetToDefaultHandler::CreateLambda(ResetPropertyColorValue, FVector4::One()))
94     Записывает в ColorGradingElement.OffsetResetToDefaultOverride значение FResetToDefaultOverride::Create(FResetToDefaultHandler::CreateLambda(ResetPropertyColorValue, FVector4::Zero()))
98 Возвращает ColorGradingElement
```

<a id="sym-803416"></a>

## FDisplayClusterColorGradingGenerator_ColorGradingRenderingSettings::CreateColorGradingElement::__anonc0dfbe430102

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/DataModelGenerators/DisplayClusterColorGradingGenerator_RootActor.cpp, строка 79 · function

```
FDisplayClusterColorGradingGenerator_ColorGradingRenderingSettings::CreateColorGradingElement::__anonc0dfbe430102(TSharedPtr<IPropertyHandle> InPropertyHandle, FVector4 InDefaultValue)
```

Лямбда AST · строки 79–87

```
78 Захват лямбды — []
83 Вызывает InPropertyHandle->SetValue(InDefaultValue, EPropertyValueSetFlags::InteractiveChange | EPropertyValueSetFlags::NotTransactable)
86 Вызывает InPropertyHandle->SetValue(InDefaultValue, EPropertyValueSetFlags::ResetToDefault)
```

<a id="sym-803417"></a>

## FDisplayClusterColorGradingGenerator_ColorGradingRenderingSettings::FindPropertyTreeNode

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/DataModelGenerators/DisplayClusterColorGradingGenerator_RootActor.cpp, строка 101 · function

```
TSharedPtr<IDetailTreeNode> FDisplayClusterColorGradingGenerator_ColorGradingRenderingSettings::FindPropertyTreeNode(const TSharedRef<IDetailTreeNode> & Node,const FCachedPropertyPath & PropertyPath)
```

AST · строки 101–132

```
103 Если (Node->GetNodeType() == EDetailNodeType::Item)
105   Если (Node->GetNodeName() == PropertyPath.GetLastSegment().GetName())
107     Объявляет — TSharedPtr<IPropertyHandle> FoundPropertyHandle = Node->CreatePropertyHandle();
108     Объявляет — FString FoundPropertyPath = FoundPropertyHandle->GeneratePathToProperty();
110     Если (PropertyPath == FoundPropertyPath)
112       Возвращает Node
116   Возвращает nullptr
118 Иначе
120   Объявляет — TArray<TSharedRef<IDetailTreeNode>> Children;
121   Вызывает Node->GetChildren(Children)
122   Перебор — for (const TSharedRef<IDetailTreeNode>& Child : Children)
124     Если (TSharedPtr<IDetailTreeNode> PropertyTreeNode = FindPropertyTreeNode(Child, PropertyPath))
126       Возвращает PropertyTreeNode
130   Возвращает nullptr
```

<a id="sym-803418"></a>

## FDisplayClusterColorGradingGenerator_ColorGradingRenderingSettings::FindPropertyHandle

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/DataModelGenerators/DisplayClusterColorGradingGenerator_RootActor.cpp, строка 134 · function

```
TSharedPtr<IPropertyHandle> FDisplayClusterColorGradingGenerator_ColorGradingRenderingSettings::FindPropertyHandle(IPropertyRowGenerator & PropertyRowGenerator,const FCachedPropertyPath & PropertyPath)
```

AST · строки 134–147

```
136 Объявляет — const TArray<TSharedRef<IDetailTreeNode>>& RootNodes = PropertyRowGenerator.GetRootTreeNodes();
138 Перебор — for (const TSharedRef<IDetailTreeNode>& RootNode : RootNodes)
140   Если (TSharedPtr<IDetailTreeNode> PropertyTreeNode = FindPropertyTreeNode(RootNode, PropertyPath))
142     Возвращает PropertyTreeNode->CreatePropertyHandle()
146 Возвращает nullptr
```

<a id="sym-803419"></a>

## MakePropertyTransactional

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/DataModelGenerators/DisplayClusterColorGradingGenerator_RootActor.cpp, строка 151 · function

```
TSharedPtr<IPropertyHandle> MakePropertyTransactional(const TSharedPtr<IPropertyHandle> & PropertyHandle)
```

AST · строки 151–178

```
153 Если (PropertyHandle.IsValid())
155   Вызывает PropertyHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateLambda([PropertyHandle] { TArray<UObject*> OuterObjects; PropertyHandle->GetOuterObjects(OuterObjects); for (UObject* Object : OuterObjects) { if (!Object) { continue; } if (!Object->HasAnyFlags(RF_Transactional)) { Object->SetFlags(RF_Transactional); } SaveToTransactionBuffer(Object, false); SnapshotTransactionBuffer(Object); } }))
177 Возвращает PropertyHandle
```

<a id="sym-803420"></a>

## MakePropertyTransactional::__anonc0dfbe430202

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/DataModelGenerators/DisplayClusterColorGradingGenerator_RootActor.cpp, строка 156 · function

```
MakePropertyTransactional::__anonc0dfbe430202
```

Лямбда AST · строки 156–174

```
155 Захват лямбды — [PropertyHandle]
157 Объявляет — TArray<UObject*> OuterObjects;
158 Вызывает PropertyHandle->GetOuterObjects(OuterObjects)
159 Перебор — for (UObject* Object : OuterObjects)
161   Если (!Object)
163     Переходит к следующей итерации — continue;
166   Если (!Object->HasAnyFlags(RF_Transactional))
168     Вызывает Object->SetFlags(RF_Transactional)
171   Вызывает SaveToTransactionBuffer(Object, false)
172   Вызывает SnapshotTransactionBuffer(Object)
```

<a id="sym-803421"></a>

## FDisplayClusterColorGradingGenerator_RootActor::MakeInstance

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/DataModelGenerators/DisplayClusterColorGradingGenerator_RootActor.cpp, строка 180 · function

```
TSharedRef<IColorGradingEditorDataModelGenerator> FDisplayClusterColorGradingGenerator_RootActor::MakeInstance()
```

AST · строки 180–183

```
182 Возвращает MakeShareable(new FDisplayClusterColorGradingGenerator_RootActor())
```

<a id="sym-803422"></a>

## FRootActorDetailsCustomization::FRootActorDetailsCustomization

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/DataModelGenerators/DisplayClusterColorGradingGenerator_RootActor.cpp, строка 192 · function

```
FRootActorDetailsCustomization::FRootActorDetailsCustomization(const TSharedRef<FColorGradingEditorDataModel> & InColorGradingDataModel)
```

AST · строки 192–194

```
193 Инициализирует — : ColorGradingDataModel(InColorGradingDataModel)
194 Пустое тело функции.
```

<a id="sym-803423"></a>

## FRootActorDetailsCustomization::CustomizeDetails

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/DataModelGenerators/DisplayClusterColorGradingGenerator_RootActor.cpp, строка 196 · function

```
void FRootActorDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 196–235

```
198 Объявляет — TArray<FName> Categories;
199 Вызывает DetailBuilder.GetCategoryNames(Categories)
201 Перебор — for (const FName& Category : Categories)
203   Вызывает DetailBuilder.HideCategory(Category)
206 Объявляет — UClass* ConfigDataClass = UDisplayClusterConfigurationData::StaticClass();
208 Объявляет — IDetailCategoryBuilder& ColorGradingCategoryBuilder = DetailBuilder.EditCategory(TEXT("ColorGradingCategory"));
209 Вызывает ColorGradingCategoryBuilder.AddProperty(DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UDisplayClusterConfigurationData, StageSettings.EntireClusterColorGrading), ConfigDataClass))
210 Вызывает ColorGradingCategoryBuilder.AddProperty(DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UDisplayClusterConfigurationData, StageSettings.PerViewportColorGrading), ConfigDataClass))
211 Вызывает ColorGradingCategoryBuilder.AddProperty(DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UDisplayClusterConfigurationData, StageSettings.bEnableInnerFrustums), ConfigDataClass))
213 Вызывает AddColorGradingDetailProperties(DetailBuilder)
214 Вызывает AddDetailsPanelProperties(DetailBuilder)
216 Вызывает DetailBuilder.SortCategories([](const TMap<FName, IDetailCategoryBuilder*>& CategoryMap) { const TMap<FName, int32> SortOrder = { { TEXT("DetailView_PerViewport"), 0}, { TEXT("DetailView_Exposure"), 1}, { TEXT("DetailView_ColorGrading"), 2}, { TEXT("DetailView_WhiteBalance"), 3}, { TEXT("DetailView_Misc"), 4} }; for (const TPair<FName, int32>& SortPair : SortOrder) { if (CategoryMap.Contains(SortPair.Key)) { CategoryMap[SortPair.Key]->SetSortOrder(SortPair.Value); } } })
```

<a id="sym-803424"></a>

## FRootActorDetailsCustomization::CustomizeDetails::__anonc0dfbe430302

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/DataModelGenerators/DisplayClusterColorGradingGenerator_RootActor.cpp, строка 217 · function

```
FRootActorDetailsCustomization::CustomizeDetails::__anonc0dfbe430302(const TMap<FName, IDetailCategoryBuilder*>& CategoryMap)
```

Лямбда AST · строки 217–234

```
216 Захват лямбды — []
218 Объявляет — const TMap<FName, int32> SortOrder = { { TEXT("DetailView_PerViewport"), 0}, { TEXT("DetailView_Exposure"), 1}, { TEXT("DetailView_ColorGrading"), 2}, { TEXT("DetailView_WhiteBalance"), 3}, { TEXT("DetailView_Misc"), 4} };
227 Перебор — for (const TPair<FName, int32>& SortPair : SortOrder)
229   Если (CategoryMap.Contains(SortPair.Key))
231     Вызывает CategoryMap[SortPair.Key]->SetSortOrder(SortPair.Value)
```

<a id="sym-803425"></a>

## FRootActorDetailsCustomization::AddColorGradingDetailProperties

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/DataModelGenerators/DisplayClusterColorGradingGenerator_RootActor.cpp, строка 238 · function

```
void FRootActorDetailsCustomization::AddColorGradingDetailProperties(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 238–298

```
240 Объявляет — auto AddColorGradingSettings = [&DetailBuilder](const TSharedRef<IPropertyHandle>& ColorGradingSettingsHandle, bool bOverrideResetToDefault) { IDetailCategoryBuilder& DetailExposureCategoryBuilder = DetailBuilder.EditCategory(TEXT("DetailView_Exposure"), LOCTEXT("DetailView_ExposureDisplayName", "Exposure")); DetailExposureCategoryBuilder.AddProperty(MakePropertyTransactional(ColorGradingSettingsHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationViewport_ColorGradingRenderingSettings, AutoExposureBias)))); IDetailCategoryBuilder& DetailColorGradingCategoryBuilder = DetailBuilder.EditCategory(TEXT("DetailView_ColorGrading"), LOCTEXT("DetailView_ColorGradingDisplayName", "Color Grading")); DetailColorGradingCategoryBuilder.AddProperty(MakePropertyTransactional(ColorGradingSettingsHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationViewport_ColorGradingRenderingSettings, ColorCorrectionShadowsMax)))); DetailColorGradingCategoryBuilder.AddProperty(MakePropertyTransactional(ColorGradingSettingsHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationViewport_ColorGradingRenderingSettings, ColorCorrectionHighlightsMin)))); DetailColorGradingCategoryBuilder.AddProperty(MakePropertyTransactional(ColorGradingSettingsHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationViewport_ColorGradingRenderingSettings, ColorCorrectionHighlightsMax)))); IDetailCategoryBuilder& DetailWhiteBalanceCategoryBuilder = DetailBuilder.EditCategory(TEXT("DetailView_WhiteBalance"), LOCTEXT("DetailView_WhiteBalanceDisplayName", "White Balance")); DetailWhiteBalanceCategoryBuilder.AddProperty(ColorGradingSettingsHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationViewport_ColorGradingWhiteBalanceSettings, TemperatureType))); if (bOverrideResetToDefault) { // Due to the way the editor handles resetting properties that are in structs inside an array, we must override the reset to default // behavior to ensure the value we reset to is a sensible value and not just zero DetailWhiteBalanceCategoryBuilder.AddProperty(MakePropertyTransactional(ColorGradingSettingsHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationViewport_ColorGradingWhiteBalanceSettings, WhiteTemp)))) .OverrideResetToDefault(FResetToDefaultOverride::Create(FResetToDefaultHandler::CreateLambda([](TSharedPtr<IPropertyHandle> InPropertyHandle) { InPropertyHandle->SetValue(6500.0f); }))); } else { DetailWhiteBalanceCategoryBuilder.AddProperty(MakePropertyTransactional(ColorGradingSettingsHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationViewport_ColorGradingWhiteBalanceSettings, WhiteTemp)))); } DetailWhiteBalanceCategoryBuilder.AddProperty(MakePropertyTransactional(ColorGradingSettingsHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationViewport_ColorGradingWhiteBalanceSettings, WhiteTint)))); IDetailCategoryBuilder& DetailMiscCategoryBuilder = DetailBuilder.EditCategory(TEXT("DetailView_Misc"), LOCTEXT("DetailView_MiscDisplayName", "Misc")); DetailMiscCategoryBuilder.AddProperty(MakePropertyTransactional(ColorGradingSettingsHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationViewport_ColorGradingMiscSettings, BlueCorrection)))); DetailMiscCategoryBuilder.AddProperty(MakePropertyTransactional(ColorGradingSettingsHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationViewport_ColorGradingMiscSettings, ExpandGamut)))); DetailMiscCategoryBuilder.AddProperty(ColorGradingSettingsHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationViewport_ColorGradingMiscSettings, SceneColorTint))); };
276 Объявляет — UClass* ConfigDataClass = UDisplayClusterConfigurationData::StaticClass();
277 Объявляет — const int32 GroupIndex = ColorGradingDataModel.IsValid() ? ColorGradingDataModel.Pin()->GetSelectedColorGradingGroupIndex() : INDEX_NONE;
278 Объявляет — uint32 ArraySize = 0;
280 Объявляет — TSharedRef<IPropertyHandle> ArrayPropertyHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UDisplayClusterConfigurationData, StageSettings.PerViewportColorGrading), ConfigDataClass);
281 Вызывает check(ArrayPropertyHandle->AsArray())
282 Вызывает ArrayPropertyHandle->AsArray()->GetNumElements(ArraySize)
284 Если (GroupIndex > 0 && GroupIndex <= (int32)ArraySize)
286   Объявляет — const int32 Index = GroupIndex - 1;
287   Объявляет — IDetailCategoryBuilder& PerNodeSettingsCategoryBuilder = DetailBuilder.EditCategory(TEXT("DetailView_PerViewport"), LOCTEXT("DetailView_PerViewportDisplayName", "Per-Viewport Settings"));
288   Вызывает PerNodeSettingsCategoryBuilder.AddProperty(DetailBuilder.GetProperty(GET_MEMBER_NAME_ARRAY_CHECKED(UDisplayClusterConfigurationData, StageSettings.PerViewportColorGrading[Index].bIsEntireClusterEnabled, Index), ConfigDataClass))
290   Объявляет — const bool bOverrideResetToDefault = true;
291   Вызывает AddColorGradingSettings(DetailBuilder.GetProperty(GET_MEMBER_NAME_ARRAY_CHECKED(UDisplayClusterConfigurationData, StageSettings.PerViewportColorGrading[Index].ColorGradingSettings, Index), ConfigDataClass), bOverrideResetToDefault)
293 Иначе
295   Объявляет — const bool bOverrideResetToDefault = false;
296   Вызывает AddColorGradingSettings(DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UDisplayClusterConfigurationData, StageSettings.EntireClusterColorGrading.ColorGradingSettings), ConfigDataClass), bOverrideResetToDefault)
```

<a id="sym-803426"></a>

## FRootActorDetailsCustomization::AddColorGradingDetailProperties::__anonc0dfbe430402

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/DataModelGenerators/DisplayClusterColorGradingGenerator_RootActor.cpp, строка 241 · function

```
FRootActorDetailsCustomization::AddColorGradingDetailProperties::__anonc0dfbe430402(const TSharedRef<IPropertyHandle>& ColorGradingSettingsHandle, bool bOverrideResetToDefault)
```

Лямбда AST · строки 241–274

```
240 Захват лямбды — [&DetailBuilder]
242 Объявляет — IDetailCategoryBuilder& DetailExposureCategoryBuilder = DetailBuilder.EditCategory(TEXT("DetailView_Exposure"), LOCTEXT("DetailView_ExposureDisplayName", "Exposure"));
243 Вызывает DetailExposureCategoryBuilder.AddProperty(MakePropertyTransactional(ColorGradingSettingsHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationViewport_ColorGradingRenderingSettings, AutoExposureBias))))
245 Объявляет — IDetailCategoryBuilder& DetailColorGradingCategoryBuilder = DetailBuilder.EditCategory(TEXT("DetailView_ColorGrading"), LOCTEXT("DetailView_ColorGradingDisplayName", "Color Grading"));
246 Вызывает DetailColorGradingCategoryBuilder.AddProperty(MakePropertyTransactional(ColorGradingSettingsHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationViewport_ColorGradingRenderingSettings, ColorCorrectionShadowsMax))))
247 Вызывает DetailColorGradingCategoryBuilder.AddProperty(MakePropertyTransactional(ColorGradingSettingsHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationViewport_ColorGradingRenderingSettings, ColorCorrectionHighlightsMin))))
248 Вызывает DetailColorGradingCategoryBuilder.AddProperty(MakePropertyTransactional(ColorGradingSettingsHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationViewport_ColorGradingRenderingSettings, ColorCorrectionHighlightsMax))))
250 Объявляет — IDetailCategoryBuilder& DetailWhiteBalanceCategoryBuilder = DetailBuilder.EditCategory(TEXT("DetailView_WhiteBalance"), LOCTEXT("DetailView_WhiteBalanceDisplayName", "White Balance"));
251 Вызывает DetailWhiteBalanceCategoryBuilder.AddProperty(ColorGradingSettingsHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationViewport_ColorGradingWhiteBalanceSettings, TemperatureType)))
253 Если (bOverrideResetToDefault)
257   Вызывает DetailWhiteBalanceCategoryBuilder.AddProperty(MakePropertyTransactional(ColorGradingSettingsHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationViewport_ColorGradingWhiteBalanceSettings, WhiteTemp)))) .OverrideResetToDefault(FResetToDefaultOverride::Create(FResetToDefaultHandler::CreateLambda([](TSharedPtr<IPropertyHandle> InPropertyHandle) { InPropertyHandle->SetValue(6500.0f); })))
263 Иначе
265   Вызывает DetailWhiteBalanceCategoryBuilder.AddProperty(MakePropertyTransactional(ColorGradingSettingsHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationViewport_ColorGradingWhiteBalanceSettings, WhiteTemp))))
268 Вызывает DetailWhiteBalanceCategoryBuilder.AddProperty(MakePropertyTransactional(ColorGradingSettingsHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationViewport_ColorGradingWhiteBalanceSettings, WhiteTint))))
270 Объявляет — IDetailCategoryBuilder& DetailMiscCategoryBuilder = DetailBuilder.EditCategory(TEXT("DetailView_Misc"), LOCTEXT("DetailView_MiscDisplayName", "Misc"));
271 Вызывает DetailMiscCategoryBuilder.AddProperty(MakePropertyTransactional(ColorGradingSettingsHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationViewport_ColorGradingMiscSettings, BlueCorrection))))
272 Вызывает DetailMiscCategoryBuilder.AddProperty(MakePropertyTransactional(ColorGradingSettingsHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationViewport_ColorGradingMiscSettings, ExpandGamut))))
273 Вызывает DetailMiscCategoryBuilder.AddProperty(ColorGradingSettingsHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationViewport_ColorGradingMiscSettings, SceneColorTint)))
```

<a id="sym-803427"></a>

## FRootActorDetailsCustomization::AddColorGradingDetailProperties::__anonc0dfbe430402::__anonc0dfbe430502

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/DataModelGenerators/DisplayClusterColorGradingGenerator_RootActor.cpp, строка 259 · function

```
FRootActorDetailsCustomization::AddColorGradingDetailProperties::__anonc0dfbe430402::__anonc0dfbe430502(TSharedPtr<IPropertyHandle> InPropertyHandle)
```

Лямбда AST · строки 259–261

```
258 Захват лямбды — []
260 Вызывает InPropertyHandle->SetValue(6500.0f)
```

<a id="sym-803428"></a>

## FRootActorDetailsCustomization::AddDetailsPanelProperties

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/DataModelGenerators/DisplayClusterColorGradingGenerator_RootActor.cpp, строка 300 · function

```
void FRootActorDetailsCustomization::AddDetailsPanelProperties(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 300–330

```
302 Объявляет — auto AddProperty = [&DetailBuilder](IDetailCategoryBuilder& Category, FName PropertyName, bool bExpandChildProperties = false) { TSharedRef<IPropertyHandle> PropertyHandle = DetailBuilder.GetProperty(PropertyName, ADisplayClusterRootActor::StaticClass()); if (bExpandChildProperties) { PropertyHandle->SetInstanceMetaData(TEXT("ShowOnlyInnerProperties"), TEXT("1")); } Category.AddProperty(PropertyHandle); };
314 Объявляет — IDetailCategoryBuilder& ViewportsCategoryBuilder = DetailBuilder.EditCategory(TEXT("CustomViewportsCategory"), LOCTEXT("CustomViewportsCategoryLabel", "Viewports"));
315 Вызывает AddProperty(ViewportsCategoryBuilder, TEXT("OuterViewportUpscalerSettingsRef"))
316 Вызывает AddProperty(ViewportsCategoryBuilder, TEXT("ViewportScreenPercentageMultiplierRef"))
317 Вызывает AddProperty(ViewportsCategoryBuilder, TEXT("FreezeRenderOuterViewportsRef"))
319 Объявляет — IDetailCategoryBuilder& InnerFrustumCategoryBuilder = DetailBuilder.EditCategory(TEXT("CustomICVFXCategory"), LOCTEXT("CustomICVFXCategoryLabel", "In-Camera VFX"));
320 Вызывает AddProperty(InnerFrustumCategoryBuilder, TEXT("GlobalInnerFrustumUpscalerSettingsRef"))
321 Вызывает AddProperty(InnerFrustumCategoryBuilder, TEXT("ShowInnerFrustumOverlapsRef"))
322 Вызывает AddProperty(InnerFrustumCategoryBuilder, GET_MEMBER_NAME_CHECKED(ADisplayClusterRootActor, InnerFrustumPriority))
325 Объявляет — IDetailCategoryBuilder& ViewportChromakeyCategoryBuilder = DetailBuilder.EditCategory(TEXT("CustomViewportChromakeyCategory"), LOCTEXT("CustomViewportChromakeyCategoryLabel", "Chromakey"));
326 Вызывает AddProperty(ViewportChromakeyCategoryBuilder, TEXT("GlobalChromakeyColorRef"))
328 Объявляет — IDetailCategoryBuilder& ViewportChromakeyMarkersCategoryBuilder = DetailBuilder.EditCategory(TEXT("CustomViewportChromakeyMarkersCategory"), LOCTEXT("CustomViewportChromakeyMarkersCategoryLabel", "Chromakey Markers"));
329 Вызывает AddProperty(ViewportChromakeyMarkersCategoryBuilder, TEXT("GlobalChromakeyMarkersRef"), true)
```

<a id="sym-803429"></a>

## FRootActorDetailsCustomization::AddDetailsPanelProperties::__anonc0dfbe430602

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/DataModelGenerators/DisplayClusterColorGradingGenerator_RootActor.cpp, строка 303 · function

```
FRootActorDetailsCustomization::AddDetailsPanelProperties::__anonc0dfbe430602(IDetailCategoryBuilder& Category, FName PropertyName, bool bExpandChildProperties = false)
```

Лямбда AST · строки 303–312

```
302 Захват лямбды — [&DetailBuilder]
304 Объявляет — TSharedRef<IPropertyHandle> PropertyHandle = DetailBuilder.GetProperty(PropertyName, ADisplayClusterRootActor::StaticClass());
306 Если (bExpandChildProperties)
308   Вызывает PropertyHandle->SetInstanceMetaData(TEXT("ShowOnlyInnerProperties"), TEXT("1"))
311 Вызывает Category.AddProperty(PropertyHandle)
```

<a id="sym-803430"></a>

## FFastEntireClusterColorGradingCustomization::FFastEntireClusterColorGradingCustomization

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/DataModelGenerators/DisplayClusterColorGradingGenerator_RootActor.cpp, строка 340 · function

```
FFastEntireClusterColorGradingCustomization::FFastEntireClusterColorGradingCustomization(const TSharedRef<FColorGradingEditorDataModel> & InColorGradingDataModel)
```

AST · строки 340–342

```
341 Инициализирует — : ColorGradingDataModel(InColorGradingDataModel)
342 Пустое тело функции.
```

<a id="sym-803431"></a>

## FFastEntireClusterColorGradingCustomization::CustomizeHeader

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/DataModelGenerators/DisplayClusterColorGradingGenerator_RootActor.cpp, строка 344 · function

```
void FFastEntireClusterColorGradingCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 344–350

```
346 Операция — HeaderRow.NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ]
```

<a id="sym-803432"></a>

## FFastEntireClusterColorGradingCustomization::CustomizeChildren

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/DataModelGenerators/DisplayClusterColorGradingGenerator_RootActor.cpp, строка 352 · function

```
void FFastEntireClusterColorGradingCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 352–362

```
354 Объявляет — const int32 GroupIndex = ColorGradingDataModel.IsValid() ? ColorGradingDataModel.Pin()->GetSelectedColorGradingGroupIndex() : INDEX_NONE;
356 Вызывает StructBuilder.AddProperty(StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationViewport_EntireClusterColorGrading, bEnableEntireClusterColorGrading)).ToSharedRef())
358 Если (GroupIndex < 1)
360   Вызывает StructBuilder.AddProperty(StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationViewport_EntireClusterColorGrading, ColorGradingSettings)).ToSharedRef())
```

<a id="sym-803433"></a>

## FFastPerViewportColorGradingCustomization::FFastPerViewportColorGradingCustomization

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/DataModelGenerators/DisplayClusterColorGradingGenerator_RootActor.cpp, строка 372 · function

```
FFastPerViewportColorGradingCustomization::FFastPerViewportColorGradingCustomization(const TSharedRef<FColorGradingEditorDataModel> & InColorGradingDataModel)
```

AST · строки 372–374

```
373 Инициализирует — : ColorGradingDataModel(InColorGradingDataModel)
374 Пустое тело функции.
```

<a id="sym-803434"></a>

## FFastPerViewportColorGradingCustomization::CustomizeHeader

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/DataModelGenerators/DisplayClusterColorGradingGenerator_RootActor.cpp, строка 376 · function

```
void FFastPerViewportColorGradingCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 376–382

```
378 Операция — HeaderRow.NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ]
```

<a id="sym-803435"></a>

## FFastPerViewportColorGradingCustomization::CustomizeChildren

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/DataModelGenerators/DisplayClusterColorGradingGenerator_RootActor.cpp, строка 384 · function

```
void FFastPerViewportColorGradingCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 384–396

```
386 Объявляет — const int32 ArrayIndex = StructPropertyHandle->GetIndexInArray();
387 Объявляет — const int32 GroupIndex = ColorGradingDataModel.IsValid() ? ColorGradingDataModel.Pin()->GetSelectedColorGradingGroupIndex() : INDEX_NONE;
389 Вызывает StructBuilder.AddProperty(StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationViewport_PerViewportColorGrading, bIsEnabled)).ToSharedRef())
390 Вызывает StructBuilder.AddProperty(StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationViewport_PerViewportColorGrading, Name)).ToSharedRef())
392 Если (GroupIndex == ArrayIndex + 1)
394   Вызывает StructBuilder.AddProperty(StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationViewport_PerViewportColorGrading, ColorGradingSettings)).ToSharedRef())
```

<a id="sym-803436"></a>

## FDisplayClusterColorGradingGenerator_RootActor::Initialize

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/DataModelGenerators/DisplayClusterColorGradingGenerator_RootActor.cpp, строка 402 · function

```
void FDisplayClusterColorGradingGenerator_RootActor::Initialize(const TSharedRef<class FColorGradingEditorDataModel> & ColorGradingDataModel,const TSharedRef<IPropertyRowGenerator> & PropertyRowGenerator)
```

AST · строки 402–418

```
404 Вызывает PropertyRowGenerator->RegisterInstancedCustomPropertyTypeLayout(FDisplayClusterConfigurationViewport_EntireClusterColorGrading::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateLambda([ColorGradingDataModel] { return MakeShared<FFastEntireClusterColorGradingCustomization>(ColorGradingDataModel); }))
409 Вызывает PropertyRowGenerator->RegisterInstancedCustomPropertyTypeLayout(FDisplayClusterConfigurationViewport_PerViewportColorGrading::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateLambda([ColorGradingDataModel] { return MakeShared<FFastPerViewportColorGradingCustomization>(ColorGradingDataModel); }))
414 Вызывает PropertyRowGenerator->RegisterInstancedCustomPropertyLayout(ADisplayClusterRootActor::StaticClass(), FOnGetDetailCustomizationInstance::CreateLambda([ColorGradingDataModel] { return MakeShared<FRootActorDetailsCustomization>(ColorGradingDataModel); }))
```

<a id="sym-803437"></a>

## FDisplayClusterColorGradingGenerator_RootActor::Initialize::__anonc0dfbe430702

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/DataModelGenerators/DisplayClusterColorGradingGenerator_RootActor.cpp, строка 405 · function

```
FDisplayClusterColorGradingGenerator_RootActor::Initialize::__anonc0dfbe430702
```

Лямбда AST · строки 405–407

```
404 Захват лямбды — [ColorGradingDataModel]
406 Возвращает MakeShared<FFastEntireClusterColorGradingCustomization>(ColorGradingDataModel)
```

<a id="sym-803438"></a>

## FDisplayClusterColorGradingGenerator_RootActor::Initialize::__anonc0dfbe430802

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/DataModelGenerators/DisplayClusterColorGradingGenerator_RootActor.cpp, строка 410 · function

```
FDisplayClusterColorGradingGenerator_RootActor::Initialize::__anonc0dfbe430802
```

Лямбда AST · строки 410–412

```
409 Захват лямбды — [ColorGradingDataModel]
411 Возвращает MakeShared<FFastPerViewportColorGradingCustomization>(ColorGradingDataModel)
```

<a id="sym-803439"></a>

## FDisplayClusterColorGradingGenerator_RootActor::Initialize::__anonc0dfbe430902

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/DataModelGenerators/DisplayClusterColorGradingGenerator_RootActor.cpp, строка 415 · function

```
FDisplayClusterColorGradingGenerator_RootActor::Initialize::__anonc0dfbe430902
```

Лямбда AST · строки 415–417

```
414 Захват лямбды — [ColorGradingDataModel]
416 Возвращает MakeShared<FRootActorDetailsCustomization>(ColorGradingDataModel)
```

<a id="sym-803440"></a>

## FDisplayClusterColorGradingGenerator_RootActor::Destroy

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/DataModelGenerators/DisplayClusterColorGradingGenerator_RootActor.cpp, строка 420 · function

```
void FDisplayClusterColorGradingGenerator_RootActor::Destroy(const TSharedRef<class FColorGradingEditorDataModel> & ColorGradingDataModel,const TSharedRef<IPropertyRowGenerator> & PropertyRowGenerator)
```

AST · строки 420–425

```
422 Вызывает PropertyRowGenerator->UnregisterInstancedCustomPropertyTypeLayout(FDisplayClusterConfigurationViewport_EntireClusterColorGrading::StaticStruct()->GetFName())
423 Вызывает PropertyRowGenerator->UnregisterInstancedCustomPropertyTypeLayout(FDisplayClusterConfigurationViewport_PerViewportColorGrading::StaticStruct()->GetFName())
424 Вызывает PropertyRowGenerator->UnregisterInstancedCustomPropertyLayout(ADisplayClusterRootActor::StaticClass())
```

<a id="sym-803441"></a>

## FDisplayClusterColorGradingGenerator_RootActor::GenerateDataModel

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/DataModelGenerators/DisplayClusterColorGradingGenerator_RootActor.cpp, строка 427 · function

```
void FDisplayClusterColorGradingGenerator_RootActor::GenerateDataModel(IPropertyRowGenerator & PropertyRowGenerator,FColorGradingEditorDataModel & OutColorGradingDataModel)
```

AST · строки 427–572

```
429 Вызывает RootActors.Empty()
431 Объявляет — const TArray<TWeakObjectPtr<UObject>>& SelectedObjects = PropertyRowGenerator.GetSelectedObjects();
432 Перебор — for (const TWeakObjectPtr<UObject>& SelectedObject : SelectedObjects)
434   Если (SelectedObject.IsValid() && SelectedObject->IsA<ADisplayClusterRootActor>())
436     Объявляет — TWeakObjectPtr<ADisplayClusterRootActor> SelectedRootActor = CastChecked<ADisplayClusterRootActor>(SelectedObject.Get());
437     Вызывает RootActors.Add(SelectedRootActor)
442 Если (TSharedPtr<IPropertyHandle> EntireClusterColorGradingHandle = FindPropertyHandle(PropertyRowGenerator, CREATE_PROPERTY_PATH(UDisplayClusterConfigurationData, StageSettings.EntireClusterColorGrading)))
444   Объявляет — FColorGradingEditorDataModel::FColorGradingGroup EntireClusterGroup = CreateColorGradingGroup(EntireClusterColorGradingHandle);
445   Записывает в EntireClusterGroup.EditConditionPropertyHandle значение EntireClusterColorGradingHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationViewport_EntireClusterColorGrading, bEnableEntireClusterColorGrading))
447   Записывает в EntireClusterGroup.GroupHeaderWidget значение SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0, 0, 4, 0) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(EntireClusterGroup.DisplayName) .Font(FAppStyle::Get().GetFontStyle("NormalFontBold")) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ CreateViewportComboBox(INDEX_NONE) ]
465   Вызывает OutColorGradingDataModel.ColorGradingGroups.Add(EntireClusterGroup)
469 Если (TSharedPtr<IPropertyHandle> PerViewportColorGradingHandle = FindPropertyHandle(PropertyRowGenerator, CREATE_PROPERTY_PATH(UDisplayClusterConfigurationData, StageSettings.PerViewportColorGrading)))
471   Вызывает check(PerViewportColorGradingHandle->AsArray().IsValid())
473   Объявляет — uint32 NumGroups;
474   Если (PerViewportColorGradingHandle->AsArray()->GetNumElements(NumGroups) == FPropertyAccess::Success)
476     Цикл — for (int32 Index = 0; Index < (int32)NumGroups; ++Index)
478       Объявляет — TSharedRef<IPropertyHandle> PerViewportElementHandle = PerViewportColorGradingHandle->AsArray()->GetElement(Index);
482       Объявляет — const bool bOverrideResetToDefault = true;
483       Объявляет — FColorGradingEditorDataModel::FColorGradingGroup PerViewportGroup = CreateColorGradingGroup(PerViewportElementHandle, bOverrideResetToDefault);
484       Записывает в PerViewportGroup.bCanBeDeleted значение true
485       Записывает в PerViewportGroup.bCanBeRenamed значение true
486       Записывает в PerViewportGroup.EditConditionPropertyHandle значение PerViewportElementHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationViewport_PerViewportColorGrading, bIsEnabled))
488       Вызывает PerViewportGroup.DetailsViewCategories.Add(TEXT("DetailView_PerViewport"))
490       Объявляет — TSharedPtr<IPropertyHandle> NamePropertyHandle = PerViewportElementHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationViewport_PerViewportColorGrading, Name));
491       Если (NamePropertyHandle.IsValid() && NamePropertyHandle->IsValidHandle())
493         Вызывает NamePropertyHandle->GetValue(PerViewportGroup.DisplayName)
496       Записывает в PerViewportGroup.GroupHeaderWidget значение SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0, 0, 4, 0) .VAlign(VAlign_Center) [ SNew(SInlineEditableTextBlock) .Cursor(EMouseCursor::TextEditBeam) .Font_Lambda([NamePropertyHandle] { FText Name = FText::GetEmpty(); if (NamePropertyHandle.IsValid() && NamePropertyHandle->IsValidHandle()) { NamePropertyHandle->GetValue(Name); } if (Name.IsEmpty()) { return FAppStyle::Get().GetFontStyle("NormalFontBoldItalic"); } return FAppStyle::Get().GetFontStyle("NormalFontBold"); }) .OnTextCommitted_Lambda([NamePropertyHandle](const FText& InText, ETextCommit::Type TextCommitType) { if (NamePropertyHandle.IsValid() && NamePropertyHandle->IsValidHandle()) { NamePropertyHandle->SetValue(InText); IDisplayClusterColorGrading::Get().GetColorGradingDrawerSingleton().RefreshColorGradingDrawers(); } }) .Text_Lambda([NamePropertyHandle]() { FText Name = FText::GetEmpty(); if (NamePropertyHandle.IsValid() && NamePropertyHandle->IsValidHandle()) { NamePropertyHandle->GetValue(Name); } if (Name.IsEmpty()) { return LOCTEXT("UnnamedPerViewportLabel", "Unnamed"); } return Name; }) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ CreateViewportComboBox(Index) ]
553       Вызывает OutColorGradingDataModel.ColorGradingGroups.Add(PerViewportGroup)
558 Записывает в OutColorGradingDataModel.bShowColorGradingGroupToolBar значение true
559 Записывает в OutColorGradingDataModel.ColorGradingGroupToolBarWidget значение SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnClicked(this, &FDisplayClusterColorGradingGenerator_RootActor::AddColorGradingGroup) .ContentPadding(FMargin(1.0f, 0.0f)) .VAlign(VAlign_Center) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.PlusCircle")) .ColorAndOpacity(FSlateColor::UseForeground()) ]
570 Вызывает OutColorGradingDataModel.OnColorGradingGroupDeleted().AddSP(this, &FDisplayClusterColorGradingGenerator_RootActor::DeleteColorGradingGroup)
571 Вызывает OutColorGradingDataModel.OnColorGradingGroupRenamed().AddSP(this, &FDisplayClusterColorGradingGenerator_RootActor::RenameColorGradingGroup)
```

<a id="sym-803442"></a>

## FDisplayClusterColorGradingGenerator_RootActor::GenerateDataModel::__anonc0dfbe430a02

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/DataModelGenerators/DisplayClusterColorGradingGenerator_RootActor.cpp, строка 505 · function

```
FDisplayClusterColorGradingGenerator_RootActor::GenerateDataModel::__anonc0dfbe430a02
```

Лямбда AST · строки 505–519

```
504 Захват лямбды — [NamePropertyHandle]
506 Объявляет — FText Name = FText::GetEmpty();
508 Если (NamePropertyHandle.IsValid() && NamePropertyHandle->IsValidHandle())
510   Вызывает NamePropertyHandle->GetValue(Name)
513 Если (Name.IsEmpty())
515   Возвращает FAppStyle::Get().GetFontStyle("NormalFontBoldItalic")
518 Возвращает FAppStyle::Get().GetFontStyle("NormalFontBold")
```

<a id="sym-803443"></a>

## FDisplayClusterColorGradingGenerator_RootActor::GenerateDataModel::__anonc0dfbe430b02

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/DataModelGenerators/DisplayClusterColorGradingGenerator_RootActor.cpp, строка 521 · function

```
FDisplayClusterColorGradingGenerator_RootActor::GenerateDataModel::__anonc0dfbe430b02(const FText& InText, ETextCommit::Type TextCommitType)
```

Лямбда AST · строки 521–527

```
520 Захват лямбды — [NamePropertyHandle]
522 Если (NamePropertyHandle.IsValid() && NamePropertyHandle->IsValidHandle())
524   Вызывает NamePropertyHandle->SetValue(InText)
525   Вызывает IDisplayClusterColorGrading::Get().GetColorGradingDrawerSingleton().RefreshColorGradingDrawers()
```

<a id="sym-803444"></a>

## FDisplayClusterColorGradingGenerator_RootActor::GenerateDataModel::__anonc0dfbe430c02

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/DataModelGenerators/DisplayClusterColorGradingGenerator_RootActor.cpp, строка 529 · function

```
FDisplayClusterColorGradingGenerator_RootActor::GenerateDataModel::__anonc0dfbe430c02()
```

Лямбда AST · строки 529–543

```
528 Захват лямбды — [NamePropertyHandle]
530 Объявляет — FText Name = FText::GetEmpty();
532 Если (NamePropertyHandle.IsValid() && NamePropertyHandle->IsValidHandle())
534   Вызывает NamePropertyHandle->GetValue(Name)
537 Если (Name.IsEmpty())
539   Возвращает LOCTEXT("UnnamedPerViewportLabel", "Unnamed")
542 Возвращает Name
```

<a id="sym-803445"></a>

## FDisplayClusterColorGradingGenerator_RootActor::AddColorGradingGroup

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/DataModelGenerators/DisplayClusterColorGradingGenerator_RootActor.cpp, строка 574 · function

```
FReply FDisplayClusterColorGradingGenerator_RootActor::AddColorGradingGroup()
```

AST · строки 574–598

```
576 Перебор — for (const TWeakObjectPtr<ADisplayClusterRootActor>& RootActor : RootActors)
578   Если (RootActor.IsValid())
580     Если (UDisplayClusterConfigurationData* ConfigData = RootActor->GetConfigData())
582       Объявляет — FScopedTransaction Transaction(LOCTEXT("AddViewportColorGradingGroupTransaction", "Add Viewport Group"));
584       Вызывает RootActor->Modify()
585       Вызывает ConfigData->Modify()
587       Объявляет — FDisplayClusterConfigurationViewport_PerViewportColorGrading NewColorGradingGroup;
588       Записывает в NewColorGradingGroup.Name значение LOCTEXT("NewViewportColorGradingGroupName", "NewViewportGroup")
590       Вызывает ConfigData->StageSettings.PerViewportColorGrading.Add(NewColorGradingGroup)
592       Вызывает IDisplayClusterColorGrading::Get().GetColorGradingDrawerSingleton().RefreshColorGradingDrawers()
597 Возвращает FReply::Handled()
```

<a id="sym-803446"></a>

## FDisplayClusterColorGradingGenerator_RootActor::DeleteColorGradingGroup

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/DataModelGenerators/DisplayClusterColorGradingGenerator_RootActor.cpp, строка 600 · function

```
void FDisplayClusterColorGradingGenerator_RootActor::DeleteColorGradingGroup(int32 GroupIndex)
```

AST · строки 600–623

```
602 Перебор — for (const TWeakObjectPtr<ADisplayClusterRootActor>& RootActor : RootActors)
604   Если (RootActor.IsValid())
606     Если (UDisplayClusterConfigurationData* ConfigData = RootActor->GetConfigData())
609       Если (ConfigData->StageSettings.PerViewportColorGrading.IsValidIndex(GroupIndex - 1))
611         Объявляет — FScopedTransaction Transaction(LOCTEXT("DeleteViewportColorGradingGroupTransaction", "Delete Viewport Group"));
613         Вызывает RootActor->Modify()
614         Вызывает ConfigData->Modify()
616         Вызывает ConfigData->StageSettings.PerViewportColorGrading.RemoveAt(GroupIndex - 1)
618         Вызывает IDisplayClusterColorGrading::Get().GetColorGradingDrawerSingleton().RefreshColorGradingDrawers()
```

<a id="sym-803447"></a>

## FDisplayClusterColorGradingGenerator_RootActor::RenameColorGradingGroup

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/DataModelGenerators/DisplayClusterColorGradingGenerator_RootActor.cpp, строка 625 · function

```
void FDisplayClusterColorGradingGenerator_RootActor::RenameColorGradingGroup(int32 GroupIndex,const FText & NewName)
```

AST · строки 625–648

```
627 Перебор — for (const TWeakObjectPtr<ADisplayClusterRootActor>& RootActor : RootActors)
629   Если (RootActor.IsValid())
631     Если (UDisplayClusterConfigurationData* ConfigData = RootActor->GetConfigData())
634       Если (ConfigData->StageSettings.PerViewportColorGrading.IsValidIndex(GroupIndex - 1))
636         Объявляет — FScopedTransaction Transaction(LOCTEXT("RenameViewportColorGradingGroupTransaction", "Rename Viewport Group"));
638         Вызывает RootActor->Modify()
639         Вызывает ConfigData->Modify()
641         Записывает в ConfigData->StageSettings.PerViewportColorGrading[GroupIndex - 1].Name значение NewName
643         Вызывает IDisplayClusterColorGrading::Get().GetColorGradingDrawerSingleton().RefreshColorGradingDrawers()
```

<a id="sym-803448"></a>

## FDisplayClusterColorGradingGenerator_RootActor::CreateViewportComboBox

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/DataModelGenerators/DisplayClusterColorGradingGenerator_RootActor.cpp, строка 650 · function

```
TSharedRef<SWidget> FDisplayClusterColorGradingGenerator_RootActor::CreateViewportComboBox(int32 PerViewportColorGradingIndex) const
```

AST · строки 650–677

```
652 Возвращает SNew(SComboButton) .HasDownArrow(true) .OnGetMenuContent(this, &FDisplayClusterColorGradingGenerator_RootActor::GetViewportComboBoxMenu, PerViewportColorGradingIndex) .ButtonContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0, 0, 4, 0) .VAlign(VAlign_Center) [ SNew(SImage) .Image(FDisplayClusterColorGradingStyle::Get().GetBrush("ColorGradingDrawer.Viewports")) .ColorAndOpacity(FSlateColor::UseForeground()) ] + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(this, &FDisplayClusterColorGradingGenerator_RootActor::GetViewportComboBoxText, PerViewportColorGradingIndex) ] ]
```

<a id="sym-803449"></a>

## FDisplayClusterColorGradingGenerator_RootActor::GetViewportComboBoxText

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/DataModelGenerators/DisplayClusterColorGradingGenerator_RootActor.cpp, строка 679 · function

```
FText FDisplayClusterColorGradingGenerator_RootActor::GetViewportComboBoxText(int32 PerViewportColorGradingIndex) const
```

AST · строки 679–728

```
682 Если (RootActors.Num() == 1)
684   Объявляет — TWeakObjectPtr<ADisplayClusterRootActor> RootActor = RootActors[0];
686   Если (RootActor.IsValid())
688     Если (UDisplayClusterConfigurationData* ConfigData = RootActor->GetConfigData())
692       Объявляет — int32 NumViewports = 0;
693       Если (ConfigData->StageSettings.PerViewportColorGrading.IsValidIndex(PerViewportColorGradingIndex))
695         Объявляет — FDisplayClusterConfigurationViewport_PerViewportColorGrading& PerViewportColorGrading = ConfigData->StageSettings.PerViewportColorGrading[PerViewportColorGradingIndex];
696         Записывает в NumViewports значение PerViewportColorGrading.ApplyPostProcessToObjects.Num()
698       Иначе
698         Если (ConfigData->Cluster)
700           Перебор — for (const TTuple<FString, TObjectPtr<UDisplayClusterConfigurationClusterNode>>& Node : ConfigData->Cluster->Nodes)
702             Если (IsValid(Node.Value) && !Node.Key.IsEmpty())
707               Перебор — for (const TTuple<FString, TObjectPtr<UDisplayClusterConfigurationViewport>>& Viewport : Node.Value->Viewports)
709                 Если (IsValid(Viewport.Value) && !Viewport.Key.IsEmpty())
711                   Операция — ++NumViewports
718       Возвращает FText::Format(LOCTEXT("PerViewportColorGradingGroup_NumViewports", "{0} {0}|plural(one=Viewport,other=Viewports)"), FText::AsNumber(NumViewports))
722 Иначе
722   Если (RootActors.Num() > 1)
724     Возвращает LOCTEXT("MultipleValuesSelectedLabel", "Multiple Values")
727 Возвращает FText::GetEmpty()
```

<a id="sym-803450"></a>

## FDisplayClusterColorGradingGenerator_RootActor::GetViewportComboBoxMenu

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/DataModelGenerators/DisplayClusterColorGradingGenerator_RootActor.cpp, строка 730 · function

```
TSharedRef<SWidget> FDisplayClusterColorGradingGenerator_RootActor::GetViewportComboBoxMenu(int32 PerViewportColorGradingIndex) const
```

AST · строки 730–829

```
732 Объявляет — FMenuBuilder MenuBuilder(false, nullptr);
735 Если (RootActors.Num() == 1)
737   Объявляет — TWeakObjectPtr<ADisplayClusterRootActor> RootActor = RootActors[0];
738   Если (RootActor.IsValid())
740     Если (UDisplayClusterConfigurationData* ConfigData = RootActor->GetConfigData())
743       Объявляет — TArray<FString> ViewportNames;
745       Если (ConfigData->Cluster)
747         Перебор — for (const TTuple<FString, TObjectPtr<UDisplayClusterConfigurationClusterNode>>& Node : ConfigData->Cluster->Nodes)
751           Если (IsValid(Node.Value) && !Node.Key.IsEmpty())
753             Перебор — for (const TTuple<FString, TObjectPtr<UDisplayClusterConfigurationViewport>>& Viewport : Node.Value->Viewports)
757               Если (IsValid(Viewport.Value) && !Viewport.Key.IsEmpty())
759                 Вызывает ViewportNames.Add(Viewport.Key)
766       Вызывает ViewportNames.Sort()
772       Объявляет — FDisplayClusterConfigurationViewport_PerViewportColorGrading* PerViewportColorGrading = ConfigData->StageSettings.PerViewportColorGrading.IsValidIndex(PerViewportColorGradingIndex) ? &ConfigData->StageSettings.PerViewportColorGrading[PerViewportColorGradingIndex] : nullptr;
776       Вызывает MenuBuilder.BeginSection(TEXT("ViewportSection"), LOCTEXT("ViewportsMenuSectionLabel", "Viewports"))
777       Перебор — for (const FString& ViewportName : ViewportNames)
779         Вызывает MenuBuilder.AddMenuEntry(FText::FromString(ViewportName), FText::GetEmpty(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([ConfigData , PerViewportColorGrading, ViewportName, InRootActor=RootActor.Get()] { if (PerViewportColorGrading) { if (PerViewportColorGrading->ApplyPostProcessToObjects.Contains(ViewportName)) { FScopedTransaction Transaction(LOCTEXT("RemoveViewportFromColorGradingGroupTransaction", "Remove Viewport from Group")); InRootActor->Modify(); ConfigData->Modify(); PerViewportColorGrading->ApplyPostProcessToObjects.Remove(ViewportName); } else { FScopedTransaction Transaction(LOCTEXT("AddViewportToColorGradingGroupTransaction", "Add Viewport to Group")); InRootActor->Modify(); ConfigData->Modify(); PerViewportColorGrading->ApplyPostProcessToObjects.Add(ViewportName); } } }), FCanExecuteAction::CreateLambda([PerViewportColorGrading] { return PerViewportColorGrading != nullptr; }), FGetActionCheckState::CreateLambda([PerViewportColorGrading, ViewportName] { // If the menu is for the EntireCluster group (PerViewportColorGrading is null), all viewport list items should be checked if (PerViewportColorGrading) { const bool bIsViewportInGroup = PerViewportColorGrading->ApplyPostProcessToObjects.Contains(ViewportName); return bIsViewportInGroup ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; } else { return ECheckBoxState::Checked; } }) ), NAME_None, EUserInterfaceActionType::ToggleButton)
823       Вызывает MenuBuilder.EndSection()
828 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-803451"></a>

## FDisplayClusterColorGradingGenerator_RootActor::GetViewportComboBoxMenu::__anonc0dfbe430d02

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/DataModelGenerators/DisplayClusterColorGradingGenerator_RootActor.cpp, строка 784 · function

```
FDisplayClusterColorGradingGenerator_RootActor::GetViewportComboBoxMenu::__anonc0dfbe430d02
```

Лямбда AST · строки 784–804

```
783 Захват лямбды — [ConfigData , PerViewportColorGrading, ViewportName, InRootActor=RootActor.Get()]
785 Если (PerViewportColorGrading)
787   Если (PerViewportColorGrading->ApplyPostProcessToObjects.Contains(ViewportName))
789     Объявляет — FScopedTransaction Transaction(LOCTEXT("RemoveViewportFromColorGradingGroupTransaction", "Remove Viewport from Group"));
790     Вызывает InRootActor->Modify()
791     Вызывает ConfigData->Modify()
793     Вызывает PerViewportColorGrading->ApplyPostProcessToObjects.Remove(ViewportName)
795   Иначе
797     Объявляет — FScopedTransaction Transaction(LOCTEXT("AddViewportToColorGradingGroupTransaction", "Add Viewport to Group"));
798     Вызывает InRootActor->Modify()
799     Вызывает ConfigData->Modify()
801     Вызывает PerViewportColorGrading->ApplyPostProcessToObjects.Add(ViewportName)
```

<a id="sym-803452"></a>

## FDisplayClusterColorGradingGenerator_RootActor::GetViewportComboBoxMenu::__anonc0dfbe430e02

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/DataModelGenerators/DisplayClusterColorGradingGenerator_RootActor.cpp, строка 805 · function

```
FDisplayClusterColorGradingGenerator_RootActor::GetViewportComboBoxMenu::__anonc0dfbe430e02
```

Лямбда AST · строки 805–805

```
805 Захват лямбды — [PerViewportColorGrading]
805 Возвращает PerViewportColorGrading != nullptr
```

<a id="sym-803453"></a>

## FDisplayClusterColorGradingGenerator_RootActor::GetViewportComboBoxMenu::__anonc0dfbe430f02

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/DataModelGenerators/DisplayClusterColorGradingGenerator_RootActor.cpp, строка 807 · function

```
FDisplayClusterColorGradingGenerator_RootActor::GetViewportComboBoxMenu::__anonc0dfbe430f02
```

Лямбда AST · строки 807–818

```
806 Захват лямбды — [PerViewportColorGrading, ViewportName]
809 Если (PerViewportColorGrading)
811   Объявляет — const bool bIsViewportInGroup = PerViewportColorGrading->ApplyPostProcessToObjects.Contains(ViewportName);
812   Возвращает bIsViewportInGroup ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
814 Иначе
816   Возвращает ECheckBoxState::Checked
```

<a id="sym-803454"></a>

## FDisplayClusterColorGradingGenerator_ICVFXCamera::MakeInstance

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/DataModelGenerators/DisplayClusterColorGradingGenerator_RootActor.cpp, строка 831 · function

```
TSharedRef<IColorGradingEditorDataModelGenerator> FDisplayClusterColorGradingGenerator_ICVFXCamera::MakeInstance()
```

AST · строки 831–834

```
833 Возвращает MakeShareable(new FDisplayClusterColorGradingGenerator_ICVFXCamera())
```

<a id="sym-803455"></a>

## FICVFXCameraColorGradingCustomization::FICVFXCameraColorGradingCustomization

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/DataModelGenerators/DisplayClusterColorGradingGenerator_RootActor.cpp, строка 843 · function

```
FICVFXCameraColorGradingCustomization::FICVFXCameraColorGradingCustomization(const TSharedRef<FColorGradingEditorDataModel> & InColorGradingDataModel)
```

AST · строки 843–845

```
844 Инициализирует — : ColorGradingDataModel(InColorGradingDataModel)
845 Пустое тело функции.
```

<a id="sym-803456"></a>

## FICVFXCameraColorGradingCustomization::CustomizeDetails

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/DataModelGenerators/DisplayClusterColorGradingGenerator_RootActor.cpp, строка 847 · function

```
void FICVFXCameraColorGradingCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 847–891

```
849 Объявляет — TArray<FName> Categories;
850 Вызывает DetailBuilder.GetCategoryNames(Categories)
852 Перебор — for (const FName& Category : Categories)
854   Вызывает DetailBuilder.HideCategory(Category)
858 Вызывает DetailBuilder.HideCategory(TEXT("TransformCommon"))
860 Объявляет — IDetailCategoryBuilder& CategoryBuilder = DetailBuilder.EditCategory(TEXT("ColorGradingCategory"));
862 Вызывает CategoryBuilder.AddProperty(DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UDisplayClusterICVFXCameraComponent, CameraSettings.bEnable)))
863 Вызывает CategoryBuilder.AddProperty(DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UDisplayClusterICVFXCameraComponent, CameraSettings.CustomFrustum.bEnable)))
864 Вызывает CategoryBuilder.AddProperty(DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UDisplayClusterICVFXCameraComponent, CameraSettings.Chromakey.bEnable)))
865 Вызывает CategoryBuilder.AddProperty(DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UDisplayClusterICVFXCameraComponent, CameraSettings.AllNodesColorGrading)))
866 Вызывает CategoryBuilder.AddProperty(DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UDisplayClusterICVFXCameraComponent, CameraSettings.PerNodeColorGrading)))
868 Вызывает AddColorGradingDetailProperties(DetailBuilder)
869 Вызывает AddDetailsPanelProperties(DetailBuilder)
871 Вызывает DetailBuilder.SortCategories([](const TMap<FName, IDetailCategoryBuilder*>& CategoryMap) { const TMap<FName, int32> SortOrder = { { TEXT("DetailView_AllNodes"), 0}, { TEXT("DetailView_PerNode"), 1}, { TEXT("DetailView_Exposure"), 2}, { TEXT("DetailView_ColorGrading"), 3}, { TEXT("DetailView_WhiteBalance"), 4}, { TEXT("DetailView_Misc"), 5} }; for (const TPair<FName, int32>& SortPair : SortOrder) { if (CategoryMap.Contains(SortPair.Key)) { CategoryMap[SortPair.Key]->SetSortOrder(SortPair.Value); } } })
```

<a id="sym-803457"></a>

## FICVFXCameraColorGradingCustomization::CustomizeDetails::__anonc0dfbe431002

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/DataModelGenerators/DisplayClusterColorGradingGenerator_RootActor.cpp, строка 872 · function

```
FICVFXCameraColorGradingCustomization::CustomizeDetails::__anonc0dfbe431002(const TMap<FName, IDetailCategoryBuilder*>& CategoryMap)
```

Лямбда AST · строки 872–890

```
871 Захват лямбды — []
873 Объявляет — const TMap<FName, int32> SortOrder = { { TEXT("DetailView_AllNodes"), 0}, { TEXT("DetailView_PerNode"), 1}, { TEXT("DetailView_Exposure"), 2}, { TEXT("DetailView_ColorGrading"), 3}, { TEXT("DetailView_WhiteBalance"), 4}, { TEXT("DetailView_Misc"), 5} };
883 Перебор — for (const TPair<FName, int32>& SortPair : SortOrder)
885   Если (CategoryMap.Contains(SortPair.Key))
887     Вызывает CategoryMap[SortPair.Key]->SetSortOrder(SortPair.Value)
```

<a id="sym-803458"></a>

## FICVFXCameraColorGradingCustomization::AddColorGradingDetailProperties

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/DataModelGenerators/DisplayClusterColorGradingGenerator_RootActor.cpp, строка 894 · function

```
void FICVFXCameraColorGradingCustomization::AddColorGradingDetailProperties(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 894–957

```
896 Объявляет — auto AddColorGradingSettings = [&DetailBuilder](const TSharedRef<IPropertyHandle>& ColorGradingSettingsHandle, bool bOverrideResetToDefault) { IDetailCategoryBuilder& DetailExposureCategoryBuilder = DetailBuilder.EditCategory(TEXT("DetailView_Exposure"), LOCTEXT("DetailView_ExposureDisplayName", "Exposure")); DetailExposureCategoryBuilder.AddProperty(MakePropertyTransactional(ColorGradingSettingsHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationViewport_ColorGradingRenderingSettings, AutoExposureBias)))); IDetailCategoryBuilder& DetailColorGradingCategoryBuilder = DetailBuilder.EditCategory(TEXT("DetailView_ColorGrading"), LOCTEXT("DetailView_ColorGradingDisplayName", "Color Grading")); DetailColorGradingCategoryBuilder.AddProperty(MakePropertyTransactional(ColorGradingSettingsHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationViewport_ColorGradingRenderingSettings, ColorCorrectionShadowsMax)))); DetailColorGradingCategoryBuilder.AddProperty(MakePropertyTransactional(ColorGradingSettingsHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationViewport_ColorGradingRenderingSettings, ColorCorrectionHighlightsMin)))); DetailColorGradingCategoryBuilder.AddProperty(MakePropertyTransactional(ColorGradingSettingsHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationViewport_ColorGradingRenderingSettings, ColorCorrectionHighlightsMax)))); IDetailCategoryBuilder& DetailWhiteBalanceCategoryBuilder = DetailBuilder.EditCategory(TEXT("DetailView_WhiteBalance"), LOCTEXT("DetailView_WhiteBalanceDisplayName", "White Balance")); DetailWhiteBalanceCategoryBuilder.AddProperty(ColorGradingSettingsHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationViewport_ColorGradingWhiteBalanceSettings, TemperatureType))); if (bOverrideResetToDefault) { // Due to the way the editor handles resetting properties that are in structs inside an array, we must override the reset to default // behavior to ensure the value we reset to is a sensible value and not just zero DetailWhiteBalanceCategoryBuilder.AddProperty(MakePropertyTransactional(ColorGradingSettingsHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationViewport_ColorGradingWhiteBalanceSettings, WhiteTemp)))) .OverrideResetToDefault(FResetToDefaultOverride::Create(FResetToDefaultHandler::CreateLambda([](TSharedPtr<IPropertyHandle> InPropertyHandle) { InPropertyHandle->SetValue(6500.0f); }))); } else { DetailWhiteBalanceCategoryBuilder.AddProperty(MakePropertyTransactional(ColorGradingSettingsHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationViewport_ColorGradingWhiteBalanceSettings, WhiteTemp)))); } DetailWhiteBalanceCategoryBuilder.AddProperty(MakePropertyTransactional(ColorGradingSettingsHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationViewport_ColorGradingWhiteBalanceSettings, WhiteTint)))); IDetailCategoryBuilder& DetailMiscCategoryBuilder = DetailBuilder.EditCategory(TEXT("DetailView_Misc"), LOCTEXT("DetailView_MiscDisplayName", "Misc")); DetailMiscCategoryBuilder.AddProperty(MakePropertyTransactional(ColorGradingSettingsHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationViewport_ColorGradingMiscSettings, BlueCorrection)))); DetailMiscCategoryBuilder.AddProperty(MakePropertyTransactional(ColorGradingSettingsHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationViewport_ColorGradingMiscSettings, ExpandGamut)))); DetailMiscCategoryBuilder.AddProperty(ColorGradingSettingsHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationViewport_ColorGradingMiscSettings, SceneColorTint))); };
932 Объявляет — const int32 GroupIndex = ColorGradingDataModel.IsValid() ? ColorGradingDataModel.Pin()->GetSelectedColorGradingGroupIndex() : INDEX_NONE;
933 Объявляет — uint32 ArraySize = 0;
935 Объявляет — TSharedPtr<IPropertyHandle> ArrayPropertyHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UDisplayClusterICVFXCameraComponent, CameraSettings.PerNodeColorGrading));
936 Вызывает check(ArrayPropertyHandle->AsArray())
937 Вызывает ArrayPropertyHandle->AsArray()->GetNumElements(ArraySize)
939 Если (GroupIndex > 0 && GroupIndex <= (int32)ArraySize)
941   Объявляет — const int32 Index = GroupIndex - 1;
942   Объявляет — IDetailCategoryBuilder& PerNodeSettingsCategoryBuilder = DetailBuilder.EditCategory(TEXT("DetailView_PerNode"), LOCTEXT("DetailView_PerNodeDisplayName", "Per-Node Settings"));
943   Вызывает PerNodeSettingsCategoryBuilder.AddProperty(DetailBuilder.GetProperty(GET_MEMBER_NAME_ARRAY_CHECKED(UDisplayClusterICVFXCameraComponent, CameraSettings.PerNodeColorGrading[Index].bEntireClusterColorGrading, Index)))
944   Вызывает PerNodeSettingsCategoryBuilder.AddProperty(DetailBuilder.GetProperty(GET_MEMBER_NAME_ARRAY_CHECKED(UDisplayClusterICVFXCameraComponent, CameraSettings.PerNodeColorGrading[Index].bAllNodesColorGrading, Index)))
946   Объявляет — const bool bOverrideResetToDefault = true;
947   Вызывает AddColorGradingSettings(DetailBuilder.GetProperty(GET_MEMBER_NAME_ARRAY_CHECKED(UDisplayClusterICVFXCameraComponent, CameraSettings.PerNodeColorGrading[Index].ColorGradingSettings, Index)), bOverrideResetToDefault)
949 Иначе
951   Объявляет — IDetailCategoryBuilder& AllNodeSettingsCategoryBuilder = DetailBuilder.EditCategory(TEXT("DetailView_AllNodes"), LOCTEXT("DetailView_AllNodesDisplayName", "All Nodes Settings"));
952   Вызывает AllNodeSettingsCategoryBuilder.AddProperty(DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UDisplayClusterICVFXCameraComponent, CameraSettings.AllNodesColorGrading.bEnableEntireClusterColorGrading)))
954   Объявляет — const bool bOverrideResetToDefault = false;
955   Вызывает AddColorGradingSettings(DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UDisplayClusterICVFXCameraComponent, CameraSettings.AllNodesColorGrading.ColorGradingSettings)), bOverrideResetToDefault)
```

<a id="sym-803459"></a>

## FICVFXCameraColorGradingCustomization::AddColorGradingDetailProperties::__anonc0dfbe431102

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/DataModelGenerators/DisplayClusterColorGradingGenerator_RootActor.cpp, строка 897 · function

```
FICVFXCameraColorGradingCustomization::AddColorGradingDetailProperties::__anonc0dfbe431102(const TSharedRef<IPropertyHandle>& ColorGradingSettingsHandle, bool bOverrideResetToDefault)
```

Лямбда AST · строки 897–930

```
896 Захват лямбды — [&DetailBuilder]
898 Объявляет — IDetailCategoryBuilder& DetailExposureCategoryBuilder = DetailBuilder.EditCategory(TEXT("DetailView_Exposure"), LOCTEXT("DetailView_ExposureDisplayName", "Exposure"));
899 Вызывает DetailExposureCategoryBuilder.AddProperty(MakePropertyTransactional(ColorGradingSettingsHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationViewport_ColorGradingRenderingSettings, AutoExposureBias))))
901 Объявляет — IDetailCategoryBuilder& DetailColorGradingCategoryBuilder = DetailBuilder.EditCategory(TEXT("DetailView_ColorGrading"), LOCTEXT("DetailView_ColorGradingDisplayName", "Color Grading"));
902 Вызывает DetailColorGradingCategoryBuilder.AddProperty(MakePropertyTransactional(ColorGradingSettingsHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationViewport_ColorGradingRenderingSettings, ColorCorrectionShadowsMax))))
903 Вызывает DetailColorGradingCategoryBuilder.AddProperty(MakePropertyTransactional(ColorGradingSettingsHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationViewport_ColorGradingRenderingSettings, ColorCorrectionHighlightsMin))))
904 Вызывает DetailColorGradingCategoryBuilder.AddProperty(MakePropertyTransactional(ColorGradingSettingsHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationViewport_ColorGradingRenderingSettings, ColorCorrectionHighlightsMax))))
906 Объявляет — IDetailCategoryBuilder& DetailWhiteBalanceCategoryBuilder = DetailBuilder.EditCategory(TEXT("DetailView_WhiteBalance"), LOCTEXT("DetailView_WhiteBalanceDisplayName", "White Balance"));
907 Вызывает DetailWhiteBalanceCategoryBuilder.AddProperty(ColorGradingSettingsHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationViewport_ColorGradingWhiteBalanceSettings, TemperatureType)))
909 Если (bOverrideResetToDefault)
913   Вызывает DetailWhiteBalanceCategoryBuilder.AddProperty(MakePropertyTransactional(ColorGradingSettingsHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationViewport_ColorGradingWhiteBalanceSettings, WhiteTemp)))) .OverrideResetToDefault(FResetToDefaultOverride::Create(FResetToDefaultHandler::CreateLambda([](TSharedPtr<IPropertyHandle> InPropertyHandle) { InPropertyHandle->SetValue(6500.0f); })))
919 Иначе
921   Вызывает DetailWhiteBalanceCategoryBuilder.AddProperty(MakePropertyTransactional(ColorGradingSettingsHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationViewport_ColorGradingWhiteBalanceSettings, WhiteTemp))))
924 Вызывает DetailWhiteBalanceCategoryBuilder.AddProperty(MakePropertyTransactional(ColorGradingSettingsHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationViewport_ColorGradingWhiteBalanceSettings, WhiteTint))))
926 Объявляет — IDetailCategoryBuilder& DetailMiscCategoryBuilder = DetailBuilder.EditCategory(TEXT("DetailView_Misc"), LOCTEXT("DetailView_MiscDisplayName", "Misc"));
927 Вызывает DetailMiscCategoryBuilder.AddProperty(MakePropertyTransactional(ColorGradingSettingsHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationViewport_ColorGradingMiscSettings, BlueCorrection))))
928 Вызывает DetailMiscCategoryBuilder.AddProperty(MakePropertyTransactional(ColorGradingSettingsHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationViewport_ColorGradingMiscSettings, ExpandGamut))))
929 Вызывает DetailMiscCategoryBuilder.AddProperty(ColorGradingSettingsHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationViewport_ColorGradingMiscSettings, SceneColorTint)))
```

<a id="sym-803460"></a>

## FICVFXCameraColorGradingCustomization::AddColorGradingDetailProperties::__anonc0dfbe431102::__anonc0dfbe431202

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/DataModelGenerators/DisplayClusterColorGradingGenerator_RootActor.cpp, строка 915 · function

```
FICVFXCameraColorGradingCustomization::AddColorGradingDetailProperties::__anonc0dfbe431102::__anonc0dfbe431202(TSharedPtr<IPropertyHandle> InPropertyHandle)
```

Лямбда AST · строки 915–917

```
914 Захват лямбды — []
916 Вызывает InPropertyHandle->SetValue(6500.0f)
```

<a id="sym-803461"></a>

## FICVFXCameraColorGradingCustomization::AddDetailsPanelProperties

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/DataModelGenerators/DisplayClusterColorGradingGenerator_RootActor.cpp, строка 959 · function

```
void FICVFXCameraColorGradingCustomization::AddDetailsPanelProperties(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 959–995

```
961 Объявляет — auto AddProperty = [&DetailBuilder](IDetailCategoryBuilder& Category, FName PropertyName, bool bExpandChildProperties = false) { TSharedRef<IPropertyHandle> PropertyHandle = DetailBuilder.GetProperty(PropertyName, UDisplayClusterICVFXCameraComponent::StaticClass()); if (bExpandChildProperties) { PropertyHandle->SetInstanceMetaData(TEXT("ShowOnlyInnerProperties"), TEXT("1")); } Category.AddProperty(PropertyHandle); };
973 Объявляет — IDetailCategoryBuilder& ICVFXCategoryBuilder = DetailBuilder.EditCategory(TEXT("CustomICVFXCategory"), LOCTEXT("CustomICVFXCategoryLabel", "In-Camera VFX"));
974 Вызывает AddProperty(ICVFXCategoryBuilder, TEXT("UpscalerSettingsRef"))
975 Вызывает AddProperty(ICVFXCategoryBuilder, TEXT("BufferRatioRef"))
976 Вызывает AddProperty(ICVFXCategoryBuilder, TEXT("ExternalCameraActorRef"))
977 Вызывает AddProperty(ICVFXCategoryBuilder, TEXT("HiddenICVFXViewportsRef"))
979 Объявляет — IDetailCategoryBuilder& SoftEdgeCategoryBuilder = DetailBuilder.EditCategory(TEXT("CustomSoftEdgeCategory"), LOCTEXT("CustomSoftEdgeCategoryLabel", "Soft Edge"));
980 Вызывает AddProperty(SoftEdgeCategoryBuilder, TEXT("SoftEdgeRef"), true)
982 Объявляет — IDetailCategoryBuilder& BorderCategoryBuilder = DetailBuilder.EditCategory(TEXT("CustomBorderCategory"), LOCTEXT("CustomBorderCategoryLabel", "Border"));
983 Вызывает AddProperty(BorderCategoryBuilder, TEXT("BorderRef"), true)
985 Объявляет — IDetailCategoryBuilder& OverscanCategoryBuilder = DetailBuilder.EditCategory(TEXT("CustomOverscanCategory"), LOCTEXT("CustomOverscanCategoryLabel", "Inner Frustum Overscan"));
986 Вызывает AddProperty(OverscanCategoryBuilder, TEXT("CustomFrustumRef"), true)
988 Объявляет — IDetailCategoryBuilder& ChromakeyCategoryBuilder = DetailBuilder.EditCategory(TEXT("CustomChromakeyCategory"), LOCTEXT("CustomChromakeyCategoryLabel", "Chromakey"));
989 Вызывает AddProperty(ChromakeyCategoryBuilder, TEXT("ChromakeyTypeRef"))
990 Вызывает AddProperty(ChromakeyCategoryBuilder, TEXT("ChromakeySettingsSourceRef"))
991 Вызывает AddProperty(ChromakeyCategoryBuilder, TEXT("ChromakeyColorRef"))
993 Объявляет — IDetailCategoryBuilder& ChromakeyMarkersCategoryBuilder = DetailBuilder.EditCategory(TEXT("CustomChromakeyMarkersCategory"), LOCTEXT("CustomChromakeyMarkersCategoryLabel", "ChromakeyMarkers"));
994 Вызывает AddProperty(ChromakeyMarkersCategoryBuilder, TEXT("ChromakeyMarkersRef"), true)
```

<a id="sym-803462"></a>

## FICVFXCameraColorGradingCustomization::AddDetailsPanelProperties::__anonc0dfbe431302

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/DataModelGenerators/DisplayClusterColorGradingGenerator_RootActor.cpp, строка 962 · function

```
FICVFXCameraColorGradingCustomization::AddDetailsPanelProperties::__anonc0dfbe431302(IDetailCategoryBuilder& Category, FName PropertyName, bool bExpandChildProperties = false)
```

Лямбда AST · строки 962–971

```
961 Захват лямбды — [&DetailBuilder]
963 Объявляет — TSharedRef<IPropertyHandle> PropertyHandle = DetailBuilder.GetProperty(PropertyName, UDisplayClusterICVFXCameraComponent::StaticClass());
965 Если (bExpandChildProperties)
967   Вызывает PropertyHandle->SetInstanceMetaData(TEXT("ShowOnlyInnerProperties"), TEXT("1"))
970 Вызывает Category.AddProperty(PropertyHandle)
```

<a id="sym-803463"></a>

## FFastAllNodesColorGradingCustomization::FFastAllNodesColorGradingCustomization

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/DataModelGenerators/DisplayClusterColorGradingGenerator_RootActor.cpp, строка 1005 · function

```
FFastAllNodesColorGradingCustomization::FFastAllNodesColorGradingCustomization(const TSharedRef<FColorGradingEditorDataModel> & InColorGradingDataModel)
```

AST · строки 1005–1007

```
1006 Инициализирует — : ColorGradingDataModel(InColorGradingDataModel)
1007 Пустое тело функции.
```

<a id="sym-803464"></a>

## FFastAllNodesColorGradingCustomization::CustomizeHeader

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/DataModelGenerators/DisplayClusterColorGradingGenerator_RootActor.cpp, строка 1009 · function

```
void FFastAllNodesColorGradingCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 1009–1015

```
1011 Операция — HeaderRow.NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ]
```

<a id="sym-803465"></a>

## FFastAllNodesColorGradingCustomization::CustomizeChildren

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/DataModelGenerators/DisplayClusterColorGradingGenerator_RootActor.cpp, строка 1017 · function

```
void FFastAllNodesColorGradingCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 1017–1027

```
1019 Объявляет — const int32 GroupIndex = ColorGradingDataModel.IsValid() ? ColorGradingDataModel.Pin()->GetSelectedColorGradingGroupIndex() : INDEX_NONE;
1021 Вызывает StructBuilder.AddProperty(StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationViewport_AllNodesColorGrading, bEnableInnerFrustumAllNodesColorGrading)).ToSharedRef())
1023 Если (GroupIndex < 1)
1025   Вызывает StructBuilder.AddProperty(StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationViewport_AllNodesColorGrading, ColorGradingSettings)).ToSharedRef())
```

<a id="sym-803466"></a>

## FFastPerNodeColorGradingCustomization::FFastPerNodeColorGradingCustomization

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/DataModelGenerators/DisplayClusterColorGradingGenerator_RootActor.cpp, строка 1037 · function

```
FFastPerNodeColorGradingCustomization::FFastPerNodeColorGradingCustomization(const TSharedRef<FColorGradingEditorDataModel> & InColorGradingDataModel)
```

AST · строки 1037–1039

```
1038 Инициализирует — : ColorGradingDataModel(InColorGradingDataModel)
1039 Пустое тело функции.
```

<a id="sym-803467"></a>

## FFastPerNodeColorGradingCustomization::CustomizeHeader

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/DataModelGenerators/DisplayClusterColorGradingGenerator_RootActor.cpp, строка 1041 · function

```
void FFastPerNodeColorGradingCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 1041–1047

```
1043 Операция — HeaderRow.NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ]
```

<a id="sym-803468"></a>

## FFastPerNodeColorGradingCustomization::CustomizeChildren

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/DataModelGenerators/DisplayClusterColorGradingGenerator_RootActor.cpp, строка 1049 · function

```
void FFastPerNodeColorGradingCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 1049–1061

```
1051 Объявляет — const int32 ArrayIndex = StructPropertyHandle->GetIndexInArray();
1052 Объявляет — const int32 GroupIndex = ColorGradingDataModel.IsValid() ? ColorGradingDataModel.Pin()->GetSelectedColorGradingGroupIndex() : INDEX_NONE;
1054 Вызывает StructBuilder.AddProperty(StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationViewport_PerNodeColorGrading, bIsEnabled)).ToSharedRef())
1055 Вызывает StructBuilder.AddProperty(StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationViewport_PerNodeColorGrading, Name)).ToSharedRef())
1057 Если (GroupIndex == ArrayIndex + 1)
1059   Вызывает StructBuilder.AddProperty(StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationViewport_PerNodeColorGrading, ColorGradingSettings)).ToSharedRef())
```

<a id="sym-803469"></a>

## FDisplayClusterColorGradingGenerator_ICVFXCamera::Initialize

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/DataModelGenerators/DisplayClusterColorGradingGenerator_RootActor.cpp, строка 1067 · function

```
void FDisplayClusterColorGradingGenerator_ICVFXCamera::Initialize(const TSharedRef<class FColorGradingEditorDataModel> & ColorGradingDataModel,const TSharedRef<IPropertyRowGenerator> & PropertyRowGenerator)
```

AST · строки 1067–1083

```
1069 Вызывает PropertyRowGenerator->RegisterInstancedCustomPropertyTypeLayout(FDisplayClusterConfigurationViewport_AllNodesColorGrading::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateLambda([ColorGradingDataModel] { return MakeShared<FFastAllNodesColorGradingCustomization>(ColorGradingDataModel); }))
1074 Вызывает PropertyRowGenerator->RegisterInstancedCustomPropertyTypeLayout(FDisplayClusterConfigurationViewport_PerNodeColorGrading::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateLambda([ColorGradingDataModel] { return MakeShared<FFastPerNodeColorGradingCustomization>(ColorGradingDataModel); }))
1079 Вызывает PropertyRowGenerator->RegisterInstancedCustomPropertyLayout(UDisplayClusterICVFXCameraComponent::StaticClass(), FOnGetDetailCustomizationInstance::CreateLambda([ColorGradingDataModel] { return MakeShared<FICVFXCameraColorGradingCustomization>(ColorGradingDataModel); }))
```

<a id="sym-803470"></a>

## FDisplayClusterColorGradingGenerator_ICVFXCamera::Initialize::__anonc0dfbe431402

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/DataModelGenerators/DisplayClusterColorGradingGenerator_RootActor.cpp, строка 1070 · function

```
FDisplayClusterColorGradingGenerator_ICVFXCamera::Initialize::__anonc0dfbe431402
```

Лямбда AST · строки 1070–1072

```
1069 Захват лямбды — [ColorGradingDataModel]
1071 Возвращает MakeShared<FFastAllNodesColorGradingCustomization>(ColorGradingDataModel)
```

<a id="sym-803471"></a>

## FDisplayClusterColorGradingGenerator_ICVFXCamera::Initialize::__anonc0dfbe431502

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/DataModelGenerators/DisplayClusterColorGradingGenerator_RootActor.cpp, строка 1075 · function

```
FDisplayClusterColorGradingGenerator_ICVFXCamera::Initialize::__anonc0dfbe431502
```

Лямбда AST · строки 1075–1077

```
1074 Захват лямбды — [ColorGradingDataModel]
1076 Возвращает MakeShared<FFastPerNodeColorGradingCustomization>(ColorGradingDataModel)
```

<a id="sym-803472"></a>

## FDisplayClusterColorGradingGenerator_ICVFXCamera::Initialize::__anonc0dfbe431602

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/DataModelGenerators/DisplayClusterColorGradingGenerator_RootActor.cpp, строка 1080 · function

```
FDisplayClusterColorGradingGenerator_ICVFXCamera::Initialize::__anonc0dfbe431602
```

Лямбда AST · строки 1080–1082

```
1079 Захват лямбды — [ColorGradingDataModel]
1081 Возвращает MakeShared<FICVFXCameraColorGradingCustomization>(ColorGradingDataModel)
```

<a id="sym-803473"></a>

## FDisplayClusterColorGradingGenerator_ICVFXCamera::Destroy

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/DataModelGenerators/DisplayClusterColorGradingGenerator_RootActor.cpp, строка 1085 · function

```
void FDisplayClusterColorGradingGenerator_ICVFXCamera::Destroy(const TSharedRef<class FColorGradingEditorDataModel> & ColorGradingDataModel,const TSharedRef<IPropertyRowGenerator> & PropertyRowGenerator)
```

AST · строки 1085–1090

```
1087 Вызывает PropertyRowGenerator->UnregisterInstancedCustomPropertyTypeLayout(FDisplayClusterConfigurationViewport_AllNodesColorGrading::StaticStruct()->GetFName())
1088 Вызывает PropertyRowGenerator->UnregisterInstancedCustomPropertyTypeLayout(FDisplayClusterConfigurationViewport_PerNodeColorGrading::StaticStruct()->GetFName())
1089 Вызывает PropertyRowGenerator->UnregisterInstancedCustomPropertyLayout(UDisplayClusterICVFXCameraComponent::StaticClass())
```

<a id="sym-803474"></a>

## FDisplayClusterColorGradingGenerator_ICVFXCamera::GenerateDataModel

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/DataModelGenerators/DisplayClusterColorGradingGenerator_RootActor.cpp, строка 1092 · function

```
void FDisplayClusterColorGradingGenerator_ICVFXCamera::GenerateDataModel(IPropertyRowGenerator & PropertyRowGenerator,FColorGradingEditorDataModel & OutColorGradingDataModel)
```

AST · строки 1092–1239

```
1094 Вызывает CameraComponents.Empty()
1096 Объявляет — const TArray<TWeakObjectPtr<UObject>>& SelectedObjects = PropertyRowGenerator.GetSelectedObjects();
1097 Перебор — for (const TWeakObjectPtr<UObject>& SelectedObject : SelectedObjects)
1099   Если (SelectedObject.IsValid() && SelectedObject->IsA<UDisplayClusterICVFXCameraComponent>())
1101     Объявляет — TWeakObjectPtr<UDisplayClusterICVFXCameraComponent> SelectedCameraComponent = CastChecked<UDisplayClusterICVFXCameraComponent>(SelectedObject.Get());
1102     Вызывает CameraComponents.Add(SelectedCameraComponent)
1107 Если (TSharedPtr<IPropertyHandle> AllNodesColorGradingHandle = FindPropertyHandle(PropertyRowGenerator, CREATE_PROPERTY_PATH(UDisplayClusterICVFXCameraComponent, CameraSettings.AllNodesColorGrading)))
1109   Объявляет — FColorGradingEditorDataModel::FColorGradingGroup AllNodesGroup = CreateColorGradingGroup(AllNodesColorGradingHandle);
1110   Записывает в AllNodesGroup.EditConditionPropertyHandle значение AllNodesColorGradingHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationViewport_AllNodesColorGrading, bEnableInnerFrustumAllNodesColorGrading))
1112   Вызывает AllNodesGroup.DetailsViewCategories.Add(TEXT("DetailView_AllNodes"))
1114   Записывает в AllNodesGroup.GroupHeaderWidget значение SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0, 0, 4, 0) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(AllNodesGroup.DisplayName) .Font(FAppStyle::Get().GetFontStyle("NormalFontBold")) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ CreateNodeComboBox(INDEX_NONE) ]
1132   Вызывает OutColorGradingDataModel.ColorGradingGroups.Add(AllNodesGroup)
1136 Если (TSharedPtr<IPropertyHandle> PerNodeColorGradingHandle = FindPropertyHandle(PropertyRowGenerator, CREATE_PROPERTY_PATH(UDisplayClusterICVFXCameraComponent, CameraSettings.PerNodeColorGrading)))
1138   Вызывает check(PerNodeColorGradingHandle->AsArray().IsValid())
1140   Объявляет — uint32 NumGroups;
1141   Если (PerNodeColorGradingHandle->AsArray()->GetNumElements(NumGroups) == FPropertyAccess::Success)
1143     Цикл — for (int32 Index = 0; Index < (int32)NumGroups; ++Index)
1145       Объявляет — TSharedRef<IPropertyHandle> PerNodeElementHandle = PerNodeColorGradingHandle->AsArray()->GetElement(Index);
1149       Объявляет — const bool bOverrideResetToDefault = true;
1150       Объявляет — FColorGradingEditorDataModel::FColorGradingGroup PerNodeGroup = CreateColorGradingGroup(PerNodeElementHandle, bOverrideResetToDefault);
1151       Записывает в PerNodeGroup.bCanBeDeleted значение true
1152       Записывает в PerNodeGroup.bCanBeRenamed значение true
1153       Записывает в PerNodeGroup.EditConditionPropertyHandle значение PerNodeElementHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationViewport_PerNodeColorGrading, bIsEnabled))
1155       Вызывает PerNodeGroup.DetailsViewCategories.Add(TEXT("DetailView_PerNode"))
1157       Объявляет — TSharedPtr<IPropertyHandle> NamePropertyHandle = PerNodeElementHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationViewport_PerNodeColorGrading, Name));
1158       Если (NamePropertyHandle.IsValid() && NamePropertyHandle->IsValidHandle())
1160         Вызывает NamePropertyHandle->GetValue(PerNodeGroup.DisplayName)
1163       Записывает в PerNodeGroup.GroupHeaderWidget значение SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0, 0, 4, 0) .VAlign(VAlign_Center) [ SNew(SInlineEditableTextBlock) .Cursor(EMouseCursor::TextEditBeam) .Font_Lambda([NamePropertyHandle] { FText Name = FText::GetEmpty(); if (NamePropertyHandle.IsValid() && NamePropertyHandle->IsValidHandle()) { NamePropertyHandle->GetValue(Name); } if (Name.IsEmpty()) { return FAppStyle::Get().GetFontStyle("NormalFontBoldItalic"); } return FAppStyle::Get().GetFontStyle("NormalFontBold"); }) .OnTextCommitted_Lambda([NamePropertyHandle](const FText& InText, ETextCommit::Type TextCommitType) { if (NamePropertyHandle.IsValid() && NamePropertyHandle->IsValidHandle()) { NamePropertyHandle->SetValue(InText); IDisplayClusterColorGrading::Get().GetColorGradingDrawerSingleton().RefreshColorGradingDrawers(); } }) .Text_Lambda([NamePropertyHandle]() { FText Name = FText::GetEmpty(); if (NamePropertyHandle.IsValid() && NamePropertyHandle->IsValidHandle()) { NamePropertyHandle->GetValue(Name); } if (Name.IsEmpty()) { return LOCTEXT("UnnamedPerNodeLabel", "Unnamed"); } return Name; }) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ CreateNodeComboBox(Index) ]
1220       Вызывает OutColorGradingDataModel.ColorGradingGroups.Add(PerNodeGroup)
1225 Записывает в OutColorGradingDataModel.bShowColorGradingGroupToolBar значение true
1226 Записывает в OutColorGradingDataModel.ColorGradingGroupToolBarWidget значение SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnClicked(this, &FDisplayClusterColorGradingGenerator_ICVFXCamera::AddColorGradingGroup) .ContentPadding(FMargin(1.0f, 0.0f)) .VAlign(VAlign_Center) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.PlusCircle")) .ColorAndOpacity(FSlateColor::UseForeground()) ]
1237 Вызывает OutColorGradingDataModel.OnColorGradingGroupDeleted().AddSP(this, &FDisplayClusterColorGradingGenerator_ICVFXCamera::DeleteColorGradingGroup)
1238 Вызывает OutColorGradingDataModel.OnColorGradingGroupRenamed().AddSP(this, &FDisplayClusterColorGradingGenerator_ICVFXCamera::RenameColorGradingGroup)
```

<a id="sym-803475"></a>

## FDisplayClusterColorGradingGenerator_ICVFXCamera::GenerateDataModel::__anonc0dfbe431702

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/DataModelGenerators/DisplayClusterColorGradingGenerator_RootActor.cpp, строка 1172 · function

```
FDisplayClusterColorGradingGenerator_ICVFXCamera::GenerateDataModel::__anonc0dfbe431702
```

Лямбда AST · строки 1172–1186

```
1171 Захват лямбды — [NamePropertyHandle]
1173 Объявляет — FText Name = FText::GetEmpty();
1175 Если (NamePropertyHandle.IsValid() && NamePropertyHandle->IsValidHandle())
1177   Вызывает NamePropertyHandle->GetValue(Name)
1180 Если (Name.IsEmpty())
1182   Возвращает FAppStyle::Get().GetFontStyle("NormalFontBoldItalic")
1185 Возвращает FAppStyle::Get().GetFontStyle("NormalFontBold")
```

<a id="sym-803476"></a>

## FDisplayClusterColorGradingGenerator_ICVFXCamera::GenerateDataModel::__anonc0dfbe431802

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/DataModelGenerators/DisplayClusterColorGradingGenerator_RootActor.cpp, строка 1188 · function

```
FDisplayClusterColorGradingGenerator_ICVFXCamera::GenerateDataModel::__anonc0dfbe431802(const FText& InText, ETextCommit::Type TextCommitType)
```

Лямбда AST · строки 1188–1194

```
1187 Захват лямбды — [NamePropertyHandle]
1189 Если (NamePropertyHandle.IsValid() && NamePropertyHandle->IsValidHandle())
1191   Вызывает NamePropertyHandle->SetValue(InText)
1192   Вызывает IDisplayClusterColorGrading::Get().GetColorGradingDrawerSingleton().RefreshColorGradingDrawers()
```

<a id="sym-803477"></a>

## FDisplayClusterColorGradingGenerator_ICVFXCamera::GenerateDataModel::__anonc0dfbe431902

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/DataModelGenerators/DisplayClusterColorGradingGenerator_RootActor.cpp, строка 1196 · function

```
FDisplayClusterColorGradingGenerator_ICVFXCamera::GenerateDataModel::__anonc0dfbe431902()
```

Лямбда AST · строки 1196–1210

```
1195 Захват лямбды — [NamePropertyHandle]
1197 Объявляет — FText Name = FText::GetEmpty();
1199 Если (NamePropertyHandle.IsValid() && NamePropertyHandle->IsValidHandle())
1201   Вызывает NamePropertyHandle->GetValue(Name)
1204 Если (Name.IsEmpty())
1206   Возвращает LOCTEXT("UnnamedPerNodeLabel", "Unnamed")
1209 Возвращает Name
```

<a id="sym-803478"></a>

## FDisplayClusterColorGradingGenerator_ICVFXCamera::AddColorGradingGroup

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/DataModelGenerators/DisplayClusterColorGradingGenerator_RootActor.cpp, строка 1241 · function

```
FReply FDisplayClusterColorGradingGenerator_ICVFXCamera::AddColorGradingGroup()
```

AST · строки 1241–1260

```
1243 Перебор — for (const TWeakObjectPtr<UDisplayClusterICVFXCameraComponent>& CameraComponent : CameraComponents)
1245   Если (CameraComponent.IsValid())
1247     Объявляет — FScopedTransaction Transaction(LOCTEXT("AddNodeColorGradingGroupTransaction", "Add Node Group"));
1248     Вызывает CameraComponent->Modify()
1250     Объявляет — FDisplayClusterConfigurationViewport_PerNodeColorGrading NewColorGradingGroup;
1251     Записывает в NewColorGradingGroup.Name значение LOCTEXT("NewNodeColorGradingGroupName", "NewNodeGroup")
1253     Вызывает CameraComponent->CameraSettings.PerNodeColorGrading.Add(NewColorGradingGroup)
1255     Вызывает IDisplayClusterColorGrading::Get().GetColorGradingDrawerSingleton().RefreshColorGradingDrawers()
1259 Возвращает FReply::Handled()
```

<a id="sym-803479"></a>

## FDisplayClusterColorGradingGenerator_ICVFXCamera::DeleteColorGradingGroup

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/DataModelGenerators/DisplayClusterColorGradingGenerator_RootActor.cpp, строка 1262 · function

```
void FDisplayClusterColorGradingGenerator_ICVFXCamera::DeleteColorGradingGroup(int32 GroupIndex)
```

AST · строки 1262–1280

```
1264 Перебор — for (const TWeakObjectPtr<UDisplayClusterICVFXCameraComponent>& CameraComponent : CameraComponents)
1266   Если (CameraComponent.IsValid())
1269     Если (CameraComponent->CameraSettings.PerNodeColorGrading.IsValidIndex(GroupIndex - 1))
1271       Объявляет — FScopedTransaction Transaction(LOCTEXT("DeleteNodeColorGradingGroupTransaction", "Delete Node Group"));
1272       Вызывает CameraComponent->Modify()
1274       Вызывает CameraComponent->CameraSettings.PerNodeColorGrading.RemoveAt(GroupIndex - 1)
1276       Вызывает IDisplayClusterColorGrading::Get().GetColorGradingDrawerSingleton().RefreshColorGradingDrawers()
```

<a id="sym-803480"></a>

## FDisplayClusterColorGradingGenerator_ICVFXCamera::RenameColorGradingGroup

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/DataModelGenerators/DisplayClusterColorGradingGenerator_RootActor.cpp, строка 1282 · function

```
void FDisplayClusterColorGradingGenerator_ICVFXCamera::RenameColorGradingGroup(int32 GroupIndex,const FText & NewName)
```

AST · строки 1282–1300

```
1284 Перебор — for (const TWeakObjectPtr<UDisplayClusterICVFXCameraComponent>& CameraComponent : CameraComponents)
1286   Если (CameraComponent.IsValid())
1289     Если (CameraComponent->CameraSettings.PerNodeColorGrading.IsValidIndex(GroupIndex - 1))
1291       Объявляет — FScopedTransaction Transaction(LOCTEXT("RenameNodeColorGradingGroupTransaction", "Rename Node Group"));
1292       Вызывает CameraComponent->Modify()
1294       Записывает в CameraComponent->CameraSettings.PerNodeColorGrading[GroupIndex - 1].Name значение NewName
1296       Вызывает IDisplayClusterColorGrading::Get().GetColorGradingDrawerSingleton().RefreshColorGradingDrawers()
```

<a id="sym-803481"></a>

## FDisplayClusterColorGradingGenerator_ICVFXCamera::CreateNodeComboBox

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/DataModelGenerators/DisplayClusterColorGradingGenerator_RootActor.cpp, строка 1302 · function

```
TSharedRef<SWidget> FDisplayClusterColorGradingGenerator_ICVFXCamera::CreateNodeComboBox(int32 PerNodeColorGradingIndex) const
```

AST · строки 1302–1329

```
1304 Возвращает SNew(SComboButton) .HasDownArrow(true) .OnGetMenuContent(this, &FDisplayClusterColorGradingGenerator_ICVFXCamera::GetNodeComboBoxMenu, PerNodeColorGradingIndex) .ButtonContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0, 0, 4, 0) .VAlign(VAlign_Center) [ SNew(SImage) .Image(FDisplayClusterColorGradingStyle::Get().GetBrush("ColorGradingDrawer.Nodes")) .ColorAndOpacity(FSlateColor::UseForeground()) ] + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(this, &FDisplayClusterColorGradingGenerator_ICVFXCamera::GetNodeComboBoxText, PerNodeColorGradingIndex) ] ]
```

<a id="sym-803482"></a>

## FDisplayClusterColorGradingGenerator_ICVFXCamera::GetNodeComboBoxText

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/DataModelGenerators/DisplayClusterColorGradingGenerator_RootActor.cpp, строка 1331 · function

```
FText FDisplayClusterColorGradingGenerator_ICVFXCamera::GetNodeComboBoxText(int32 PerNodeColorGradingIndex) const
```

AST · строки 1331–1376

```
1334 Если (CameraComponents.Num() == 1)
1336   Объявляет — TWeakObjectPtr<UDisplayClusterICVFXCameraComponent> CameraComponent = CameraComponents[0];
1337   Если (CameraComponent.IsValid())
1339     Объявляет — int32 NumNodes = 0;
1340     Если (PerNodeColorGradingIndex > INDEX_NONE && PerNodeColorGradingIndex < CameraComponent->CameraSettings.PerNodeColorGrading.Num())
1342       Объявляет — const FDisplayClusterConfigurationViewport_PerNodeColorGrading& PerNodeColorGrading = CameraComponent->CameraSettings.PerNodeColorGrading[PerNodeColorGradingIndex];
1343       Записывает в NumNodes значение PerNodeColorGrading.ApplyPostProcessToObjects.Num()
1345     Иначе
1347       Если (ADisplayClusterRootActor* ParentRootActor = Cast<ADisplayClusterRootActor>(CameraComponent->GetOwner()))
1349         Если (UDisplayClusterConfigurationData* ConfigData = ParentRootActor->GetConfigData())
1351           Если (ConfigData->Cluster)
1355             Перебор — for (const TTuple<FString, TObjectPtr<UDisplayClusterConfigurationClusterNode>>& Node : ConfigData->Cluster->Nodes)
1357               Если (IsValid(Node.Value) && !Node.Key.IsEmpty())
1359                 Операция — ++NumNodes
1367     Возвращает FText::Format(LOCTEXT("PerNodeColorGradingGroup_NumViewports", "{0} {0}|plural(one=Node,other=Nodes)"), FText::AsNumber(NumNodes))
1370 Иначе
1370   Если (CameraComponents.Num() > 1)
1372     Возвращает LOCTEXT("MultipleValuesSelectedLabel", "Multiple Values")
1375 Возвращает FText::GetEmpty()
```

<a id="sym-803483"></a>

## FDisplayClusterColorGradingGenerator_ICVFXCamera::GetNodeComboBoxMenu

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/DataModelGenerators/DisplayClusterColorGradingGenerator_RootActor.cpp, строка 1378 · function

```
TSharedRef<SWidget> FDisplayClusterColorGradingGenerator_ICVFXCamera::GetNodeComboBoxMenu(int32 PerNodeColorGradingIndex) const
```

AST · строки 1378–1467

```
1381 Объявляет — FMenuBuilder MenuBuilder(false, nullptr);
1384 Если (CameraComponents.Num() == 1)
1386   Объявляет — TWeakObjectPtr<UDisplayClusterICVFXCameraComponent> CameraComponent = CameraComponents[0];
1387   Если (CameraComponent.IsValid())
1389     Если (ADisplayClusterRootActor* ParentRootActor = Cast<ADisplayClusterRootActor>(CameraComponent->GetOwner()))
1391       Объявляет — UDisplayClusterConfigurationData* ConfigData = ParentRootActor->GetConfigData();
1392       Если (ConfigData && ConfigData->Cluster)
1396         Объявляет — TArray<FString> NodeNames;
1397         Перебор — for (const TTuple<FString, TObjectPtr<UDisplayClusterConfigurationClusterNode>>& Node : ConfigData->Cluster->Nodes)
1399           Если (IsValid(Node.Value) && !Node.Key.IsEmpty())
1401             Вызывает NodeNames.Add(Node.Key)
1405         Вызывает NodeNames.Sort()
1411         Объявляет — FDisplayClusterConfigurationViewport_PerNodeColorGrading* PerNodeColorGrading = CameraComponent->CameraSettings.PerNodeColorGrading.IsValidIndex(PerNodeColorGradingIndex) ? &CameraComponent->CameraSettings.PerNodeColorGrading[PerNodeColorGradingIndex] : nullptr;
1415         Вызывает MenuBuilder.BeginSection(TEXT("NodeSection"), LOCTEXT("NodeMenuSectionLabel", "Nodes"))
1416         Перебор — for (const FString& NodeName : NodeNames)
1418           Вызывает MenuBuilder.AddMenuEntry(FText::FromString(NodeName), FText::GetEmpty(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([PerNodeColorGrading, NodeName, InCameraComponent=CameraComponent.Get()]() { if (PerNodeColorGrading) { if (PerNodeColorGrading->ApplyPostProcessToObjects.Contains(NodeName)) { FScopedTransaction Transaction(LOCTEXT("RemoveNodeFromColorGradingGroupTransaction", "Remove Node from Group")); InCameraComponent->Modify(); PerNodeColorGrading->ApplyPostProcessToObjects.Remove(NodeName); } else { FScopedTransaction Transaction(LOCTEXT("AddNodeToColorGradingGroupTransaction", "Add Node to Group")); InCameraComponent->Modify(); PerNodeColorGrading->ApplyPostProcessToObjects.Add(NodeName); } } }), FCanExecuteAction::CreateLambda([PerNodeColorGrading] { return PerNodeColorGrading != nullptr; }), FGetActionCheckState::CreateLambda([PerNodeColorGrading, NodeName]() { // If the menu is for the AllNodes group (PerNodeColorGrading is null), all node list items should be checked if (PerNodeColorGrading) { const bool bIsNodeInGroup = PerNodeColorGrading->ApplyPostProcessToObjects.Contains(NodeName); return bIsNodeInGroup ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; } else { return ECheckBoxState::Checked; } }) ), NAME_None, EUserInterfaceActionType::ToggleButton)
1460         Вызывает MenuBuilder.EndSection()
1466 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-803484"></a>

## FDisplayClusterColorGradingGenerator_ICVFXCamera::GetNodeComboBoxMenu::__anonc0dfbe431a02

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/DataModelGenerators/DisplayClusterColorGradingGenerator_RootActor.cpp, строка 1423 · function

```
FDisplayClusterColorGradingGenerator_ICVFXCamera::GetNodeComboBoxMenu::__anonc0dfbe431a02()
```

Лямбда AST · строки 1423–1441

```
1422 Захват лямбды — [PerNodeColorGrading, NodeName, InCameraComponent=CameraComponent.Get()]
1424 Если (PerNodeColorGrading)
1426   Если (PerNodeColorGrading->ApplyPostProcessToObjects.Contains(NodeName))
1428     Объявляет — FScopedTransaction Transaction(LOCTEXT("RemoveNodeFromColorGradingGroupTransaction", "Remove Node from Group"));
1429     Вызывает InCameraComponent->Modify()
1431     Вызывает PerNodeColorGrading->ApplyPostProcessToObjects.Remove(NodeName)
1433   Иначе
1435     Объявляет — FScopedTransaction Transaction(LOCTEXT("AddNodeToColorGradingGroupTransaction", "Add Node to Group"));
1436     Вызывает InCameraComponent->Modify()
1438     Вызывает PerNodeColorGrading->ApplyPostProcessToObjects.Add(NodeName)
```

<a id="sym-803485"></a>

## FDisplayClusterColorGradingGenerator_ICVFXCamera::GetNodeComboBoxMenu::__anonc0dfbe431b02

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/DataModelGenerators/DisplayClusterColorGradingGenerator_RootActor.cpp, строка 1442 · function

```
FDisplayClusterColorGradingGenerator_ICVFXCamera::GetNodeComboBoxMenu::__anonc0dfbe431b02
```

Лямбда AST · строки 1442–1442

```
1442 Захват лямбды — [PerNodeColorGrading]
1442 Возвращает PerNodeColorGrading != nullptr
```

<a id="sym-803486"></a>

## FDisplayClusterColorGradingGenerator_ICVFXCamera::GetNodeComboBoxMenu::__anonc0dfbe431c02

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/DataModelGenerators/DisplayClusterColorGradingGenerator_RootActor.cpp, строка 1444 · function

```
FDisplayClusterColorGradingGenerator_ICVFXCamera::GetNodeComboBoxMenu::__anonc0dfbe431c02()
```

Лямбда AST · строки 1444–1455

```
1443 Захват лямбды — [PerNodeColorGrading, NodeName]
1446 Если (PerNodeColorGrading)
1448   Объявляет — const bool bIsNodeInGroup = PerNodeColorGrading->ApplyPostProcessToObjects.Contains(NodeName);
1449   Возвращает bIsNodeInGroup ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
1451 Иначе
1453   Возвращает ECheckBoxState::Checked
```

<a id="sym-803487"></a>

## FDisplayClusterColorGradingGenerator_ColorGradingRenderingSettings::CreateColorGradingGroup

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/DataModelGenerators/DisplayClusterColorGradingGenerator_RootActor.h, строка 23 · prototype

```
FColorGradingEditorDataModel::FColorGradingGroup FDisplayClusterColorGradingGenerator_ColorGradingRenderingSettings::CreateColorGradingGroup(const TSharedPtr<IPropertyHandle> & GroupPropertyHandle,bool bOverrideResetToDefault=false)
```

[Разбор связанной реализации](symbols-0804.md#sym-803414)

Комментарий исходника

```
Creates a new color grading group structure from the specified group property handle, which finds and connects the appropriate property handles for the color wheels and details view
```

<a id="sym-803488"></a>

## FDisplayClusterColorGradingGenerator_ColorGradingRenderingSettings::CreateColorGradingElement

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/DataModelGenerators/DisplayClusterColorGradingGenerator_RootActor.h, строка 26 · prototype

```
FColorGradingEditorDataModel::FColorGradingElement FDisplayClusterColorGradingGenerator_ColorGradingRenderingSettings::CreateColorGradingElement(const TSharedPtr<IPropertyHandle> & GroupPropertyHandle,FName ElementPropertyName,FText ElementLabel,bool bOverrideResetToDefault=false)
```

[Разбор связанной реализации](symbols-0804.md#sym-803415)

Комментарий исходника

```
Creates a color grading element structure from the specified property handle, whose child properties are expected to be colors with the ColorGradingMode metadata set
```

<a id="sym-803489"></a>

## FDisplayClusterColorGradingGenerator_ColorGradingRenderingSettings::FindPropertyTreeNode

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/DataModelGenerators/DisplayClusterColorGradingGenerator_RootActor.h, строка 29 · prototype

```
TSharedPtr<IDetailTreeNode> FDisplayClusterColorGradingGenerator_ColorGradingRenderingSettings::FindPropertyTreeNode(const TSharedRef<IDetailTreeNode> & Node,const FCachedPropertyPath & PropertyPath)
```

[Разбор связанной реализации](symbols-0804.md#sym-803417)

Комментарий исходника

```
Recursively searches the detail tree hierarchy for a property detail tree node whose name matches the specified name
```

<a id="sym-803490"></a>

## FDisplayClusterColorGradingGenerator_ColorGradingRenderingSettings::FindPropertyHandle

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/DataModelGenerators/DisplayClusterColorGradingGenerator_RootActor.h, строка 32 · prototype

```
TSharedPtr<IPropertyHandle> FDisplayClusterColorGradingGenerator_ColorGradingRenderingSettings::FindPropertyHandle(IPropertyRowGenerator & PropertyRowGenerator,const FCachedPropertyPath & PropertyPath)
```

[Разбор связанной реализации](symbols-0804.md#sym-803418)

Комментарий исходника

```
Finds a property handle in the specified property row generator whose name matches the specified name
```

<a id="sym-803491"></a>

## FDisplayClusterColorGradingGenerator_RootActor::MakeInstance

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/DataModelGenerators/DisplayClusterColorGradingGenerator_RootActor.h, строка 39 · prototype

```
TSharedRef<IColorGradingEditorDataModelGenerator> FDisplayClusterColorGradingGenerator_RootActor::MakeInstance()
```

[Разбор связанной реализации](symbols-0804.md#sym-803421)

<a id="sym-803492"></a>

## FDisplayClusterColorGradingGenerator_RootActor::Initialize

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/DataModelGenerators/DisplayClusterColorGradingGenerator_RootActor.h, строка 42 · prototype

```
void FDisplayClusterColorGradingGenerator_RootActor::Initialize(const TSharedRef<class FColorGradingEditorDataModel> & ColorGradingDataModel,const TSharedRef<IPropertyRowGenerator> & PropertyRowGenerator)
```

[Разбор связанной реализации](symbols-0804.md#sym-803436)

Комментарий исходника

```
~ IDisplayClusterColorGradingDataModelGenerator interface
```

<a id="sym-803493"></a>

## FDisplayClusterColorGradingGenerator_RootActor::Destroy

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/DataModelGenerators/DisplayClusterColorGradingGenerator_RootActor.h, строка 43 · prototype

```
void FDisplayClusterColorGradingGenerator_RootActor::Destroy(const TSharedRef<class FColorGradingEditorDataModel> & ColorGradingDataModel,const TSharedRef<IPropertyRowGenerator> & PropertyRowGenerator)
```

[Разбор связанной реализации](symbols-0804.md#sym-803440)

<a id="sym-803494"></a>

## FDisplayClusterColorGradingGenerator_RootActor::GenerateDataModel

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/DataModelGenerators/DisplayClusterColorGradingGenerator_RootActor.h, строка 44 · prototype

```
void FDisplayClusterColorGradingGenerator_RootActor::GenerateDataModel(IPropertyRowGenerator & PropertyRowGenerator,FColorGradingEditorDataModel & OutColorGradingDataModel)
```

[Разбор связанной реализации](symbols-0804.md#sym-803441)

<a id="sym-803495"></a>

## FDisplayClusterColorGradingGenerator_RootActor::AddColorGradingGroup

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/DataModelGenerators/DisplayClusterColorGradingGenerator_RootActor.h, строка 49 · prototype

```
FReply FDisplayClusterColorGradingGenerator_RootActor::AddColorGradingGroup()
```

[Разбор связанной реализации](symbols-0804.md#sym-803445)

Комментарий исходника

```
OnClick delegate handler for the "+" button that is added to the color grading group toolbar
```

<a id="sym-803496"></a>

## FDisplayClusterColorGradingGenerator_RootActor::DeleteColorGradingGroup

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/DataModelGenerators/DisplayClusterColorGradingGenerator_RootActor.h, строка 52 · prototype

```
void FDisplayClusterColorGradingGenerator_RootActor::DeleteColorGradingGroup(int32 GroupIndex)
```

[Разбор связанной реализации](symbols-0804.md#sym-803446)

Комментарий исходника

```
Raised when a color grading group is being deleted
```

<a id="sym-803497"></a>

## FDisplayClusterColorGradingGenerator_RootActor::RenameColorGradingGroup

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/DataModelGenerators/DisplayClusterColorGradingGenerator_RootActor.h, строка 55 · prototype

```
void FDisplayClusterColorGradingGenerator_RootActor::RenameColorGradingGroup(int32 GroupIndex,const FText & NewName)
```

[Разбор связанной реализации](symbols-0804.md#sym-803447)

Комментарий исходника

```
Raised when a color grading group is being renamed
```

<a id="sym-803498"></a>

## FDisplayClusterColorGradingGenerator_RootActor::CreateViewportComboBox

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/DataModelGenerators/DisplayClusterColorGradingGenerator_RootActor.h, строка 58 · prototype

```
TSharedRef<SWidget> FDisplayClusterColorGradingGenerator_RootActor::CreateViewportComboBox(int32 PerViewportColorGradingIndex) const
```

[Разбор связанной реализации](symbols-0804.md#sym-803448)

Комментарий исходника

```
Creates the combo box used to display which viewports are part of the specified color grading group
```

<a id="sym-803499"></a>

## FDisplayClusterColorGradingGenerator_RootActor::GetViewportComboBoxText

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/DataModelGenerators/DisplayClusterColorGradingGenerator_RootActor.h, строка 61 · prototype

```
FText FDisplayClusterColorGradingGenerator_RootActor::GetViewportComboBoxText(int32 PerViewportColorGradingIndex) const
```

[Разбор связанной реализации](symbols-0804.md#sym-803449)

Комментарий исходника

```
Gets the display text for the viewports list combo box for the PerViewportsGroup at the specified index
```

<a id="sym-803500"></a>

## FDisplayClusterColorGradingGenerator_RootActor::GetViewportComboBoxMenu

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/DataModelGenerators/DisplayClusterColorGradingGenerator_RootActor.h, строка 64 · prototype

```
TSharedRef<SWidget> FDisplayClusterColorGradingGenerator_RootActor::GetViewportComboBoxMenu(int32 PerViewportColorGradingIndex) const
```

[Разбор связанной реализации](symbols-0804.md#sym-803450)

Комментарий исходника

```
Generates a menu widget for the viewports list combo box for the PerViewportsGroup at the specified index
```

<a id="sym-803501"></a>

## FDisplayClusterColorGradingGenerator_ICVFXCamera::MakeInstance

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/DataModelGenerators/DisplayClusterColorGradingGenerator_RootActor.h, строка 75 · prototype

```
TSharedRef<IColorGradingEditorDataModelGenerator> FDisplayClusterColorGradingGenerator_ICVFXCamera::MakeInstance()
```

[Разбор связанной реализации](symbols-0804.md#sym-803454)

<a id="sym-803502"></a>

## FDisplayClusterColorGradingGenerator_ICVFXCamera::Initialize

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/DataModelGenerators/DisplayClusterColorGradingGenerator_RootActor.h, строка 78 · prototype

```
void FDisplayClusterColorGradingGenerator_ICVFXCamera::Initialize(const TSharedRef<class FColorGradingEditorDataModel> & InColorGradingDataModel,const TSharedRef<IPropertyRowGenerator> & InPropertyRowGenerator)
```

[Разбор связанной реализации](symbols-0804.md#sym-803469)

Комментарий исходника

```
~ IDisplayClusterColorGradingDataModelGenerator interface
```

<a id="sym-803503"></a>

## FDisplayClusterColorGradingGenerator_ICVFXCamera::Destroy

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/DataModelGenerators/DisplayClusterColorGradingGenerator_RootActor.h, строка 79 · prototype

```
void FDisplayClusterColorGradingGenerator_ICVFXCamera::Destroy(const TSharedRef<class FColorGradingEditorDataModel> & InColorGradingDataModel,const TSharedRef<IPropertyRowGenerator> & InPropertyRowGenerator)
```

[Разбор связанной реализации](symbols-0804.md#sym-803473)

<a id="sym-803504"></a>

## FDisplayClusterColorGradingGenerator_ICVFXCamera::GenerateDataModel

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/DataModelGenerators/DisplayClusterColorGradingGenerator_RootActor.h, строка 80 · prototype

```
void FDisplayClusterColorGradingGenerator_ICVFXCamera::GenerateDataModel(IPropertyRowGenerator & PropertyRowGenerator,FColorGradingEditorDataModel & OutColorGradingDataModel)
```

[Разбор связанной реализации](symbols-0804.md#sym-803474)

<a id="sym-803505"></a>

## FDisplayClusterColorGradingGenerator_ICVFXCamera::AddColorGradingGroup

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/DataModelGenerators/DisplayClusterColorGradingGenerator_RootActor.h, строка 85 · prototype

```
FReply FDisplayClusterColorGradingGenerator_ICVFXCamera::AddColorGradingGroup()
```

[Разбор связанной реализации](symbols-0804.md#sym-803478)

Комментарий исходника

```
OnClick delegate handler for the "+" button that is added to the color grading group toolbar
```

<a id="sym-803506"></a>

## FDisplayClusterColorGradingGenerator_ICVFXCamera::DeleteColorGradingGroup

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/DataModelGenerators/DisplayClusterColorGradingGenerator_RootActor.h, строка 88 · prototype

```
void FDisplayClusterColorGradingGenerator_ICVFXCamera::DeleteColorGradingGroup(int32 GroupIndex)
```

[Разбор связанной реализации](symbols-0804.md#sym-803479)

Комментарий исходника

```
Raised when a color grading group is being deleted
```

<a id="sym-803507"></a>

## FDisplayClusterColorGradingGenerator_ICVFXCamera::RenameColorGradingGroup

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/DataModelGenerators/DisplayClusterColorGradingGenerator_RootActor.h, строка 91 · prototype

```
void FDisplayClusterColorGradingGenerator_ICVFXCamera::RenameColorGradingGroup(int32 GroupIndex,const FText & NewName)
```

[Разбор связанной реализации](symbols-0804.md#sym-803480)

Комментарий исходника

```
Raised when a color grading group is being renamed
```

<a id="sym-803508"></a>

## FDisplayClusterColorGradingGenerator_ICVFXCamera::CreateNodeComboBox

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/DataModelGenerators/DisplayClusterColorGradingGenerator_RootActor.h, строка 94 · prototype

```
TSharedRef<SWidget> FDisplayClusterColorGradingGenerator_ICVFXCamera::CreateNodeComboBox(int32 PerNodeColorGradingIndex) const
```

[Разбор связанной реализации](symbols-0804.md#sym-803481)

Комментарий исходника

```
Creates the combo box used to display which nodes are part of the specified color grading group
```

<a id="sym-803509"></a>

## FDisplayClusterColorGradingGenerator_ICVFXCamera::GetNodeComboBoxText

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/DataModelGenerators/DisplayClusterColorGradingGenerator_RootActor.h, строка 97 · prototype

```
FText FDisplayClusterColorGradingGenerator_ICVFXCamera::GetNodeComboBoxText(int32 PerNodeColorGradingIndex) const
```

[Разбор связанной реализации](symbols-0804.md#sym-803482)

Комментарий исходника

```
Gets the display text for the nodes list combo box from the specified PerNodesGroup property handle
```

<a id="sym-803510"></a>

## FDisplayClusterColorGradingGenerator_ICVFXCamera::GetNodeComboBoxMenu

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/DataModelGenerators/DisplayClusterColorGradingGenerator_RootActor.h, строка 100 · prototype

```
TSharedRef<SWidget> FDisplayClusterColorGradingGenerator_ICVFXCamera::GetNodeComboBoxMenu(int32 PerNodeColorGradingIndex) const
```

[Разбор связанной реализации](symbols-0804.md#sym-803483)

Комментарий исходника

```
Generates a menu widget for the nodes list combo box for the PerNodesGroup at the specified index
```

<a id="sym-803511"></a>

## FDisplayClusterColorGradingCommands::RegisterCommands

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/DisplayClusterColorGradingCommands.cpp, строка 7 · function

```
void FDisplayClusterColorGradingCommands::RegisterCommands()
```

AST · строки 7–10

```
9 Вызывает UI_COMMAND(OpenColorGradingDrawer, "Open Color Grading Drawer", "Opens the color grading drawer from the status bar", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::SpaceBar))
```

<a id="sym-803512"></a>

## FDisplayClusterColorGradingCommands::FDisplayClusterColorGradingCommands

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/DisplayClusterColorGradingCommands.h, строка 15 · function

```
FDisplayClusterColorGradingCommands::FDisplayClusterColorGradingCommands()
```

AST · строки 15–18

```
16 Инициализирует — : TCommands<FDisplayClusterColorGradingCommands>(TEXT("DisplayClusterColorGrading"), NSLOCTEXT("Contexts", "DisplayClusterColorGrading", "Display Cluster Color Grading"), NAME_None, FDisplayClusterColorGradingStyle::Get().GetStyleSetName())
18 Пустое тело функции.
```

<a id="sym-803513"></a>

## FDisplayClusterColorGradingCommands::RegisterCommands

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/DisplayClusterColorGradingCommands.h, строка 20 · prototype

```
void FDisplayClusterColorGradingCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0804.md#sym-803511)

<a id="sym-803514"></a>

## FDisplayClusterColorGradingModule::StartupModule

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/DisplayClusterColorGradingModule.cpp, строка 19 · function

```
void FDisplayClusterColorGradingModule::StartupModule()
```

AST · строки 19–35

```
21 Записывает в ColorGradingDrawerSingleton значение MakeUnique<FDisplayClusterColorGradingDrawerSingleton>()
23 Вызывает FColorGradingEditorDataModel::RegisterColorGradingDataModelGenerator<ADisplayClusterRootActor>( FGetDetailsDataModelGenerator::CreateStatic(&FDisplayClusterColorGradingGenerator_RootActor::MakeInstance))
26 Вызывает FColorGradingEditorDataModel::RegisterColorGradingDataModelGenerator<UDisplayClusterICVFXCameraComponent>( FGetDetailsDataModelGenerator::CreateStatic(&FDisplayClusterColorGradingGenerator_ICVFXCamera::MakeInstance))
29 Вызывает FColorGradingMixerObjectFilterRegistry::RegisterActorClassToPlace(ADisplayClusterRootActor::StaticClass())
31 Вызывает FColorGradingMixerObjectFilterRegistry::RegisterObjectClassToFilter(ADisplayClusterRootActor::StaticClass())
32 Вызывает FColorGradingMixerObjectFilterRegistry::RegisterObjectClassToFilter(UDisplayClusterICVFXCameraComponent::StaticClass())
34 Вызывает FDisplayClusterColorGradingCommands::Register()
```

<a id="sym-803515"></a>

## FDisplayClusterColorGradingModule::ShutdownModule

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/DisplayClusterColorGradingModule.cpp, строка 37 · function

```
void FDisplayClusterColorGradingModule::ShutdownModule()
```

Передаёт управление ColorGradingDrawerSingleton.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 37–40

```
39 Вызывает ColorGradingDrawerSingleton.Reset()
```

<a id="sym-803516"></a>

## FDisplayClusterColorGradingModule::GetColorGradingDrawerSingleton

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/DisplayClusterColorGradingModule.cpp, строка 42 · function

```
IDisplayClusterColorGradingDrawerSingleton & FDisplayClusterColorGradingModule::GetColorGradingDrawerSingleton() const
```

Границы Ctags · строки 42–45

```
44 Возвращает *ColorGradingDrawerSingleton.Get()
```

<a id="sym-803517"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/DisplayClusterColorGradingModule.cpp, строка 47 · prototype

```
IMPLEMENT_MODULE(FDisplayClusterColorGradingModule,DisplayClusterColorGrading)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-803518"></a>

## FDisplayClusterColorGradingModule::StartupModule

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/DisplayClusterColorGradingModule.h, строка 16 · prototype

```
void FDisplayClusterColorGradingModule::StartupModule()
```

[Разбор связанной реализации](symbols-0804.md#sym-803514)

Комментарий исходника

```
~ IModuleInterface interface
```

<a id="sym-803519"></a>

## FDisplayClusterColorGradingModule::ShutdownModule

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/DisplayClusterColorGradingModule.h, строка 17 · prototype

```
void FDisplayClusterColorGradingModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0804.md#sym-803515)

<a id="sym-803520"></a>

## FDisplayClusterColorGradingModule::GetColorGradingDrawerSingleton

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/DisplayClusterColorGradingModule.h, строка 21 · prototype

```
IDisplayClusterColorGradingDrawerSingleton & FDisplayClusterColorGradingModule::GetColorGradingDrawerSingleton() const
```

[Разбор связанной реализации](symbols-0804.md#sym-803516)

Комментарий исходника

```
~ IDisplayClusterColorGrading interface
```

<a id="sym-803521"></a>

## FDisplayClusterColorGradingStyle::FDisplayClusterColorGradingStyle

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/DisplayClusterColorGradingStyle.h, строка 18 · function

```
FDisplayClusterColorGradingStyle::FDisplayClusterColorGradingStyle()
```

AST · строки 18–34

```
19 Инициализирует — : FSlateStyleSet("DisplayClusterColorGradingStyle")
21 Объявляет — const FVector2D Icon16x16(16.0f, 16.0f);
23 Вызывает SetParentStyleName(FAppStyle::GetAppStyleSetName())
26 Вызывает SetContentRoot(FPaths::EnginePluginsDir() / TEXT("Runtime/nDisplay/Content/Icons/"))
27 Вызывает SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Editor/Slate"))
29 Вызывает Set("ColorGradingDrawer.Icon", new IMAGE_BRUSH_SVG("OperatorPanel/Colors", Icon16x16))
30 Вызывает Set("ColorGradingDrawer.Viewports", new CORE_IMAGE_BRUSH_SVG("Starship/Common/Viewports", Icon16x16))
31 Вызывает Set("ColorGradingDrawer.Nodes", new IMAGE_BRUSH_SVG("Cluster/ClusterNode", Icon16x16))
33 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-803522"></a>

## FDisplayClusterColorGradingStyle::~FDisplayClusterColorGradingStyle

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/DisplayClusterColorGradingStyle.h, строка 36 · function

```
FDisplayClusterColorGradingStyle::~FDisplayClusterColorGradingStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 36–39

```
38 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-803523"></a>

## FDisplayClusterColorGradingStyle::Get

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/DisplayClusterColorGradingStyle.h, строка 41 · function

```
FDisplayClusterColorGradingStyle & FDisplayClusterColorGradingStyle::Get()
```

Границы Ctags · строки 41–45

```
43 Объявляет — static FDisplayClusterColorGradingStyle Inst;
44 Возвращает Inst
```

<a id="sym-803524"></a>

## FDisplayClusterColorGradingDrawerSingleton::FDisplayClusterColorGradingDrawerSingleton

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/Drawer/DisplayClusterColorGradingDrawerSingleton.cpp, строка 34 · function

```
FDisplayClusterColorGradingDrawerSingleton::FDisplayClusterColorGradingDrawerSingleton()
```

AST · строки 34–48

```
36 Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner(ColorGradingDrawerTab, FOnSpawnTab::CreateRaw(this, &FDisplayClusterColorGradingDrawerSingleton::SpawnColorGradingDrawerTab)) .SetIcon(FSlateIcon(FDisplayClusterColorGradingStyle::Get().GetStyleSetName(), "ColorGradingDrawer.Icon")) .SetDisplayName(LOCTEXT("ColorGradingDarwerTab_DisplayName", "Color Grading")) .SetTooltipText(LOCTEXT("ColorGradingDarwerTab_Tooltip", "Color grading controls for in-camera VFX")) .SetMenuType(ETabSpawnerMenuType::Hidden)
42 Вызывает IDisplayClusterOperator::Get().OnRegisterLayoutExtensions().AddRaw(this, &FDisplayClusterColorGradingDrawerSingleton::ExtendOperatorTabLayout)
43 Вызывает IDisplayClusterOperator::Get().OnRegisterStatusBarExtensions().AddRaw(this, &FDisplayClusterColorGradingDrawerSingleton::ExtendOperatorStatusBar)
44 Вызывает IDisplayClusterOperator::Get().OnAppendOperatorPanelCommands().AddRaw(this, &FDisplayClusterColorGradingDrawerSingleton::AppendOperatorPanelCommands)
46 Вызывает IDisplayClusterOperator::Get().GetOperatorViewModel()->OnActiveRootActorChanged().AddRaw(this, &FDisplayClusterColorGradingDrawerSingleton::OnActiveRootActorChanged)
47 Вызывает IDisplayClusterOperator::Get().GetOperatorViewModel()->OnDetailObjectsChanged().AddRaw(this, &FDisplayClusterColorGradingDrawerSingleton::OnDetailObjectsChanged)
```

<a id="sym-803525"></a>

## FDisplayClusterColorGradingDrawerSingleton::~FDisplayClusterColorGradingDrawerSingleton

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/Drawer/DisplayClusterColorGradingDrawerSingleton.cpp, строка 50 · function

```
FDisplayClusterColorGradingDrawerSingleton::~FDisplayClusterColorGradingDrawerSingleton()
```

AST · строки 50–62

```
52 Вызывает IDisplayClusterOperator::Get().OnRegisterLayoutExtensions().RemoveAll(this)
53 Вызывает IDisplayClusterOperator::Get().OnRegisterStatusBarExtensions().RemoveAll(this)
54 Вызывает IDisplayClusterOperator::Get().OnAppendOperatorPanelCommands().RemoveAll(this)
55 Вызывает IDisplayClusterOperator::Get().GetOperatorViewModel()->OnActiveRootActorChanged().RemoveAll(this)
56 Вызывает IDisplayClusterOperator::Get().GetOperatorViewModel()->OnDetailObjectsChanged().RemoveAll(this)
58 Если (FSlateApplication::IsInitialized())
60   Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner(ColorGradingDrawerTab)
```

<a id="sym-803526"></a>

## FDisplayClusterColorGradingDrawerSingleton::DockColorGradingDrawer

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/Drawer/DisplayClusterColorGradingDrawerSingleton.cpp, строка 64 · function

```
void FDisplayClusterColorGradingDrawerSingleton::DockColorGradingDrawer()
```

AST · строки 64–78

```
66 Если (TSharedPtr<FTabManager> OperatorPanelTabManager = IDisplayClusterOperator::Get().GetOperatorViewModel()->GetTabManager())
68   Если (TSharedPtr<SDockTab> ExistingTab = OperatorPanelTabManager->FindExistingLiveTab(ColorGradingDrawerTab))
70     Вызывает IDisplayClusterOperator::Get().ForceDismissDrawers()
71     Вызывает ExistingTab->ActivateInParent(ETabActivationCause::SetDirectly)
73   Иначе
75     Вызывает OperatorPanelTabManager->TryInvokeTab(ColorGradingDrawerTab)
```

<a id="sym-803527"></a>

## FDisplayClusterColorGradingDrawerSingleton::RefreshColorGradingDrawers

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/Drawer/DisplayClusterColorGradingDrawerSingleton.cpp, строка 80 · function

```
void FDisplayClusterColorGradingDrawerSingleton::RefreshColorGradingDrawers()
```

AST · строки 80–103

```
82 Если (ColorGradingDrawer.IsValid())
84   Вызывает ColorGradingDrawer.Pin()->Refresh()
87 Если (TSharedPtr<FTabManager> OperatorPanelTabManager = IDisplayClusterOperator::Get().GetOperatorViewModel()->GetTabManager())
89   Если (TSharedPtr<SDockTab> ExistingTab = OperatorPanelTabManager->FindExistingLiveTab(ColorGradingDrawerTab))
91     Объявляет — TSharedRef<SDisplayClusterColorGradingDrawer> DockedDrawer = StaticCastSharedRef<SDisplayClusterColorGradingDrawer>(ExistingTab->GetContent());
92     Вызывает DockedDrawer->Refresh()
97 Объявляет — FLevelEditorModule& LevelEditor = FModuleManager::Get().LoadModuleChecked<FLevelEditorModule>("LevelEditor");
98 Если (TSharedPtr<SDockTab> ExistingTab = LevelEditor.GetLevelEditorTabManager()->FindExistingLiveTab(IColorGradingEditor::Get().GetColorGradingTabSpawnerId()))
100   Объявляет — TSharedRef<SColorGradingPanel> ColorGradingPanel = StaticCastSharedRef<SColorGradingPanel>(ExistingTab->GetContent());
101   Вызывает ColorGradingPanel->Refresh()
```

<a id="sym-803528"></a>

## FDisplayClusterColorGradingDrawerSingleton::CreateDrawerContent

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/Drawer/DisplayClusterColorGradingDrawerSingleton.cpp, строка 105 · function

```
TSharedRef<SWidget> FDisplayClusterColorGradingDrawerSingleton::CreateDrawerContent(bool bIsInDrawer,bool bCopyStateFromActiveDrawer)
```

AST · строки 105–140

```
107 Если (bIsInDrawer)
109   Объявляет — TSharedPtr<SDisplayClusterColorGradingDrawer> Drawer = ColorGradingDrawer.IsValid() ? ColorGradingDrawer.Pin() : nullptr;
111   Если (!Drawer.IsValid())
113     Записывает в Drawer значение SNew(SDisplayClusterColorGradingDrawer, true)
114     Записывает в ColorGradingDrawer значение Drawer
117   Если (PreviousColorGradingPanelState.IsSet())
119     Вызывает ColorGradingDrawer.Pin()->SetColorGradingPanelState(PreviousColorGradingPanelState.GetValue())
120     Вызывает PreviousColorGradingPanelState.Reset()
122   Иначе
124     Вызывает ColorGradingDrawer.Pin()->SelectOperatorRootActor()
127   Возвращает Drawer.ToSharedRef()
129 Иначе
131   Объявляет — TSharedRef<SDisplayClusterColorGradingDrawer> NewDrawer = SNew(SDisplayClusterColorGradingDrawer, false);
133   Если (bCopyStateFromActiveDrawer && ColorGradingDrawer.IsValid())
135     Вызывает NewDrawer->SetColorGradingPanelState(ColorGradingDrawer.Pin()->GetColorGradingPanelState())
138   Возвращает NewDrawer
```

<a id="sym-803529"></a>

## FDisplayClusterColorGradingDrawerSingleton::SpawnColorGradingDrawerTab

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/Drawer/DisplayClusterColorGradingDrawerSingleton.cpp, строка 142 · function

```
TSharedRef<SDockTab> FDisplayClusterColorGradingDrawerSingleton::SpawnColorGradingDrawerTab(const FSpawnTabArgs & SpawnTabArgs)
```

AST · строки 142–150

```
144 Объявляет — const TSharedRef<SDockTab> MajorTab = SNew(SDockTab) .TabRole(ETabRole::NomadTab);
147 Вызывает MajorTab->SetContent(CreateDrawerContent(false, true))
149 Возвращает MajorTab
```

<a id="sym-803530"></a>

## FDisplayClusterColorGradingDrawerSingleton::ExtendOperatorTabLayout

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/Drawer/DisplayClusterColorGradingDrawerSingleton.cpp, строка 152 · function

```
void FDisplayClusterColorGradingDrawerSingleton::ExtendOperatorTabLayout(FLayoutExtender & InExtender)
```

AST · строки 152–156

```
154 Объявляет — FTabManager::FTab NewTab(FTabId(ColorGradingDrawerTab, ETabIdFlags::SaveLayout), ETabState::ClosedTab);
155 Вызывает InExtender.ExtendStack(IDisplayClusterOperator::Get().GetAuxilliaryOperatorExtensionId(), ELayoutExtensionPosition::After, NewTab)
```

<a id="sym-803531"></a>

## FDisplayClusterColorGradingDrawerSingleton::ExtendOperatorStatusBar

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/Drawer/DisplayClusterColorGradingDrawerSingleton.cpp, строка 158 · function

```
void FDisplayClusterColorGradingDrawerSingleton::ExtendOperatorStatusBar(FDisplayClusterOperatorStatusBarExtender & StatusBarExtender)
```

AST · строки 158–168

```
160 Объявляет — FWidgetDrawerConfig ColorGradingDrawerConfig(ColorGradingDrawerId);
162 Вызывает ColorGradingDrawerConfig.GetDrawerContentDelegate.BindRaw(this, &FDisplayClusterColorGradingDrawerSingleton::CreateDrawerContent, true, false)
163 Вызывает ColorGradingDrawerConfig.OnDrawerDismissedDelegate.BindRaw(this, &FDisplayClusterColorGradingDrawerSingleton::SaveDrawerState)
164 Записывает в ColorGradingDrawerConfig.ButtonText значение LOCTEXT("ColorGradingDrawer_ButtonText", "Color Grading")
165 Записывает в ColorGradingDrawerConfig.Icon значение FDisplayClusterColorGradingStyle::Get().GetBrush("ColorGradingDrawer.Icon")
167 Вызывает StatusBarExtender.AddWidgetDrawer(ColorGradingDrawerConfig)
```

<a id="sym-803532"></a>

## FDisplayClusterColorGradingDrawerSingleton::AppendOperatorPanelCommands

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/Drawer/DisplayClusterColorGradingDrawerSingleton.cpp, строка 170 · function

```
void FDisplayClusterColorGradingDrawerSingleton::AppendOperatorPanelCommands(TSharedRef<FUICommandList> OperatorPanelCommandList)
```

AST · строки 170–176

```
172 Вызывает OperatorPanelCommandList->MapAction( FDisplayClusterColorGradingCommands::Get().OpenColorGradingDrawer, FExecuteAction::CreateRaw(this, &FDisplayClusterColorGradingDrawerSingleton::OpenColorGradingDrawer) )
```

<a id="sym-803533"></a>

## FDisplayClusterColorGradingDrawerSingleton::OpenColorGradingDrawer

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/Drawer/DisplayClusterColorGradingDrawerSingleton.cpp, строка 178 · function

```
void FDisplayClusterColorGradingDrawerSingleton::OpenColorGradingDrawer()
```

AST · строки 178–181

```
180 Вызывает IDisplayClusterOperator::Get().ToggleDrawer(ColorGradingDrawerId)
```

<a id="sym-803534"></a>

## FDisplayClusterColorGradingDrawerSingleton::SaveDrawerState

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/Drawer/DisplayClusterColorGradingDrawerSingleton.cpp, строка 183 · function

```
void FDisplayClusterColorGradingDrawerSingleton::SaveDrawerState(const TSharedPtr<SWidget> & DrawerContent)
```

AST · строки 183–193

```
185 Если (ColorGradingDrawer.IsValid())
187   Записывает в PreviousColorGradingPanelState значение ColorGradingDrawer.Pin()->GetColorGradingPanelState()
189 Иначе
191   Вызывает PreviousColorGradingPanelState.Reset()
```

<a id="sym-803535"></a>

## FDisplayClusterColorGradingDrawerSingleton::OnActiveRootActorChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/Drawer/DisplayClusterColorGradingDrawerSingleton.cpp, строка 195 · function

```
void FDisplayClusterColorGradingDrawerSingleton::OnActiveRootActorChanged(ADisplayClusterRootActor * NewRootActor)
```

Передаёт управление PreviousColorGradingPanelState.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 195–199

```
198 Вызывает PreviousColorGradingPanelState.Reset()
```

<a id="sym-803536"></a>

## FDisplayClusterColorGradingDrawerSingleton::OnDetailObjectsChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/Drawer/DisplayClusterColorGradingDrawerSingleton.cpp, строка 201 · function

```
void FDisplayClusterColorGradingDrawerSingleton::OnDetailObjectsChanged(const TArray<UObject * > & NewObjects)
```

Передаёт управление PreviousColorGradingPanelState.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 201–205

```
204 Вызывает PreviousColorGradingPanelState.Reset()
```

<a id="sym-803537"></a>

## FDisplayClusterColorGradingDrawerSingleton::FDisplayClusterColorGradingDrawerSingleton

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/Drawer/DisplayClusterColorGradingDrawerSingleton.h, строка 27 · prototype

```
FDisplayClusterColorGradingDrawerSingleton::FDisplayClusterColorGradingDrawerSingleton()
```

[Разбор связанной реализации](symbols-0804.md#sym-803524)

<a id="sym-803538"></a>

## FDisplayClusterColorGradingDrawerSingleton::~FDisplayClusterColorGradingDrawerSingleton

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/Drawer/DisplayClusterColorGradingDrawerSingleton.h, строка 28 · prototype

```
FDisplayClusterColorGradingDrawerSingleton::~FDisplayClusterColorGradingDrawerSingleton()
```

[Разбор связанной реализации](symbols-0804.md#sym-803525)

<a id="sym-803539"></a>

## FDisplayClusterColorGradingDrawerSingleton::DockColorGradingDrawer

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/Drawer/DisplayClusterColorGradingDrawerSingleton.h, строка 31 · prototype

```
void FDisplayClusterColorGradingDrawerSingleton::DockColorGradingDrawer()
```

[Разбор связанной реализации](symbols-0804.md#sym-803526)

Комментарий исходника

```
Docks the color grading drawer in the nDisplay operator window
```

<a id="sym-803540"></a>

## FDisplayClusterColorGradingDrawerSingleton::RefreshColorGradingDrawers

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/Drawer/DisplayClusterColorGradingDrawerSingleton.h, строка 34 · prototype

```
void FDisplayClusterColorGradingDrawerSingleton::RefreshColorGradingDrawers()
```

[Разбор связанной реализации](symbols-0804.md#sym-803527)

Комментарий исходника

```
Refreshes the UI of any open color grading drawers
```

<a id="sym-803541"></a>

## FDisplayClusterColorGradingDrawerSingleton::CreateDrawerContent

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/Drawer/DisplayClusterColorGradingDrawerSingleton.h, строка 38 · prototype

```
TSharedRef<SWidget> FDisplayClusterColorGradingDrawerSingleton::CreateDrawerContent(bool bIsInDrawer,bool bCopyStateFromActiveDrawer)
```

[Разбор связанной реализации](symbols-0804.md#sym-803528)

Комментарий исходника

```
Creates a new drawer widget to place in a drawer or in a tab
```

<a id="sym-803542"></a>

## FDisplayClusterColorGradingDrawerSingleton::SpawnColorGradingDrawerTab

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/Drawer/DisplayClusterColorGradingDrawerSingleton.h, строка 41 · prototype

```
TSharedRef<SDockTab> FDisplayClusterColorGradingDrawerSingleton::SpawnColorGradingDrawerTab(const FSpawnTabArgs & SpawnTabArgs)
```

[Разбор связанной реализации](symbols-0804.md#sym-803529)

Комментарий исходника

```
Tab spawn delegate handler used to create the drawer tab when the drawer is docked in the operator panel
```

<a id="sym-803543"></a>

## FDisplayClusterColorGradingDrawerSingleton::ExtendOperatorTabLayout

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/Drawer/DisplayClusterColorGradingDrawerSingleton.h, строка 44 · prototype

```
void FDisplayClusterColorGradingDrawerSingleton::ExtendOperatorTabLayout(FLayoutExtender & InExtender)
```

[Разбор связанной реализации](symbols-0804.md#sym-803530)

Комментарий исходника

```
Tab extender delegate callback that registers the tab spawner with the operator panel's tab manager
```

<a id="sym-803544"></a>

## FDisplayClusterColorGradingDrawerSingleton::ExtendOperatorStatusBar

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/Drawer/DisplayClusterColorGradingDrawerSingleton.h, строка 47 · prototype

```
void FDisplayClusterColorGradingDrawerSingleton::ExtendOperatorStatusBar(FDisplayClusterOperatorStatusBarExtender & StatusBarExtender)
```

[Разбор связанной реализации](symbols-0804.md#sym-803531)

Комментарий исходника

```
Status bar extender delegate callback that registers the drawer spawner with the operator panel's status bar
```

<a id="sym-803545"></a>

## FDisplayClusterColorGradingDrawerSingleton::AppendOperatorPanelCommands

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/Drawer/DisplayClusterColorGradingDrawerSingleton.h, строка 50 · prototype

```
void FDisplayClusterColorGradingDrawerSingleton::AppendOperatorPanelCommands(TSharedRef<FUICommandList> OperatorPanelCommandList)
```

[Разбор связанной реализации](symbols-0804.md#sym-803532)

Комментарий исходника

```
Delegate callback that appends the operator panel command list to add color grading drawer commands
```

<a id="sym-803546"></a>

## FDisplayClusterColorGradingDrawerSingleton::OpenColorGradingDrawer

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/Drawer/DisplayClusterColorGradingDrawerSingleton.h, строка 53 · prototype

```
void FDisplayClusterColorGradingDrawerSingleton::OpenColorGradingDrawer()
```

[Разбор связанной реализации](symbols-0804.md#sym-803533)

Комментарий исходника

```
Opens the color grading drawer
```

<a id="sym-803547"></a>

## FDisplayClusterColorGradingDrawerSingleton::SaveDrawerState

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/Drawer/DisplayClusterColorGradingDrawerSingleton.h, строка 56 · prototype

```
void FDisplayClusterColorGradingDrawerSingleton::SaveDrawerState(const TSharedPtr<SWidget> & DrawerContent)
```

[Разбор связанной реализации](symbols-0804.md#sym-803534)

Комментарий исходника

```
Delegate callback when the drawer is closed to save the drawer state
```

<a id="sym-803548"></a>

## FDisplayClusterColorGradingDrawerSingleton::OnActiveRootActorChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/Drawer/DisplayClusterColorGradingDrawerSingleton.h, строка 59 · prototype

```
void FDisplayClusterColorGradingDrawerSingleton::OnActiveRootActorChanged(ADisplayClusterRootActor * NewRootActor)
```

[Разбор связанной реализации](symbols-0804.md#sym-803535)

Комментарий исходника

```
Delegate callback that is raised when the active root actor of the operator panel has changed
```

<a id="sym-803549"></a>

## FDisplayClusterColorGradingDrawerSingleton::OnDetailObjectsChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/Drawer/DisplayClusterColorGradingDrawerSingleton.h, строка 62 · prototype

```
void FDisplayClusterColorGradingDrawerSingleton::OnDetailObjectsChanged(const TArray<UObject * > & NewObjects)
```

[Разбор связанной реализации](symbols-0804.md#sym-803536)

Комментарий исходника

```
Delegate callback that is raised when the list of objects displayed in the operator panel's details panel has changed
```

<a id="sym-803550"></a>

## SDisplayClusterColorGradingDrawer::~SDisplayClusterColorGradingDrawer

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/Drawer/SDisplayClusterColorGradingDrawer.cpp, строка 41 · function

```
SDisplayClusterColorGradingDrawer::~SDisplayClusterColorGradingDrawer()
```

AST · строки 41–46

```
43 Записывает в OperatorViewModel значение IDisplayClusterOperator::Get().GetOperatorViewModel()
44 Вызывает OperatorViewModel->OnActiveRootActorChanged().RemoveAll(this)
45 Вызывает OperatorViewModel->OnDetailObjectsChanged().RemoveAll(this)
```

<a id="sym-803551"></a>

## SDisplayClusterColorGradingDrawer::Construct

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/Drawer/SDisplayClusterColorGradingDrawer.cpp, строка 48 · function

```
void SDisplayClusterColorGradingDrawer::Construct(const FArguments & InArgs,bool bInIsInDrawer)
```

AST · строки 48–76

```
50 Записывает в bIsInDrawer значение bInIsInDrawer
51 Записывает в OperatorViewModel значение IDisplayClusterOperator::Get().GetOperatorViewModel()
52 Вызывает OperatorViewModel->OnActiveRootActorChanged().AddSP(this, &SDisplayClusterColorGradingDrawer::OnActiveRootActorChanged)
54 Объявляет — TSharedRef<SVerticalBox> ColorGradingObjectListBox = SNew(SVerticalBox);
56 Объявляет — TSharedPtr<SWidget> SharedThis = AsShared();
58 Операция — ChildSlot [ SAssignNew(MainPanel, SColorGradingPanel) .SelectionInterface(MakeShared<FDisplayClusterObjectMixerSelectionInterface>()) .OverrideWorld(this, &SDisplayClusterColorGradingDrawer::GetOperatorWorld) .IsInDrawer(bInIsInDrawer) .OnDocked_Lambda([]() { IDisplayClusterColorGrading::Get().GetColorGradingDrawerSingleton().DockColorGradingDrawer(); }) .ActorFilter([SharedThis, this](const AActor* Actor) -> bool { if (SharedThis.IsValid() && OperatorViewModel.IsValid() && Actor && Actor->IsA<ADisplayClusterRootActor>()) { return Actor == OperatorViewModel->GetRootActor(); } return true; }) ]
```

<a id="sym-803552"></a>

## SDisplayClusterColorGradingDrawer::Construct::__anonb86bcaf80102

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/Drawer/SDisplayClusterColorGradingDrawer.cpp, строка 64 · function

```
SDisplayClusterColorGradingDrawer::Construct::__anonb86bcaf80102()
```

Лямбда AST · строки 64–66

```
64 Захват лямбды — []
65 Вызывает IDisplayClusterColorGrading::Get().GetColorGradingDrawerSingleton().DockColorGradingDrawer()
```

<a id="sym-803553"></a>

## SDisplayClusterColorGradingDrawer::Construct::__anonb86bcaf80202

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/Drawer/SDisplayClusterColorGradingDrawer.cpp, строка 67 · function

```
bool SDisplayClusterColorGradingDrawer::Construct::__anonb86bcaf80202(const AActor* Actor)
```

Лямбда AST · строки 67–74

```
67 Захват лямбды — [SharedThis, this]
68 Если (SharedThis.IsValid() && OperatorViewModel.IsValid() && Actor && Actor->IsA<ADisplayClusterRootActor>())
70   Возвращает Actor == OperatorViewModel->GetRootActor()
73 Возвращает true
```

<a id="sym-803554"></a>

## SDisplayClusterColorGradingDrawer::Refresh

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/Drawer/SDisplayClusterColorGradingDrawer.cpp, строка 78 · function

```
void SDisplayClusterColorGradingDrawer::Refresh()
```

AST · строки 78–88

```
80 Объявляет — FColorGradingPanelState PanelState = GetColorGradingPanelState();
82 Если (MainPanel.IsValid())
84   Вызывает MainPanel->Refresh()
87 Вызывает SetColorGradingPanelState(PanelState)
```

<a id="sym-803555"></a>

## SDisplayClusterColorGradingDrawer::PostUndo

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/Drawer/SDisplayClusterColorGradingDrawer.cpp, строка 90 · function

```
void SDisplayClusterColorGradingDrawer::PostUndo(bool bSuccess)
```

AST · строки 90–96

```
92 Если (bSuccess)
94   Вызывает Refresh()
```

<a id="sym-803556"></a>

## SDisplayClusterColorGradingDrawer::PostRedo

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/Drawer/SDisplayClusterColorGradingDrawer.cpp, строка 98 · function

```
void SDisplayClusterColorGradingDrawer::PostRedo(bool bSuccess)
```

AST · строки 98–104

```
100 Если (bSuccess)
102   Вызывает Refresh()
```

<a id="sym-803557"></a>

## SDisplayClusterColorGradingDrawer::GetColorGradingPanelState

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/Drawer/SDisplayClusterColorGradingDrawer.cpp, строка 106 · function

```
FColorGradingPanelState SDisplayClusterColorGradingDrawer::GetColorGradingPanelState() const
```

AST · строки 106–116

```
108 Объявляет — FColorGradingPanelState PanelState;
110 Если (MainPanel.IsValid())
112   Вызывает MainPanel->GetPanelState(PanelState)
115 Возвращает PanelState
```

<a id="sym-803558"></a>

## SDisplayClusterColorGradingDrawer::SetColorGradingPanelState

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/Drawer/SDisplayClusterColorGradingDrawer.cpp, строка 118 · function

```
void SDisplayClusterColorGradingDrawer::SetColorGradingPanelState(const FColorGradingPanelState & InPanelState)
```

AST · строки 118–124

```
120 Если (MainPanel.IsValid())
122   Вызывает MainPanel->SetPanelState(InPanelState)
```

<a id="sym-803559"></a>

## SDisplayClusterColorGradingDrawer::SelectOperatorRootActor

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/Drawer/SDisplayClusterColorGradingDrawer.cpp, строка 126 · function

```
void SDisplayClusterColorGradingDrawer::SelectOperatorRootActor()
```

AST · строки 126–141

```
128 Если (!MainPanel.IsValid())
130   Завершает вызов без значения
133 Если (OperatorViewModel->HasRootActor())
135   Вызывает MainPanel->SetSelectedObjects({ OperatorViewModel->GetRootActor() })
137 Иначе
139   Вызывает MainPanel->SetSelectedObjects({})
```

<a id="sym-803560"></a>

## SDisplayClusterColorGradingDrawer::GetCurrentLevelName

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/Drawer/SDisplayClusterColorGradingDrawer.cpp, строка 143 · function

```
FText SDisplayClusterColorGradingDrawer::GetCurrentLevelName() const
```

AST · строки 143–154

```
145 Если (OperatorViewModel->HasRootActor())
147   Если (UWorld* World = OperatorViewModel->GetRootActor()->GetWorld())
149     Возвращает FText::FromString(World->GetMapName())
153 Возвращает FText::GetEmpty()
```

<a id="sym-803561"></a>

## SDisplayClusterColorGradingDrawer::GetCurrentRootActorName

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/Drawer/SDisplayClusterColorGradingDrawer.cpp, строка 156 · function

```
FText SDisplayClusterColorGradingDrawer::GetCurrentRootActorName() const
```

AST · строки 156–164

```
158 Если (OperatorViewModel->HasRootActor())
160   Возвращает FText::FromString(OperatorViewModel->GetRootActor()->GetActorLabel())
163 Возвращает FText::GetEmpty()
```

<a id="sym-803562"></a>

## SDisplayClusterColorGradingDrawer::OnActiveRootActorChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/Drawer/SDisplayClusterColorGradingDrawer.cpp, строка 166 · function

```
void SDisplayClusterColorGradingDrawer::OnActiveRootActorChanged(ADisplayClusterRootActor * NewRootActor)
```

AST · строки 166–170

```
168 Вызывает Refresh()
169 Вызывает SelectOperatorRootActor()
```

<a id="sym-803563"></a>

## SDisplayClusterColorGradingDrawer::GetOperatorWorld

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/Drawer/SDisplayClusterColorGradingDrawer.cpp, строка 172 · function

```
UWorld * SDisplayClusterColorGradingDrawer::GetOperatorWorld() const
```

AST · строки 172–183

```
174 Если (OperatorViewModel.IsValid())
176   Если (OperatorViewModel->HasRootActor())
178     Возвращает OperatorViewModel->GetRootActor()->GetWorld()
182 Возвращает nullptr
```

<a id="sym-803564"></a>

## SDisplayClusterColorGradingDrawer::~SDisplayClusterColorGradingDrawer

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/Drawer/SDisplayClusterColorGradingDrawer.h, строка 26 · prototype

```
SDisplayClusterColorGradingDrawer::~SDisplayClusterColorGradingDrawer()
```

[Разбор связанной реализации](symbols-0804.md#sym-803550)

<a id="sym-803565"></a>

## SDisplayClusterColorGradingDrawer::SLATE_BEGIN_ARGS

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/Drawer/SDisplayClusterColorGradingDrawer.h, строка 28 · function

```
SDisplayClusterColorGradingDrawer::SLATE_BEGIN_ARGS(SDisplayClusterColorGradingDrawer)
```

AST · строки 28–29

```
29 Пустое тело функции.
```

<a id="sym-803566"></a>

## SDisplayClusterColorGradingDrawer::SLATE_END_ARGS

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/Drawer/SDisplayClusterColorGradingDrawer.h, строка 30 · prototype

```
SDisplayClusterColorGradingDrawer::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-803567"></a>

## SDisplayClusterColorGradingDrawer::Refresh

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/Drawer/SDisplayClusterColorGradingDrawer.h, строка 35 · prototype

```
void SDisplayClusterColorGradingDrawer::Refresh()
```

[Разбор связанной реализации](symbols-0804.md#sym-803554)

Комментарий исходника

```
Refreshes the drawer's UI to match the current state of the level and active root actor
```

<a id="sym-803568"></a>

## SDisplayClusterColorGradingDrawer::PostUndo

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/Drawer/SDisplayClusterColorGradingDrawer.h, строка 38 · prototype

```
void SDisplayClusterColorGradingDrawer::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0804.md#sym-803555)

Комментарий исходника

```
~ FEditorUndoClient interface
```

<a id="sym-803569"></a>

## SDisplayClusterColorGradingDrawer::PostRedo

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/Drawer/SDisplayClusterColorGradingDrawer.h, строка 39 · prototype

```
void SDisplayClusterColorGradingDrawer::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0804.md#sym-803556)

<a id="sym-803570"></a>

## SDisplayClusterColorGradingDrawer::GetColorGradingPanelState

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/Drawer/SDisplayClusterColorGradingDrawer.h, строка 43 · prototype

```
FColorGradingPanelState SDisplayClusterColorGradingDrawer::GetColorGradingPanelState() const
```

[Разбор связанной реализации](symbols-0804.md#sym-803557)

Комментарий исходника

```
Gets the state of the color grading panel UI
```

<a id="sym-803571"></a>

## SDisplayClusterColorGradingDrawer::SetColorGradingPanelState

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/Drawer/SDisplayClusterColorGradingDrawer.h, строка 46 · prototype

```
void SDisplayClusterColorGradingDrawer::SetColorGradingPanelState(const FColorGradingPanelState & InPanelState)
```

[Разбор связанной реализации](symbols-0804.md#sym-803558)

Комментарий исходника

```
Sets the state of the color grading panel UI
```

<a id="sym-803572"></a>

## SDisplayClusterColorGradingDrawer::SelectOperatorRootActor

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/Drawer/SDisplayClusterColorGradingDrawer.h, строка 49 · prototype

```
void SDisplayClusterColorGradingDrawer::SelectOperatorRootActor()
```

[Разбор связанной реализации](symbols-0804.md#sym-803559)

Комментарий исходника

```
Sets the color grading panel's selected object to the operator panel's selected root actor
```

<a id="sym-803573"></a>

## SDisplayClusterColorGradingDrawer::GetCurrentLevelName

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/Drawer/SDisplayClusterColorGradingDrawer.h, строка 53 · prototype

```
FText SDisplayClusterColorGradingDrawer::GetCurrentLevelName() const
```

[Разбор связанной реализации](symbols-0804.md#sym-803560)

Комментарий исходника

```
Gets the name of the current level the active root actor is in
```

<a id="sym-803574"></a>

## SDisplayClusterColorGradingDrawer::GetCurrentRootActorName

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/Drawer/SDisplayClusterColorGradingDrawer.h, строка 56 · prototype

```
FText SDisplayClusterColorGradingDrawer::GetCurrentRootActorName() const
```

[Разбор связанной реализации](symbols-0804.md#sym-803561)

Комментарий исходника

```
Gets the name of the active root actor
```

<a id="sym-803575"></a>

## SDisplayClusterColorGradingDrawer::OnActiveRootActorChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/Drawer/SDisplayClusterColorGradingDrawer.h, строка 59 · prototype

```
void SDisplayClusterColorGradingDrawer::OnActiveRootActorChanged(ADisplayClusterRootActor * NewRootActor)
```

[Разбор связанной реализации](symbols-0804.md#sym-803562)

Комментарий исходника

```
Raised when the user has changed the active root actor selected in the nDisplay operator panel
```

<a id="sym-803576"></a>

## SDisplayClusterColorGradingDrawer::GetOperatorWorld

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/Drawer/SDisplayClusterColorGradingDrawer.h, строка 62 · prototype

```
UWorld * SDisplayClusterColorGradingDrawer::GetOperatorWorld() const
```

[Разбор связанной реализации](symbols-0804.md#sym-803563)

Комментарий исходника

```
Get the world of the current root actor in the ICVFX panel
```

<a id="sym-803577"></a>

## FDisplayClusterObjectMixerSelectionInterface::FDisplayClusterObjectMixerSelectionInterface

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/SelectionInterface/DisplayClusterObjectMixerSelectionInterface.cpp, строка 11 · function

```
FDisplayClusterObjectMixerSelectionInterface::FDisplayClusterObjectMixerSelectionInterface()
```

AST · строки 11–16

```
13 Вызывает IDisplayClusterOperator::Get().GetOperatorViewModel()->OnOutlinerSelectionChanged().AddRaw( this, &FDisplayClusterObjectMixerSelectionInterface::OnOutlinerSelectionChanged )
```

<a id="sym-803578"></a>

## FDisplayClusterObjectMixerSelectionInterface::~FDisplayClusterObjectMixerSelectionInterface

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/SelectionInterface/DisplayClusterObjectMixerSelectionInterface.cpp, строка 18 · function

```
FDisplayClusterObjectMixerSelectionInterface::~FDisplayClusterObjectMixerSelectionInterface()
```

AST · строки 18–21

```
20 Вызывает IDisplayClusterOperator::Get().GetOperatorViewModel()->OnOutlinerSelectionChanged().RemoveAll(this)
```

<a id="sym-803579"></a>

## FDisplayClusterObjectMixerSelectionInterface::SelectActors

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/SelectionInterface/DisplayClusterObjectMixerSelectionInterface.cpp, строка 23 · function

```
void FDisplayClusterObjectMixerSelectionInterface::SelectActors(const TArray<AActor * > & InSelectedActors,bool bShouldSelect,bool bSelectEvenIfHidden)
```

AST · строки 23–28

```
25 Объявляет — TSharedRef<IDisplayClusterOperatorViewModel> Operator = IDisplayClusterOperator::Get().GetOperatorViewModel();
27 Вызывает Operator->SelectActors(InSelectedActors, bShouldSelect)
```

<a id="sym-803580"></a>

## FDisplayClusterObjectMixerSelectionInterface::SelectComponents

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/SelectionInterface/DisplayClusterObjectMixerSelectionInterface.cpp, строка 30 · function

```
void FDisplayClusterObjectMixerSelectionInterface::SelectComponents(const TArray<UActorComponent * > & InSelectedComponents,bool bShouldSelect,bool bSelectEvenIfHidden)
```

AST · строки 30–50

```
32 Объявляет — TSharedRef<IDisplayClusterOperatorViewModel> Operator = IDisplayClusterOperator::Get().GetOperatorViewModel();
33 Объявляет — TArray<UObject*> DetailObjects;
35 Если (bShouldSelect)
37   Вызывает DetailObjects.Append(InSelectedComponents)
39 Иначе
41   Вызывает Algo::Transform(Operator->GetDetailObjects(), DetailObjects, [](const TWeakObjectPtr<UObject>& Object) { return Object.Get(); })
43   Перебор — for (UActorComponent* Component : InSelectedComponents)
45     Вызывает DetailObjects.RemoveSingle(Component)
49 Вызывает Operator->ShowDetailsForObjects(DetailObjects)
```

<a id="sym-803581"></a>

## FDisplayClusterObjectMixerSelectionInterface::SelectComponents::__anon89ad706a0102

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/SelectionInterface/DisplayClusterObjectMixerSelectionInterface.cpp, строка 41 · function

```
FDisplayClusterObjectMixerSelectionInterface::SelectComponents::__anon89ad706a0102(const TWeakObjectPtr<UObject>& Object)
```

Лямбда AST · строки 41–41

```
41 Захват лямбды — []
41 Возвращает Object.Get()
```

<a id="sym-803582"></a>

## FDisplayClusterObjectMixerSelectionInterface::GetSelectedActors

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/SelectionInterface/DisplayClusterObjectMixerSelectionInterface.cpp, строка 52 · function

```
TArray<AActor * > FDisplayClusterObjectMixerSelectionInterface::GetSelectedActors() const
```

AST · строки 52–55

```
54 Возвращает SelectedActors
```

<a id="sym-803583"></a>

## FDisplayClusterObjectMixerSelectionInterface::GetSelectedComponents

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/SelectionInterface/DisplayClusterObjectMixerSelectionInterface.cpp, строка 57 · function

```
TArray<UActorComponent * > FDisplayClusterObjectMixerSelectionInterface::GetSelectedComponents() const
```

AST · строки 57–75

```
59 Объявляет — TArray<UActorComponent*> OutComponents;
61 Вызывает Algo::TransformIf( IDisplayClusterOperator::Get().GetOperatorViewModel()->GetDetailObjects(), OutComponents, [](const TWeakObjectPtr<UObject>& Object) -> bool { return Object.IsValid() && Object->IsA<UActorComponent>(); }, [](const TWeakObjectPtr<UObject>& Object) -> UActorComponent* { return Cast<UActorComponent>(Object.Get()); } )
74 Возвращает MoveTemp(OutComponents)
```

<a id="sym-803584"></a>

## FDisplayClusterObjectMixerSelectionInterface::GetSelectedComponents::__anon89ad706a0202

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/SelectionInterface/DisplayClusterObjectMixerSelectionInterface.cpp, строка 65 · function

```
bool FDisplayClusterObjectMixerSelectionInterface::GetSelectedComponents::__anon89ad706a0202(const TWeakObjectPtr<UObject>& Object)
```

Лямбда AST · строки 65–67

```
64 Захват лямбды — []
66 Возвращает Object.IsValid() && Object->IsA<UActorComponent>()
```

<a id="sym-803585"></a>

## FDisplayClusterObjectMixerSelectionInterface::GetSelectedComponents::__anon89ad706a0302

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/SelectionInterface/DisplayClusterObjectMixerSelectionInterface.cpp, строка 69 · function

```
UActorComponent * FDisplayClusterObjectMixerSelectionInterface::GetSelectedComponents::__anon89ad706a0302(const TWeakObjectPtr<UObject>& Object)
```

Лямбда AST · строки 69–71

```
68 Захват лямбды — []
70 Возвращает Cast<UActorComponent>(Object.Get())
```

<a id="sym-803586"></a>

## FDisplayClusterObjectMixerSelectionInterface::OnOutlinerSelectionChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/SelectionInterface/DisplayClusterObjectMixerSelectionInterface.cpp, строка 77 · function

```
void FDisplayClusterObjectMixerSelectionInterface::OnOutlinerSelectionChanged(const TArray<AActor * > & Actors)
```

AST · строки 77–81

```
79 Записывает в SelectedActors значение Actors
80 Вызывает SelectionChanged.Broadcast()
```

<a id="sym-803587"></a>

## FDisplayClusterObjectMixerSelectionInterface::FDisplayClusterObjectMixerSelectionInterface

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/SelectionInterface/DisplayClusterObjectMixerSelectionInterface.h, строка 14 · prototype

```
FDisplayClusterObjectMixerSelectionInterface::FDisplayClusterObjectMixerSelectionInterface()
```

[Разбор связанной реализации](symbols-0804.md#sym-803577)

<a id="sym-803588"></a>

## FDisplayClusterObjectMixerSelectionInterface::SelectActors

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/SelectionInterface/DisplayClusterObjectMixerSelectionInterface.h, строка 18 · prototype

```
void FDisplayClusterObjectMixerSelectionInterface::SelectActors(const TArray<AActor * > & InSelectedActors,bool bShouldSelect,bool bSelectEvenIfHidden)
```

[Разбор связанной реализации](symbols-0804.md#sym-803579)

Комментарий исходника

```
~ Begin IObjectMixerSelectionInterface interface
```

<a id="sym-803589"></a>

## FDisplayClusterObjectMixerSelectionInterface::SelectComponents

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/SelectionInterface/DisplayClusterObjectMixerSelectionInterface.h, строка 19 · prototype

```
void FDisplayClusterObjectMixerSelectionInterface::SelectComponents(const TArray<UActorComponent * > & InSelectedComponents,bool bShouldSelect,bool bSelectEvenIfHidden)
```

[Разбор связанной реализации](symbols-0804.md#sym-803580)

<a id="sym-803590"></a>

## FDisplayClusterObjectMixerSelectionInterface::SelectSubObjects

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/SelectionInterface/DisplayClusterObjectMixerSelectionInterface.h, строка 20 · function

```
void FDisplayClusterObjectMixerSelectionInterface::SelectSubObjects(const TArray<UObject * > & InSelectedSubObjects,bool bShouldSelect,bool bSelectEvenIfHidden)
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-803591"></a>

## FDisplayClusterObjectMixerSelectionInterface::GetSelectedActors

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/SelectionInterface/DisplayClusterObjectMixerSelectionInterface.h, строка 21 · prototype

```
TArray<AActor * > FDisplayClusterObjectMixerSelectionInterface::GetSelectedActors() const
```

[Разбор связанной реализации](symbols-0804.md#sym-803582)

<a id="sym-803592"></a>

## FDisplayClusterObjectMixerSelectionInterface::GetSelectedComponents

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/SelectionInterface/DisplayClusterObjectMixerSelectionInterface.h, строка 22 · prototype

```
TArray<UActorComponent * > FDisplayClusterObjectMixerSelectionInterface::GetSelectedComponents() const
```

[Разбор связанной реализации](symbols-0804.md#sym-803583)

<a id="sym-803593"></a>

## FDisplayClusterObjectMixerSelectionInterface::GetSelectedSubObjects

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/SelectionInterface/DisplayClusterObjectMixerSelectionInterface.h, строка 23 · function

```
TArray<UObject * > FDisplayClusterObjectMixerSelectionInterface::GetSelectedSubObjects() const
```

AST · строки 23–23

```
23 Возвращает { }
```

<a id="sym-803594"></a>

## FDisplayClusterObjectMixerSelectionInterface::OnSelectionChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/SelectionInterface/DisplayClusterObjectMixerSelectionInterface.h, строка 24 · function

```
FOnSelectionChanged & FDisplayClusterObjectMixerSelectionInterface::OnSelectionChanged()
```

Границы Ctags · строки 24–24

```
24 Возвращает SelectionChanged
```

<a id="sym-803595"></a>

## FDisplayClusterObjectMixerSelectionInterface::OnOutlinerSelectionChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Private/SelectionInterface/DisplayClusterObjectMixerSelectionInterface.h, строка 28 · prototype

```
void FDisplayClusterObjectMixerSelectionInterface::OnOutlinerSelectionChanged(const TArray<AActor * > & Actors)
```

[Разбор связанной реализации](symbols-0804.md#sym-803586)

<a id="sym-803596"></a>

## IDisplayClusterColorGrading::~IDisplayClusterColorGrading

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Public/IDisplayClusterColorGrading.h, строка 20 · prototype

```
IDisplayClusterColorGrading::~IDisplayClusterColorGrading()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-803597"></a>

## IDisplayClusterColorGrading::Get

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Public/IDisplayClusterColorGrading.h, строка 28 · function

```
IDisplayClusterColorGrading & IDisplayClusterColorGrading::Get()
```

Границы Ctags · строки 28–31

```
30 Возвращает FModuleManager::GetModuleChecked<IDisplayClusterColorGrading>(ModuleName)
```

<a id="sym-803598"></a>

## IDisplayClusterColorGrading::IsAvailable

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Public/IDisplayClusterColorGrading.h, строка 38 · function

```
bool IDisplayClusterColorGrading::IsAvailable()
```

AST · строки 38–41

```
40 Возвращает FModuleManager::Get().IsModuleLoaded(ModuleName)
```

<a id="sym-803599"></a>

## IDisplayClusterColorGrading::GetColorGradingDrawerSingleton

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Public/IDisplayClusterColorGrading.h, строка 44 · prototype

```
IDisplayClusterColorGradingDrawerSingleton & IDisplayClusterColorGrading::GetColorGradingDrawerSingleton() const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803600"></a>

## IDisplayClusterColorGradingDrawerSingleton::DockColorGradingDrawer

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Public/IDisplayClusterColorGradingDrawerSingleton.h, строка 12 · prototype

```
void IDisplayClusterColorGradingDrawerSingleton::DockColorGradingDrawer()
```

Явное объявление · строки 12–12

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803601"></a>

## IDisplayClusterColorGradingDrawerSingleton::RefreshColorGradingDrawers

Plugins/Runtime/nDisplay/Source/DisplayClusterColorGrading/Public/IDisplayClusterColorGradingDrawerSingleton.h, строка 15 · prototype

```
void IDisplayClusterColorGradingDrawerSingleton::RefreshColorGradingDrawers()
```

Явное объявление · строки 15–15

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803602"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationLog.cpp, строка 7 · prototype

```
DEFINE_LOG_CATEGORY(LogDisplayClusterConfiguration)
```

[Одноимённые определения макроса](macros.md#macro-422)

Комментарий исходника

```
Module-wide log categories
```

<a id="sym-803603"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationLog.h, строка 9 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDisplayClusterConfiguration,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

Комментарий исходника

```
Module-wide log categories
```

<a id="sym-803604"></a>

## FDisplayClusterConfigurationMgr::Get

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationMgr.cpp, строка 25 · function

```
FDisplayClusterConfigurationMgr & FDisplayClusterConfigurationMgr::Get()
```

Границы Ctags · строки 25–29

```
27 Объявляет — static FDisplayClusterConfigurationMgr Instance;
28 Возвращает Instance
```

<a id="sym-803605"></a>

## FDisplayClusterConfigurationMgr::GetConfigVersion

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationMgr.cpp, строка 31 · function

```
EDisplayClusterConfigurationVersion FDisplayClusterConfigurationMgr::GetConfigVersion(const FString & FilePath)
```

AST · строки 31–44

```
33 Объявляет — FString ConfigFile = FilePath.TrimStartAndEnd();
36 Если (FPaths::IsRelative(ConfigFile))
38   Записывает в ConfigFile значение DisplayClusterHelpers::filesystem::GetFullPathForConfig(ConfigFile)
42 Объявляет — TUniquePtr<FDisplayClusterConfigurationVersionChecker> VersionChecker = MakeUnique<FDisplayClusterConfigurationVersionChecker>();
43 Возвращает VersionChecker->GetConfigVersion(ConfigFile)
```

<a id="sym-803606"></a>

## FDisplayClusterConfigurationMgr::LoadConfig

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationMgr.cpp, строка 46 · function

```
UDisplayClusterConfigurationData * FDisplayClusterConfigurationMgr::LoadConfig(const FString & FilePath,UObject * Owner)
```

AST · строки 46–94

```
48 Объявляет — FString ConfigFile = FilePath.TrimStartAndEnd();
50 Если (FPaths::IsRelative(ConfigFile))
52   Записывает в ConfigFile значение DisplayClusterHelpers::filesystem::GetFullPathForConfig(ConfigFile)
55 Если (!FPaths::FileExists(ConfigFile))
57   Вызывает UE_LOGF(LogDisplayClusterConfiguration, Error, "File not found: %ls", *ConfigFile)
58   Возвращает nullptr
62 Объявляет — TUniquePtr<IDisplayClusterConfigurationDataParser> Parser;
63 Объявляет — TUniquePtr<FDisplayClusterConfigurationVersionChecker> VersionChecker = MakeUnique<FDisplayClusterConfigurationVersionChecker>();
64 Выбор ветви — switch (VersionChecker->GetConfigVersion(ConfigFile))
66   Ветка EDisplayClusterConfigurationVersion::Version_426
67     Записывает в Parser значение MakeUnique<JSON426::FDisplayClusterConfigurationJsonParser>()
68     Выходит из ближайшего цикла или switch — break;
70   Ветка EDisplayClusterConfigurationVersion::Version_427
71     Записывает в Parser значение MakeUnique<JSON427::FDisplayClusterConfigurationJsonParser>()
72     Выходит из ближайшего цикла или switch — break;
74   Ветка EDisplayClusterConfigurationVersion::Version_500
75     Записывает в Parser значение MakeUnique<JSON500::FDisplayClusterConfigurationJsonParser>()
76     Выходит из ближайшего цикла или switch — break;
78   Ветка EDisplayClusterConfigurationVersion::Unknown
79   Ветка default
80     Вызывает UE_LOGF(LogDisplayClusterConfiguration, Error, "No parser implemented for file: %ls", *ConfigFile)
81     Возвращает nullptr
85 Объявляет — UDisplayClusterConfigurationData* Config = Parser->LoadData(ConfigFile);
88 Если (IsValid(Config))
90   Вызывает FDisplayClusterConfigurationUtils::UpdateToLatest(Config)
93 Возвращает Config
```

<a id="sym-803607"></a>

## FDisplayClusterConfigurationMgr::SaveConfig

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationMgr.cpp, строка 96 · function

```
bool FDisplayClusterConfigurationMgr::SaveConfig(const UDisplayClusterConfigurationData * Config,const FString & FilePath)
```

AST · строки 96–102

```
99 Объявляет — TUniquePtr<IDisplayClusterConfigurationDataParser> Parser = MakeUnique<ACTUAL_CONFIG_SCHEME::FDisplayClusterConfigurationJsonParser>();
100 Вызывает check(Parser)
101 Возвращает Parser->SaveData(Config, FilePath)
```

<a id="sym-803608"></a>

## FDisplayClusterConfigurationMgr::ConfigAsString

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationMgr.cpp, строка 104 · function

```
bool FDisplayClusterConfigurationMgr::ConfigAsString(const UDisplayClusterConfigurationData * Config,FString & OutString)
```

AST · строки 104–110

```
107 Объявляет — TUniquePtr<IDisplayClusterConfigurationDataParser> Parser = MakeUnique<ACTUAL_CONFIG_SCHEME::FDisplayClusterConfigurationJsonParser>();
108 Вызывает check(Parser)
109 Возвращает Parser->AsString(Config, OutString)
```

<a id="sym-803609"></a>

## FDisplayClusterConfigurationMgr::CreateDefaultStandaloneConfigData

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationMgr.cpp, строка 112 · function

```
UDisplayClusterConfigurationData * FDisplayClusterConfigurationMgr::CreateDefaultStandaloneConfigData()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 112–116

```
115 Возвращает nullptr
```

<a id="sym-803610"></a>

## FDisplayClusterConfigurationMgr::FDisplayClusterConfigurationMgr

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationMgr.h, строка 17 · prototype

```
FDisplayClusterConfigurationMgr::FDisplayClusterConfigurationMgr()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-803611"></a>

## FDisplayClusterConfigurationMgr::~FDisplayClusterConfigurationMgr

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationMgr.h, строка 18 · prototype

```
FDisplayClusterConfigurationMgr::~FDisplayClusterConfigurationMgr()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-803612"></a>

## FDisplayClusterConfigurationMgr::Get

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationMgr.h, строка 22 · prototype

```
FDisplayClusterConfigurationMgr & FDisplayClusterConfigurationMgr::Get()
```

[Разбор связанной реализации](symbols-0804.md#sym-803604)

Комментарий исходника

```
Singletone getter
```

<a id="sym-803613"></a>

## FDisplayClusterConfigurationMgr::GetConfigVersion

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationMgr.h, строка 25 · prototype

```
EDisplayClusterConfigurationVersion FDisplayClusterConfigurationMgr::GetConfigVersion(const FString & FilePath)
```

[Разбор связанной реализации](symbols-0804.md#sym-803605)

<a id="sym-803614"></a>

## FDisplayClusterConfigurationMgr::LoadConfig

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationMgr.h, строка 26 · prototype

```
UDisplayClusterConfigurationData * FDisplayClusterConfigurationMgr::LoadConfig(const FString & FilePath,UObject * Owner=nullptr)
```

[Разбор связанной реализации](symbols-0804.md#sym-803606)

<a id="sym-803615"></a>

## FDisplayClusterConfigurationMgr::SaveConfig

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationMgr.h, строка 27 · prototype

```
bool FDisplayClusterConfigurationMgr::SaveConfig(const UDisplayClusterConfigurationData * Config,const FString & FilePath)
```

[Разбор связанной реализации](symbols-0804.md#sym-803607)

<a id="sym-803616"></a>

## FDisplayClusterConfigurationMgr::ConfigAsString

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationMgr.h, строка 28 · prototype

```
bool FDisplayClusterConfigurationMgr::ConfigAsString(const UDisplayClusterConfigurationData * Config,FString & OutString)
```

[Разбор связанной реализации](symbols-0804.md#sym-803608)

<a id="sym-803617"></a>

## FDisplayClusterConfigurationMgr::CreateDefaultStandaloneConfigData

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationMgr.h, строка 29 · prototype

```
UDisplayClusterConfigurationData * FDisplayClusterConfigurationMgr::CreateDefaultStandaloneConfigData()
```

[Разбор связанной реализации](symbols-0804.md#sym-803609)

<a id="sym-803618"></a>

## FDisplayClusterConfigurationModule::SetIsSnapshotTransacting

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationModule.cpp, строка 22 · function

```
void FDisplayClusterConfigurationModule::SetIsSnapshotTransacting(bool bIsSnapshotState)
```

Выполняет присваивание bIsSnapshot из bIsSnapshotState. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 22–25

```
24 Записывает в bIsSnapshot значение bIsSnapshotState
```

<a id="sym-803619"></a>

## FDisplayClusterConfigurationModule::IsTransactingSnapshot

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationModule.cpp, строка 27 · function

```
bool FDisplayClusterConfigurationModule::IsTransactingSnapshot() const
```

AST · строки 27–30

```
29 Возвращает bIsSnapshot
```

<a id="sym-803620"></a>

## FDisplayClusterConfigurationModule::GetConfigVersion

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationModule.cpp, строка 32 · function

```
EDisplayClusterConfigurationVersion FDisplayClusterConfigurationModule::GetConfigVersion(const FString & FilePath)
```

AST · строки 32–35

```
34 Возвращает FDisplayClusterConfigurationMgr::Get().GetConfigVersion(FilePath)
```

<a id="sym-803621"></a>

## FDisplayClusterConfigurationModule::LoadConfig

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationModule.cpp, строка 37 · function

```
UDisplayClusterConfigurationData * FDisplayClusterConfigurationModule::LoadConfig(const FString & FilePath,UObject * Owner)
```

AST · строки 37–40

```
39 Возвращает FDisplayClusterConfigurationMgr::Get().LoadConfig(FilePath, Owner)
```

<a id="sym-803622"></a>

## FDisplayClusterConfigurationModule::SaveConfig

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationModule.cpp, строка 42 · function

```
bool FDisplayClusterConfigurationModule::SaveConfig(const UDisplayClusterConfigurationData * Config,const FString & FilePath)
```

AST · строки 42–45

```
44 Возвращает FDisplayClusterConfigurationMgr::Get().SaveConfig(Config, FilePath)
```

<a id="sym-803623"></a>

## FDisplayClusterConfigurationModule::ConfigAsString

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationModule.cpp, строка 47 · function

```
bool FDisplayClusterConfigurationModule::ConfigAsString(const UDisplayClusterConfigurationData * Config,FString & OutString) const
```

AST · строки 47–50

```
49 Возвращает FDisplayClusterConfigurationMgr::Get().ConfigAsString(Config, OutString)
```

<a id="sym-803624"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationModule.cpp, строка 52 · prototype

```
IMPLEMENT_MODULE(FDisplayClusterConfigurationModule,DisplayClusterConfiguration)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-803625"></a>

## FDisplayClusterConfigurationModule::SetIsSnapshotTransacting

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationModule.h, строка 21 · prototype

```
void FDisplayClusterConfigurationModule::SetIsSnapshotTransacting(bool bIsSnapshot)
```

[Разбор связанной реализации](symbols-0804.md#sym-803618)

<a id="sym-803626"></a>

## FDisplayClusterConfigurationModule::IsTransactingSnapshot

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationModule.h, строка 22 · prototype

```
bool FDisplayClusterConfigurationModule::IsTransactingSnapshot() const
```

[Разбор связанной реализации](symbols-0804.md#sym-803619)

<a id="sym-803627"></a>

## FDisplayClusterConfigurationModule::GetConfigVersion

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationModule.h, строка 23 · prototype

```
EDisplayClusterConfigurationVersion FDisplayClusterConfigurationModule::GetConfigVersion(const FString & FilePath)
```

[Разбор связанной реализации](symbols-0804.md#sym-803620)

<a id="sym-803628"></a>

## FDisplayClusterConfigurationModule::LoadConfig

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationModule.h, строка 24 · prototype

```
UDisplayClusterConfigurationData * FDisplayClusterConfigurationModule::LoadConfig(const FString & FilePath,UObject * Owner=nullptr)
```

[Разбор связанной реализации](symbols-0804.md#sym-803621)

<a id="sym-803629"></a>

## FDisplayClusterConfigurationModule::SaveConfig

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationModule.h, строка 25 · prototype

```
bool FDisplayClusterConfigurationModule::SaveConfig(const UDisplayClusterConfigurationData * Config,const FString & FilePath)
```

[Разбор связанной реализации](symbols-0804.md#sym-803622)

<a id="sym-803630"></a>

## FDisplayClusterConfigurationModule::ConfigAsString

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationModule.h, строка 26 · prototype

```
bool FDisplayClusterConfigurationModule::ConfigAsString(const UDisplayClusterConfigurationData * Config,FString & OutString) const
```

[Разбор связанной реализации](symbols-0804.md#sym-803623)

<a id="sym-803631"></a>

## FDisplayClusterReplaceTextureCropRectangle::ToRect

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes.cpp, строка 35 · function

```
FIntRect FDisplayClusterReplaceTextureCropRectangle::ToRect() const
```

AST · строки 35–38

```
37 Возвращает FIntRect(FIntPoint(Origin.X, Origin.Y), FIntPoint(Origin.X + Size.W, Origin.Y + Size.H))
```

<a id="sym-803632"></a>

## FDisplayClusterConfigurationRectangle::ToRect

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes.cpp, строка 40 · function

```
FIntRect FDisplayClusterConfigurationRectangle::ToRect() const
```

AST · строки 40–43

```
42 Возвращает FIntRect(FIntPoint(X, Y), FIntPoint(X + W, Y + H))
```

<a id="sym-803633"></a>

## UDisplayClusterConfigurationData::UDisplayClusterConfigurationData

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes.cpp, строка 45 · function

```
UDisplayClusterConfigurationData::UDisplayClusterConfigurationData()
```

AST · строки 45–47

```
46 Пустое тело функции.
```

<a id="sym-803634"></a>

## UDisplayClusterConfigurationData::GetPrimaryNode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes.cpp, строка 49 · function

```
UDisplayClusterConfigurationClusterNode * UDisplayClusterConfigurationData::GetPrimaryNode() const
```

AST · строки 49–57

```
51 Если (Cluster)
53   Возвращает Cluster->GetNode(Cluster->PrimaryNode.Id)
56 Возвращает nullptr
```

<a id="sym-803635"></a>

## UDisplayClusterConfigurationData::GetNode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes.cpp, строка 59 · function

```
UDisplayClusterConfigurationClusterNode * UDisplayClusterConfigurationData::GetNode(const FString & NodeId) const
```

AST · строки 59–67

```
61 Если (Cluster)
63   Возвращает Cluster->GetNode(NodeId)
66 Возвращает nullptr
```

<a id="sym-803636"></a>

## UDisplayClusterConfigurationData::GetViewport

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes.cpp, строка 69 · function

```
UDisplayClusterConfigurationViewport * UDisplayClusterConfigurationData::GetViewport(const FString & NodeId,const FString & ViewportId) const
```

AST · строки 69–83

```
73 Объявляет — UDisplayClusterConfigurationClusterNode* Node = GetNode(NodeId);
74 Если (Node)
76   Объявляет — TObjectPtr<UDisplayClusterConfigurationViewport>* Viewport = Node->Viewports.Find(ViewportId);
77   Если (Viewport)
79     Возвращает *Viewport
82 Возвращает nullptr
```

<a id="sym-803637"></a>

## UDisplayClusterConfigurationData::ForEachViewport

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes.cpp, строка 85 · function

```
void UDisplayClusterConfigurationData::ForEachViewport(const TFunction<void (const TObjectPtr<UDisplayClusterConfigurationViewport> &)> & Function) const
```

AST · строки 85–103

```
87 Если (Cluster)
89   Перебор — for (const TTuple<FString, TObjectPtr<UDisplayClusterConfigurationClusterNode>>& ClusterNode : Cluster->Nodes)
91     Если (ClusterNode.Value)
93       Перебор — for (const TTuple<FString, TObjectPtr<UDisplayClusterConfigurationViewport>>& Viewport : ClusterNode.Value->Viewports)
95         Если (Viewport.Value)
97           Вызывает Function(Viewport.Value)
```

<a id="sym-803638"></a>

## UDisplayClusterConfigurationData::AssignPostprocess

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes.cpp, строка 105 · function

```
bool UDisplayClusterConfigurationData::AssignPostprocess(const FString & NodeId,const FString & PostprocessId,const FString & Type,TMap<FString,FString> Parameters,int32 Order)
```

AST · строки 105–124

```
107 Если (Cluster && Cluster->Nodes.Contains(NodeId))
109   Объявляет — UDisplayClusterConfigurationClusterNode* ClusterNode = Cluster->Nodes[NodeId];
110   Если (ClusterNode && !PostprocessId.IsEmpty())
112     Объявляет — FDisplayClusterConfigurationPostprocess PostprocessData;
113     Записывает в PostprocessData.Type значение Type
114     Вызывает PostprocessData.Parameters.Append(Parameters)
115     Записывает в PostprocessData.Order значение Order
117     Вызывает ClusterNode->Postprocess.Emplace(PostprocessId, PostprocessData)
119     Возвращает true
123 Возвращает false
```

<a id="sym-803639"></a>

## UDisplayClusterConfigurationData::RemovePostprocess

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes.cpp, строка 126 · function

```
bool UDisplayClusterConfigurationData::RemovePostprocess(const FString & NodeId,const FString & PostprocessId)
```

AST · строки 126–140

```
128 Если (Cluster && Cluster->Nodes.Contains(NodeId))
130   Объявляет — UDisplayClusterConfigurationClusterNode* ClusterNode = Cluster->Nodes[NodeId];
131   Если (ClusterNode && ClusterNode->Postprocess.Contains(PostprocessId))
133     Вызывает ClusterNode->Postprocess.Remove(PostprocessId)
135     Возвращает true
139 Возвращает false
```

<a id="sym-803640"></a>

## UDisplayClusterConfigurationData::GetPostprocess

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes.cpp, строка 142 · function

```
bool UDisplayClusterConfigurationData::GetPostprocess(const FString & NodeId,const FString & PostprocessId,FDisplayClusterConfigurationPostprocess & OutPostprocess) const
```

AST · строки 142–162

```
144 Если (!Cluster)
146   Возвращает false
149 Объявляет — const UDisplayClusterConfigurationClusterNode* Node = Cluster->GetNode(NodeId);
151 Если (Node)
153   Объявляет — const FDisplayClusterConfigurationPostprocess* PostprocessOperation = Node->Postprocess.Find(PostprocessId);
154   Если (PostprocessOperation)
156     Записывает в OutPostprocess значение *PostprocessOperation
157     Возвращает true
161 Возвращает false
```

<a id="sym-803641"></a>

## UDisplayClusterConfigurationData::GetProjectionPolicy

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes.cpp, строка 164 · function

```
bool UDisplayClusterConfigurationData::GetProjectionPolicy(const FString & NodeId,const FString & ViewportId,FDisplayClusterConfigurationProjection & OutProjection) const
```

AST · строки 164–174

```
166 Объявляет — const UDisplayClusterConfigurationViewport* Viewport = GetViewport(NodeId, ViewportId);
167 Если (Viewport)
169   Записывает в OutProjection значение Viewport->ProjectionPolicy
170   Возвращает true
173 Возвращает false
```

<a id="sym-803642"></a>

## FDisplayClusterConfigurationProjection::FDisplayClusterConfigurationProjection

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes.cpp, строка 205 · function

```
FDisplayClusterConfigurationProjection::FDisplayClusterConfigurationProjection()
```

AST · строки 205–208

```
207 Записывает в Type значение TEXT("Mesh")
```

<a id="sym-803643"></a>

## FDisplayClusterConfigurationProjection::ShouldDisplayICVFXCategory

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes.cpp, строка 210 · function

```
bool FDisplayClusterConfigurationProjection::ShouldDisplayICVFXCategory() const
```

AST · строки 210–215

```
212 Возвращает Type.Equals(DisplayClusterProjectionStrings::projection::Mesh, ESearchCase::IgnoreCase) || Type.Equals(DisplayClusterProjectionStrings::projection::MPCDI, ESearchCase::IgnoreCase) || Type.Equals(DisplayClusterProjectionStrings::projection::Reference, ESearchCase::IgnoreCase)
```

<a id="sym-803644"></a>

## UDisplayClusterConfigurationViewport::UDisplayClusterConfigurationViewport

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes.cpp, строка 220 · function

```
UDisplayClusterConfigurationViewport::UDisplayClusterConfigurationViewport()
```

AST · строки 220–226

```
222 Ветка препроцессора — #if WITH_EDITORONLY_DATA
223   Записывает в bIsVisible значение true
224   Записывает в bIsUnlocked значение true
```

<a id="sym-803645"></a>

## UDisplayClusterConfigurationViewport::PostLoad

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes.cpp, строка 228 · function

```
void UDisplayClusterConfigurationViewport::PostLoad()
```

AST с фрагментами · строки 228–251

```
230 Вызывает Super::PostLoad()
232 Ветка препроцессора — #if WITH_EDITOR
233   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (!IsValid(RenderSettings.Media.MediaInput.MediaSource) && IsValid(RenderSettings.Media.MediaSource))
236   Записывает в RenderSettings.Media.MediaInput.MediaSource значение RenderSettings.Media.MediaSource
237   Записывает в RenderSettings.Media.MediaSource значение nullptr
240   Если (RenderSettings.Media.MediaOutputs.IsEmpty() && IsValid(RenderSettings.Media.MediaOutput))
242     Вызывает RenderSettings.Media.MediaOutputs.Add({ RenderSettings.Media.MediaOutput , RenderSettings.Media.OutputSyncPolicy })
243     Записывает в RenderSettings.Media.MediaOutput значение nullptr
244     Записывает в RenderSettings.Media.OutputSyncPolicy значение nullptr
246   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
250 Вызывает FDisplayClusterConfigurationUtils::RedirectSimpleToMeshPolicy(this)
```

<a id="sym-803646"></a>

## UDisplayClusterConfigurationViewport::PreEditChange

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes.cpp, строка 254 · function

```
void UDisplayClusterConfigurationViewport::PreEditChange(FEditPropertyChain & PropertyAboutToChange)
```

AST · строки 254–272

```
256 Если (TDoubleLinkedList<FProperty*>::TDoubleLinkedListNode* ActiveMemberNode = PropertyAboutToChange. GetActiveMemberNode())
259   Если (const FStructProperty* StructProperty = CastField<FStructProperty>(ActiveMemberNode->GetValue()))
261     Если (StructProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UDisplayClusterConfigurationViewport, Region))
263       Если (DisablePreviewTexture())
265         Записывает в bIsManagingPreviewTexture значение true
271 Вызывает Super::PreEditChange(PropertyAboutToChange)
```

<a id="sym-803647"></a>

## UDisplayClusterConfigurationViewport::PostEditChangeChainProperty

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes.cpp, строка 274 · function

```
void UDisplayClusterConfigurationViewport::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 274–297

```
276 Если (PropertyChangedEvent.ChangeType != EPropertyChangeType::Interactive)
278   Если (TDoubleLinkedList<FProperty*>::TDoubleLinkedListNode* ActiveMemberNode = PropertyChangedEvent. PropertyChain.GetActiveMemberNode())
281     Если (const FStructProperty* StructProperty = CastField<FStructProperty>(ActiveMemberNode->GetValue()))
283       Если (StructProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UDisplayClusterConfigurationViewport, Region))
285         Если (bIsManagingPreviewTexture)
287           Вызывает EnablePreviewTexture()
294 Вызывает Super::PostEditChangeChainProperty(PropertyChangedEvent)
296 Вызывает OnPostEditChangeChainProperty.Broadcast(PropertyChangedEvent)
```

<a id="sym-803648"></a>

## UDisplayClusterConfigurationViewport::EnablePreviewTexture

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes.cpp, строка 299 · function

```
void UDisplayClusterConfigurationViewport::EnablePreviewTexture()
```

AST · строки 299–303

```
301 Записывает в bAllowPreviewTexture значение true
302 Записывает в bIsManagingPreviewTexture значение false
```

<a id="sym-803649"></a>

## UDisplayClusterConfigurationViewport::DisablePreviewTexture

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes.cpp, строка 305 · function

```
bool UDisplayClusterConfigurationViewport::DisablePreviewTexture()
```

AST · строки 305–314

```
307 Если (bAllowPreviewTexture)
309   Записывает в bAllowPreviewTexture значение false
310   Возвращает true
313 Возвращает false
```

<a id="sym-803650"></a>

## UDisplayClusterConfigurationViewport::OnPreCompile

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes.cpp, строка 316 · function

```
void UDisplayClusterConfigurationViewport::OnPreCompile(FCompilerResultsLog & MessageLog)
```

AST · строки 316–327

```
318 Вызывает Super::OnPreCompile(MessageLog)
320 Если (!bAllowPreviewTexture)
325   Вызывает EnablePreviewTexture()
```

<a id="sym-803651"></a>

## UDisplayClusterConfigurationClusterNode::PostEditChangeChainProperty

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes.cpp, строка 329 · function

```
void UDisplayClusterConfigurationClusterNode::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 329–334

```
331 Вызывает Super::PostEditChangeChainProperty(PropertyChangedEvent)
333 Вызывает OnPostEditChangeChainProperty.Broadcast(PropertyChangedEvent)
```

<a id="sym-803652"></a>

## UDisplayClusterConfigurationHostDisplayData::PostEditChangeChainProperty

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes.cpp, строка 336 · function

```
void UDisplayClusterConfigurationHostDisplayData::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 336–341

```
338 Вызывает Super::PostEditChangeChainProperty(PropertyChangedEvent)
340 Вызывает OnPostEditChangeChainProperty.Broadcast(PropertyChangedEvent)
```

<a id="sym-803653"></a>

## UDisplayClusterConfigurationClusterNode::PostLoad

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes.cpp, строка 344 · function

```
void UDisplayClusterConfigurationClusterNode::PostLoad()
```

AST с фрагментами · строки 344–372

```
346 Вызывает Super::PostLoad()
348 Ветка препроцессора — #if WITH_EDITOR
349   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (!IsValid(Media.MediaInput.MediaSource) && IsValid(Media.MediaSource))
352   Записывает в Media.MediaInput.MediaSource значение Media.MediaSource
353   Записывает в Media.MediaSource значение nullptr
356   Если (Media.MediaOutputs.IsEmpty() && IsValid(Media.MediaOutput))
358     Вызывает Media.MediaOutputs.Add({ Media.MediaOutput, Media.OutputSyncPolicy })
359     Записывает в Media.MediaOutput значение nullptr
360     Записывает в Media.OutputSyncPolicy значение nullptr
363   Если (MediaSettings.MediaOutputs.IsEmpty() && Media.MediaOutputs.Num() > 0)
365     Записывает в MediaSettings.bEnable значение Media.bEnable
366     Записывает в MediaSettings.MediaOutputs значение Media.MediaOutputs
367     Записывает в Media.bEnable значение false
368     Вызывает Media.MediaOutputs.Empty()
370   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-803654"></a>

## UDisplayClusterConfigurationClusterNode::Serialize

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes.cpp, строка 374 · function

```
void UDisplayClusterConfigurationClusterNode::Serialize(FArchive & Ar)
```

AST · строки 374–387

```
377 Если (Ar.IsLoading() && !IsTemplate())
379   Объявляет — const FDisplayClusterConfigurationMediaNodeBackbuffer MediaSettingsOriginal = MediaSettings;
380   Вызывает Super::Serialize(Ar)
381   Записывает в MediaSettings значение MediaSettingsOriginal
383 Иначе
385   Вызывает Super::Serialize(Ar)
```

<a id="sym-803655"></a>

## UDisplayClusterConfigurationClusterNode::UDisplayClusterConfigurationClusterNode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes.cpp, строка 389 · function

```
UDisplayClusterConfigurationClusterNode::UDisplayClusterConfigurationClusterNode()
```

AST · строки 389–396

```
390 Инициализирует — : bIsSoundEnabled(false) #if WITH_EDITORONLY_DATA , bIsVisible(true) , bIsUnlocked(true)
395 Пустое тело функции.
```

<a id="sym-803656"></a>

## UDisplayClusterConfigurationHostDisplayData::UDisplayClusterConfigurationHostDisplayData

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes.cpp, строка 398 · function

```
UDisplayClusterConfigurationHostDisplayData::UDisplayClusterConfigurationHostDisplayData()
```

AST · строки 398–403

```
399 Инициализирует — : bIsVisible(true) , bIsUnlocked(true)
402 Вызывает SetFlags(RF_Public)
```

<a id="sym-803657"></a>

## UDisplayClusterConfigurationClusterNode::GetObjectsToExport

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes.cpp, строка 405 · function

```
void UDisplayClusterConfigurationClusterNode::GetObjectsToExport(TArray<UObject * > & OutObjects)
```

AST · строки 405–409

```
407 Вызывает Super::GetObjectsToExport(OutObjects)
408 Вызывает SAVE_MAP(Viewports)
```

<a id="sym-803658"></a>

## UDisplayClusterConfigurationCluster::PostLoad

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes.cpp, строка 411 · function

```
void UDisplayClusterConfigurationCluster::PostLoad()
```

AST с фрагментами · строки 411–423

```
413 Вызывает Super::PostLoad()
415 Ветка препроцессора — #if WITH_EDITOR
416   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (Failover.FailoverPolicy == EDisplayClusterConfigurationFailoverPolicy::DropSecondaryNodesOnly)
419   Записывает в Failover.bEnabled значение true
421   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-803659"></a>

## UDisplayClusterConfigurationCluster::GetObjectsToExport

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes.cpp, строка 425 · function

```
void UDisplayClusterConfigurationCluster::GetObjectsToExport(TArray<UObject * > & OutObjects)
```

AST · строки 425–429

```
427 Вызывает Super::GetObjectsToExport(OutObjects)
428 Вызывает SAVE_MAP(Nodes)
```

<a id="sym-803660"></a>

## UDisplayClusterConfigurationData_Base::Serialize

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes.cpp, строка 431 · function

```
void UDisplayClusterConfigurationData_Base::Serialize(FArchive & Ar)
```

AST · строки 431–466

```
433 Ветка препроцессора — #if WITH_EDITOR
434   Если (Ar.IsSaving() && !Ar.IsTransacting())
443     Вызывает SetFlags(RF_Public)
444     Вызывает ClearFlags(RF_Transient)
446     Вызывает ExportedObjects.Reset()
447     Вызывает GetObjectsToExport(MutableView(ExportedObjects))
448     Перебор — for (UObject* Object : ExportedObjects)
450       Если (!ensure(Object != nullptr))
452         Вызывает UE_LOGF(LogDisplayClusterConfiguration, Warning, "Null object passed to GetObjectsToExport")
453         Переходит к следующей итерации — continue;
455       Если (Object->GetOuter() != this)
457         Вызывает Object->Rename(nullptr, this, REN_DoNotDirty | REN_DontCreateRedirectors | REN_AllowPackageLinkerMismatch)
459       Вызывает Object->SetFlags(RF_Public)
460       Вызывает Object->ClearFlags(RF_Transient)
465 Вызывает Super::Serialize(Ar)
```

<a id="sym-803661"></a>

## UDisplayClusterConfigurationScene::GetObjectsToExport

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes.cpp, строка 468 · function

```
void UDisplayClusterConfigurationScene::GetObjectsToExport(TArray<UObject * > & OutObjects)
```

AST · строки 468–475

```
470 Вызывает Super::GetObjectsToExport(OutObjects)
472 Вызывает SAVE_MAP(Xforms)
473 Вызывает SAVE_MAP(Screens)
474 Вызывает SAVE_MAP(Cameras)
```

<a id="sym-803662"></a>

## FDisplayClusterConfigurationPrimaryNodePorts::FDisplayClusterConfigurationPrimaryNodePorts

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes.cpp, строка 477 · function

```
FDisplayClusterConfigurationPrimaryNodePorts::FDisplayClusterConfigurationPrimaryNodePorts()
```

AST · строки 477–482

```
478 Инициализирует — : ClusterSync (41001) , ClusterEventsJson (41003) , ClusterEventsBinary(41004)
481 Пустое тело функции.
```

<a id="sym-803663"></a>

## FDisplayClusterConfigurationClusterSync::FDisplayClusterConfigurationClusterSync

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes.cpp, строка 484 · function

```
FDisplayClusterConfigurationClusterSync::FDisplayClusterConfigurationClusterSync()
```

AST · строки 484–489

```
486 Объявляет — using namespace DisplayClusterConfigurationStrings::config;
487 Записывает в RenderSyncPolicy.Type значение cluster::render_sync::Ethernet
488 Записывает в InputSyncPolicy.Type значение cluster::input_sync::InputSyncPolicyReplicatePrimary
```

<a id="sym-803664"></a>

## FDisplayClusterConfigurationNetworkSettings::FDisplayClusterConfigurationNetworkSettings

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes.cpp, строка 491 · function

```
FDisplayClusterConfigurationNetworkSettings::FDisplayClusterConfigurationNetworkSettings()
```

AST · строки 491–499

```
492 Инициализирует — : ConnectRetriesAmount (300) , ConnectRetryDelay (1000) // 1 second between attempts , GameStartBarrierTimeout (1000 * 60 * 60) // 1 hour , FrameStartBarrierTimeout (1000 * 60 * 30) // 30 minutes , FrameEndBarrierTimeout (1000 * 60 * 30) // 30 minutes , RenderSyncBarrierTimeout (1000 * 60 * 30)
498 Пустое тело функции.
```

<a id="sym-803665"></a>

## FDisplayClusterConfigurationFailoverSettings::FDisplayClusterConfigurationFailoverSettings

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes.cpp, строка 501 · function

```
FDisplayClusterConfigurationFailoverSettings::FDisplayClusterConfigurationFailoverSettings()
```

AST · строки 501–504

```
502 Инициализирует — : bEnabled(false)
503 Пустое тело функции.
```

<a id="sym-803666"></a>

## UDisplayClusterConfigurationViewport::GetReferencedMeshNames

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes.cpp, строка 506 · function

```
void UDisplayClusterConfigurationViewport::GetReferencedMeshNames(TArray<FString> & OutMeshNames) const
```

AST · строки 506–519

```
509 Перебор — for (const TPair<FString, FString>& It : ProjectionPolicy.Parameters)
511   Если (ProjectionPolicy.Type.Compare(DisplayClusterProjectionStrings::projection::Mesh, ESearchCase::IgnoreCase) == 0)
513     Если (It.Key.Compare(DisplayClusterProjectionStrings::cfg::mesh::Component, ESearchCase::IgnoreCase) == 0)
515       Вызывает OutMeshNames.Add(It.Value)
```

<a id="sym-803667"></a>

## UDisplayClusterConfigurationClusterNode::GetViewportIds

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes.cpp, строка 521 · function

```
void UDisplayClusterConfigurationClusterNode::GetViewportIds(TArray<FString> & OutViewportIds) const
```

Передаёт управление Viewports.GenerateKeyArray с аргументами OutViewportIds. Сам вызов записан как отдельная инструкция.

AST · строки 521–524

```
523 Вызывает Viewports.GenerateKeyArray(OutViewportIds)
```

<a id="sym-803668"></a>

## UDisplayClusterConfigurationClusterNode::GetViewport

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes.cpp, строка 526 · function

```
UDisplayClusterConfigurationViewport * UDisplayClusterConfigurationClusterNode::GetViewport(const FString & ViewportId) const
```

AST · строки 526–530

```
528 Объявляет — TObjectPtr<UDisplayClusterConfigurationViewport> const* Viewport = Viewports.Find(ViewportId);
529 Возвращает Viewport ? *Viewport : nullptr
```

<a id="sym-803669"></a>

## UDisplayClusterConfigurationClusterNode::GetReferencedMeshNames

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes.cpp, строка 532 · function

```
void UDisplayClusterConfigurationClusterNode::GetReferencedMeshNames(TArray<FString> & OutMeshNames) const
```

AST · строки 532–543

```
534 Перебор — for (const TPair<FString, TObjectPtr<UDisplayClusterConfigurationViewport>>& It : Viewports)
536   Если (It.Value == nullptr)
539     Переходит к следующей итерации — continue;
541   Вызывает It.Value->GetReferencedMeshNames(OutMeshNames)
```

<a id="sym-803670"></a>

## UDisplayClusterConfigurationCluster::GetNodeIds

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes.cpp, строка 545 · function

```
void UDisplayClusterConfigurationCluster::GetNodeIds(TArray<FString> & OutNodeIds) const
```

Передаёт управление Nodes.GenerateKeyArray с аргументами OutNodeIds. Сам вызов записан как отдельная инструкция.

AST · строки 545–548

```
547 Вызывает Nodes.GenerateKeyArray(OutNodeIds)
```

<a id="sym-803671"></a>

## UDisplayClusterConfigurationCluster::GetNode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes.cpp, строка 550 · function

```
UDisplayClusterConfigurationClusterNode * UDisplayClusterConfigurationCluster::GetNode(const FString & NodeId) const
```

AST · строки 550–554

```
552 Объявляет — TObjectPtr<UDisplayClusterConfigurationClusterNode> const* Node = Nodes.Find(NodeId);
553 Возвращает Node ? *Node : nullptr
```

<a id="sym-803672"></a>

## UDisplayClusterConfigurationCluster::GetReferencedMeshNames

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes.cpp, строка 556 · function

```
void UDisplayClusterConfigurationCluster::GetReferencedMeshNames(TArray<FString> & OutMeshNames) const
```

AST · строки 556–567

```
558 Перебор — for (const TPair<FString, TObjectPtr<UDisplayClusterConfigurationClusterNode>>& It : Nodes)
560   Если (It.Value == nullptr)
563     Переходит к следующей итерации — continue;
565   Вызывает It.Value->GetReferencedMeshNames(OutMeshNames)
```

<a id="sym-803673"></a>

## UDisplayClusterConfigurationData::GetReferencedMeshNames

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes.cpp, строка 569 · function

```
void UDisplayClusterConfigurationData::GetReferencedMeshNames(TArray<FString> & OutMeshNames) const
```

AST · строки 569–575

```
571 Если (Cluster != nullptr)
573   Вызывает Cluster->GetReferencedMeshNames(OutMeshNames)
```

<a id="sym-803674"></a>

## UDisplayClusterConfigurationData::GetNumberOfClusterNodes

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes.cpp, строка 577 · function

```
uint32 UDisplayClusterConfigurationData::GetNumberOfClusterNodes() const
```

AST · строки 577–580

```
579 Возвращает Cluster ? static_cast<uint32>(Cluster->Nodes.Num()) : 0
```

<a id="sym-803675"></a>

## UDisplayClusterConfigurationData::GetPrimaryNodeAddress

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes.cpp, строка 582 · function

```
FString UDisplayClusterConfigurationData::GetPrimaryNodeAddress() const
```

AST · строки 582–594

```
584 Если (Cluster)
586   Объявляет — const FString& PrimaryNodeId = Cluster->PrimaryNode.Id;
587   Если (UDisplayClusterConfigurationClusterNode* const PrimaryNode = Cluster->GetNode(PrimaryNodeId))
589     Возвращает PrimaryNode->Host
593 Возвращает FString()
```

<a id="sym-803676"></a>

## UDisplayClusterConfigurationData::CreateNewConfigData

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes.cpp, строка 596 · function

```
UDisplayClusterConfigurationData * UDisplayClusterConfigurationData::CreateNewConfigData(UObject * Owner,EObjectFlags ObjectFlags)
```

AST · строки 596–608

```
598 Объявляет — UDisplayClusterConfigurationData* NewConfigData = NewObject<UDisplayClusterConfigurationData>(Owner ? Owner : GetTransientPackage(), NAME_None, ObjectFlags | RF_ArchetypeObject | RF_Public | RF_Transactional);
601 Записывает в NewConfigData->Scene значение NewObject<UDisplayClusterConfigurationScene>(NewConfigData, NAME_None, RF_ArchetypeObject | RF_Public | RF_Transactional)
604 Записывает в NewConfigData->Cluster значение NewObject<UDisplayClusterConfigurationCluster>(NewConfigData, NAME_None, RF_ArchetypeObject | RF_Public | RF_Transactional)
607 Возвращает NewConfigData
```

<a id="sym-803677"></a>

## UDisplayClusterConfigurationData::PostEditChangeChainProperty

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes.cpp, строка 611 · function

```
void UDisplayClusterConfigurationData::PostEditChangeChainProperty(struct FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 611–698

```
613 Объявляет — auto ChainContainsProperty = [&PropertyChangedEvent](const FName& InPropertyName) { TDoubleLinkedList<FProperty*>::TDoubleLinkedListNode* CurrentNode = PropertyChangedEvent.PropertyChain.GetActiveNode(); while (CurrentNode) { if (FProperty* Property = CurrentNode->GetValue()) { if (Property->GetFName() == InPropertyName) { return true; } } CurrentNode = CurrentNode->GetPrevNode(); } return false; };
632 Объявляет — const FName PropertyName = PropertyChangedEvent.GetPropertyName();
633 Если (PropertyName == GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationUpscalerSettings, MethodName) && ChainContainsProperty(GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationICVFX_StageSettings, OuterViewportUpscalerSettings)))
636   Вызывает Modify()
639   Если (Cluster)
641     Перебор — for (TTuple<FString, TObjectPtr<UDisplayClusterConfigurationClusterNode>>& Node : Cluster->Nodes)
643       Если (!IsValid(Node.Value))
645         Переходит к следующей итерации — continue;
648       Перебор — for (TTuple<FString, TObjectPtr<UDisplayClusterConfigurationViewport>>& Viewport : Node.Value->Viewports)
650         Если (!IsValid(Viewport.Value))
652           Переходит к следующей итерации — continue;
655         Вызывает Viewport.Value->Modify()
657         Записывает в Viewport.Value->RenderSettings.UpscalerSettings.MethodName значение StageSettings.OuterViewportUpscalerSettings.MethodName
658         Записывает в Viewport.Value->RenderSettings.UpscalerSettings.EditingData значение StageSettings.OuterViewportUpscalerSettings.EditingData
659         Вызывает Viewport.Value->RenderSettings.UpscalerSettings.ParameterOverrideGuids.Empty()
664 Иначе
664   Если (ChainContainsProperty(GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationUpscalerSettings, EditingData)) && ChainContainsProperty(GET_MEMBER_NAME_CHECKED(FDisplayClusterConfigurationICVFX_StageSettings, OuterViewportUpscalerSettings)))
667     Вызывает Modify()
670     Если (Cluster)
672       Перебор — for (TTuple<FString, TObjectPtr<UDisplayClusterConfigurationClusterNode>>& Node : Cluster->Nodes)
674         Если (!IsValid(Node.Value))
676           Переходит к следующей итерации — continue;
679         Перебор — for (TTuple<FString, TObjectPtr<UDisplayClusterConfigurationViewport>>& Viewport : Node.Value->Viewports)
681           Если (!IsValid(Viewport.Value))
683             Переходит к следующей итерации — continue;
686           Вызывает Viewport.Value->Modify()
688           Вызывает Viewport.Value->RenderSettings.UpscalerSettings.EditingData.MigrateToNewBagInstanceWithOverrides( StageSettings.OuterViewportUpscalerSettings.EditingData, Viewport.Value->RenderSettings.UpscalerSettings.ParameterOverrideGuids)
697 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-803678"></a>

## UDisplayClusterConfigurationData::PostEditChangeChainProperty::__anonc7aee4bb0102

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes.cpp, строка 614 · function

```
UDisplayClusterConfigurationData::PostEditChangeChainProperty::__anonc7aee4bb0102(const FName& InPropertyName)
```

Лямбда AST · строки 614–630

```
613 Захват лямбды — [&PropertyChangedEvent]
615 Объявляет — TDoubleLinkedList<FProperty*>::TDoubleLinkedListNode* CurrentNode = PropertyChangedEvent.PropertyChain.GetActiveNode();
616 Цикл с условием — while (CurrentNode)
618   Если (FProperty* Property = CurrentNode->GetValue())
620     Если (Property->GetFName() == InPropertyName)
622       Возвращает true
626   Записывает в CurrentNode значение CurrentNode->GetPrevNode()
629 Возвращает false
```

<a id="sym-803679"></a>

## FDisplayClusterConfigurationICVFX_ChromakeyMarkers::FDisplayClusterConfigurationICVFX_ChromakeyMarkers

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes_ICVFX.cpp, строка 16 · function

```
FDisplayClusterConfigurationICVFX_ChromakeyMarkers::FDisplayClusterConfigurationICVFX_ChromakeyMarkers()
```

AST · строки 16–21

```
19 Объявляет — const FString TexturePath = TEXT("/nDisplay/Textures/T_TrackingMarker_A.T_TrackingMarker_A");
20 Записывает в MarkerTileRGBA значение Cast<UTexture2D>(FSoftObjectPath(TexturePath).TryLoad())
```

<a id="sym-803680"></a>

## FDisplayClusterConfigurationICVFX_CameraRenderSettings::FDisplayClusterConfigurationICVFX_CameraRenderSettings

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes_ICVFX.cpp, строка 26 · function

```
FDisplayClusterConfigurationICVFX_CameraRenderSettings::FDisplayClusterConfigurationICVFX_CameraRenderSettings()
```

Выполняет присваивание GenerateMips.bAutoGenerateMips из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 26–30

```
29 Записывает в GenerateMips.bAutoGenerateMips значение true
```

<a id="sym-803681"></a>

## FDisplayClusterConfigurationICVFX_CameraRenderSettings::SetupViewInfo

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes_ICVFX.cpp, строка 32 · function

```
void FDisplayClusterConfigurationICVFX_CameraRenderSettings::SetupViewInfo(const FDisplayClusterConfigurationICVFX_StageSettings & InStageSettings,FMinimalViewInfo & InOutViewInfo) const
```

AST · строки 32–40

```
35 Если (!bUseCameraComponentPostprocess)
37   Записывает в InOutViewInfo.PostProcessSettings значение FPostProcessSettings()
38   Записывает в InOutViewInfo.PostProcessBlendWeight значение 0.0f
```

<a id="sym-803682"></a>

## FDisplayClusterConfigurationICVFX_LightcardCustomOCIO::FindOCIOConfiguration

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes_ICVFX.cpp, строка 45 · function

```
const FOpenColorIOColorConversionSettings * FDisplayClusterConfigurationICVFX_LightcardCustomOCIO::FindOCIOConfiguration(const FString & InViewportId) const
```

AST · строки 45–59

```
50 Перебор — for (const FDisplayClusterConfigurationOCIOProfile& OCIOProfileIt : PerViewportOCIOProfiles)
52   Если (OCIOProfileIt.IsEnabledForObject(InViewportId))
54     Возвращает &OCIOProfileIt.ColorConfiguration
58 Возвращает &AllViewportsOCIOConfiguration.ColorConfiguration
```

<a id="sym-803683"></a>

## FDisplayClusterConfigurationICVFX_ViewportOCIO::FindOCIOConfiguration

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes_ICVFX.cpp, строка 64 · function

```
const FOpenColorIOColorConversionSettings * FDisplayClusterConfigurationICVFX_ViewportOCIO::FindOCIOConfiguration(const FString & InViewportId) const
```

AST · строки 64–81

```
66 Если (AllViewportsOCIOConfiguration.bIsEnabled)
69   Перебор — for (const FDisplayClusterConfigurationOCIOProfile& OCIOProfileIt : PerViewportOCIOProfiles)
71     Если (OCIOProfileIt.IsEnabledForObject(InViewportId))
73       Возвращает &OCIOProfileIt.ColorConfiguration
77   Возвращает &AllViewportsOCIOConfiguration.ColorConfiguration
80 Возвращает nullptr
```

<a id="sym-803684"></a>

## FDisplayClusterConfigurationICVFX_CameraOCIO::FindOCIOConfiguration

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes_ICVFX.cpp, строка 86 · function

```
const FOpenColorIOColorConversionSettings * FDisplayClusterConfigurationICVFX_CameraOCIO::FindOCIOConfiguration(const FString & InClusterNodeId) const
```

AST · строки 86–103

```
88 Если (AllNodesOCIOConfiguration.bIsEnabled)
91   Перебор — for (const FDisplayClusterConfigurationOCIOProfile& OCIOProfileIt : PerNodeOCIOProfiles)
93     Если (OCIOProfileIt.IsEnabledForObject(InClusterNodeId))
95       Возвращает &OCIOProfileIt.ColorConfiguration
99   Возвращает &AllNodesOCIOConfiguration.ColorConfiguration
102 Возвращает nullptr
```

<a id="sym-803685"></a>

## FDisplayClusterConfigurationICVFX_CameraOCIO::IsChromakeyViewportSettingsEqual

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes_ICVFX.cpp, строка 105 · function

```
bool FDisplayClusterConfigurationICVFX_CameraOCIO::IsChromakeyViewportSettingsEqual(const FString & InClusterNodeId1,const FString & InClusterNodeId2) const
```

Возвращает результат IsInnerFrustumViewportSettingsEqual с аргументами InClusterNodeId1, InClusterNodeId2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–108

```
107 Возвращает IsInnerFrustumViewportSettingsEqual(InClusterNodeId1, InClusterNodeId2)
```

<a id="sym-803686"></a>

## FDisplayClusterConfigurationICVFX_CameraOCIO::IsInnerFrustumViewportSettingsEqual

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes_ICVFX.cpp, строка 110 · function

```
bool FDisplayClusterConfigurationICVFX_CameraOCIO::IsInnerFrustumViewportSettingsEqual(const FString & InClusterNodeId1,const FString & InClusterNodeId2) const
```

AST · строки 110–144

```
112 Если (AllNodesOCIOConfiguration.bIsEnabled)
114   Перебор — for (const FDisplayClusterConfigurationOCIOProfile& OCIOProfileIt : PerNodeOCIOProfiles)
116     Если (OCIOProfileIt.bIsEnabled)
118       Объявляет — const FString* CustomNode1 = OCIOProfileIt.ApplyOCIOToObjects.FindByPredicate([ClusterNodeId = InClusterNodeId1](const FString& InClusterNodeId) { return ClusterNodeId.Equals(InClusterNodeId, ESearchCase::IgnoreCase); });
123       Объявляет — const FString* CustomNode2 = OCIOProfileIt.ApplyOCIOToObjects.FindByPredicate([ClusterNodeId = InClusterNodeId2](const FString& InClusterNodeId) { return ClusterNodeId.Equals(InClusterNodeId, ESearchCase::IgnoreCase); });
128       Если (CustomNode1 && CustomNode2)
131         Возвращает true
134       Если (CustomNode1 || CustomNode2)
137         Возвращает false
143 Возвращает true
```

<a id="sym-803687"></a>

## FDisplayClusterConfigurationICVFX_CameraOCIO::IsInnerFrustumViewportSettingsEqual::__anonad1670da0102

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes_ICVFX.cpp, строка 119 · function

```
FDisplayClusterConfigurationICVFX_CameraOCIO::IsInnerFrustumViewportSettingsEqual::__anonad1670da0102(const FString& InClusterNodeId)
```

Лямбда AST · строки 119–121

```
118 Захват лямбды — [ClusterNodeId = InClusterNodeId1]
120 Возвращает ClusterNodeId.Equals(InClusterNodeId, ESearchCase::IgnoreCase)
```

<a id="sym-803688"></a>

## FDisplayClusterConfigurationICVFX_CameraOCIO::IsInnerFrustumViewportSettingsEqual::__anonad1670da0202

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes_ICVFX.cpp, строка 124 · function

```
FDisplayClusterConfigurationICVFX_CameraOCIO::IsInnerFrustumViewportSettingsEqual::__anonad1670da0202(const FString& InClusterNodeId)
```

Лямбда AST · строки 124–126

```
123 Захват лямбды — [ClusterNodeId = InClusterNodeId2]
125 Возвращает ClusterNodeId.Equals(InClusterNodeId, ESearchCase::IgnoreCase)
```

<a id="sym-803689"></a>

## FDisplayClusterConfigurationICVFX_LightcardOCIO::FindOCIOConfiguration

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes_ICVFX.cpp, строка 149 · function

```
const FOpenColorIOColorConversionSettings * FDisplayClusterConfigurationICVFX_LightcardOCIO::FindOCIOConfiguration(const FString & InViewportId,const FDisplayClusterConfigurationICVFX_ViewportOCIO & InViewportOCIO) const
```

AST · строки 149–167

```
151 Выбор ветви — switch (LightcardOCIOMode)
153   Ветка EDisplayClusterConfigurationViewportLightcardOCIOMode::nDisplay
155     Возвращает InViewportOCIO.FindOCIOConfiguration(InViewportId)
157   Ветка EDisplayClusterConfigurationViewportLightcardOCIOMode::Custom
159     Возвращает CustomOCIO.FindOCIOConfiguration(InViewportId)
161   Ветка default
163     Выходит из ближайшего цикла или switch — break;
166 Возвращает nullptr
```

<a id="sym-803690"></a>

## FDisplayClusterConfigurationICVFX_CameraSettings::FDisplayClusterConfigurationICVFX_CameraSettings

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes_ICVFX.cpp, строка 172 · function

```
FDisplayClusterConfigurationICVFX_CameraSettings::FDisplayClusterConfigurationICVFX_CameraSettings()
```

Выполняет присваивание AllNodesColorGrading.bEnableEntireClusterColorGrading из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 172–175

```
174 Записывает в AllNodesColorGrading.bEnableEntireClusterColorGrading значение true
```

<a id="sym-803691"></a>

## FDisplayClusterConfigurationICVFX_CameraSettings::GetExternalCineCameraActor

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes_ICVFX.cpp, строка 177 · function

```
ACineCameraActor * FDisplayClusterConfigurationICVFX_CameraSettings::GetExternalCineCameraActor() const
```

AST · строки 177–186

```
179 Объявляет — ACineCameraActor* ExternalCineCameraActor = ExternalCameraActor.Get();
180 Если (IsValid(ExternalCineCameraActor))
182   Возвращает ExternalCineCameraActor
185 Возвращает nullptr
```

<a id="sym-803692"></a>

## FDisplayClusterConfigurationICVFX_CameraSettings::GetExternalCineCameraComponent

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes_ICVFX.cpp, строка 188 · function

```
UCineCameraComponent * FDisplayClusterConfigurationICVFX_CameraSettings::GetExternalCineCameraComponent() const
```

AST · строки 188–200

```
190 Если (ACineCameraActor* ExternalCineCameraActor = GetExternalCineCameraActor())
192   Объявляет — UCineCameraComponent* ExternalCineCameraComponent = ExternalCineCameraActor->GetCineCameraComponent();
193   Если (IsValid(ExternalCineCameraComponent))
195     Возвращает ExternalCineCameraComponent
199 Возвращает nullptr
```

<a id="sym-803693"></a>

## FDisplayClusterConfigurationICVFX_CameraSettings::IsICVFXEnabled

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes_ICVFX.cpp, строка 202 · function

```
bool FDisplayClusterConfigurationICVFX_CameraSettings::IsICVFXEnabled(const UDisplayClusterConfigurationData & InConfigurationData,const FString & InClusterNodeId) const
```

AST · строки 202–206

```
205 Возвращает bEnable
```

<a id="sym-803694"></a>

## FDisplayClusterConfigurationICVFX_CameraSettings::FindInnerFrustumOCIOConfiguration

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes_ICVFX.cpp, строка 208 · function

```
const FOpenColorIOColorConversionSettings * FDisplayClusterConfigurationICVFX_CameraSettings::FindInnerFrustumOCIOConfiguration(const FString & InClusterNodeId) const
```

Возвращает результат CameraOCIO.FindOCIOConfiguration с аргументами InClusterNodeId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 208–211

```
210 Возвращает CameraOCIO.FindOCIOConfiguration(InClusterNodeId)
```

<a id="sym-803695"></a>

## FDisplayClusterConfigurationICVFX_CameraSettings::FindChromakeyOCIOConfiguration

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes_ICVFX.cpp, строка 213 · function

```
const FOpenColorIOColorConversionSettings * FDisplayClusterConfigurationICVFX_CameraSettings::FindChromakeyOCIOConfiguration(const FString & InClusterNodeId) const
```

Возвращает результат CameraOCIO.FindOCIOConfiguration с аргументами InClusterNodeId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 213–217

```
216 Возвращает CameraOCIO.FindOCIOConfiguration(InClusterNodeId)
```

<a id="sym-803696"></a>

## FDisplayClusterConfigurationICVFX_CameraSettings::IsInnerFrustumViewportSettingsEqual

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes_ICVFX.cpp, строка 219 · function

```
bool FDisplayClusterConfigurationICVFX_CameraSettings::IsInnerFrustumViewportSettingsEqual(const FString & InClusterNodeId1,const FString & InClusterNodeId2) const
```

Возвращает результат CameraOCIO.IsInnerFrustumViewportSettingsEqual с аргументами InClusterNodeId1, InClusterNodeId2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 219–222

```
221 Возвращает CameraOCIO.IsInnerFrustumViewportSettingsEqual(InClusterNodeId1, InClusterNodeId2)
```

<a id="sym-803697"></a>

## FDisplayClusterConfigurationICVFX_CameraSettings::IsChromakeyViewportSettingsEqual

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes_ICVFX.cpp, строка 224 · function

```
bool FDisplayClusterConfigurationICVFX_CameraSettings::IsChromakeyViewportSettingsEqual(const FString & InClusterNodeId1,const FString & InClusterNodeId2) const
```

Возвращает результат CameraOCIO.IsChromakeyViewportSettingsEqual с аргументами InClusterNodeId1, InClusterNodeId2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 224–227

```
226 Возвращает CameraOCIO.IsChromakeyViewportSettingsEqual(InClusterNodeId1, InClusterNodeId2)
```

<a id="sym-803698"></a>

## FDisplayClusterConfigurationICVFX_CameraSettings::GetCameraBufferRatio

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes_ICVFX.cpp, строка 229 · function

```
float FDisplayClusterConfigurationICVFX_CameraSettings::GetCameraBufferRatio(const FDisplayClusterConfigurationICVFX_StageSettings & InStageSettings) const
```

AST · строки 229–232

```
231 Возвращает BufferRatio
```

<a id="sym-803699"></a>

## FDisplayClusterConfigurationICVFX_CameraSettings::GetCameraUpscalerSettings

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes_ICVFX.cpp, строка 234 · function

```
void FDisplayClusterConfigurationICVFX_CameraSettings::GetCameraUpscalerSettings(const FDisplayClusterConfigurationICVFX_StageSettings & InStageSettings,FDisplayClusterUpscalerSettings & OutUpscalerSettings) const
```

Передаёт управление UpscalerSettings.GetUpscalerSettings с аргументами  &InStageSettings.GlobalInnerFrustumUpscalerSettings, OutUpscalerSettings. Сам вызов записан как отдельная инструкция.

AST · строки 234–239

```
236 Вызывает UpscalerSettings.GetUpscalerSettings( &InStageSettings.GlobalInnerFrustumUpscalerSettings, OutUpscalerSettings)
```

<a id="sym-803700"></a>

## FDisplayClusterConfigurationICVFX_CameraSettings::SetupViewInfo

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes_ICVFX.cpp, строка 241 · function

```
void FDisplayClusterConfigurationICVFX_CameraSettings::SetupViewInfo(const FDisplayClusterConfigurationICVFX_StageSettings & InStageSettings,FMinimalViewInfo & InOutViewInfo)
```

AST · строки 241–246

```
243 Вызывает RenderSettings.SetupViewInfo(InStageSettings, InOutViewInfo)
244 Вызывает CustomFrustum.SetupViewInfo(InStageSettings, *this, InOutViewInfo)
245 Вызывает CameraMotionBlur.SetupViewInfo(InStageSettings, InOutViewInfo)
```

<a id="sym-803701"></a>

## FDisplayClusterConfigurationICVFX_StageSettings::FindViewportOCIOConfiguration

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes_ICVFX.cpp, строка 251 · function

```
const FOpenColorIOColorConversionSettings * FDisplayClusterConfigurationICVFX_StageSettings::FindViewportOCIOConfiguration(const FString & InViewportId) const
```

Возвращает результат ViewportOCIO.FindOCIOConfiguration с аргументами InViewportId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 251–254

```
253 Возвращает ViewportOCIO.FindOCIOConfiguration(InViewportId)
```

<a id="sym-803702"></a>

## FDisplayClusterConfigurationICVFX_StageSettings::FindLightcardOCIOConfiguration

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes_ICVFX.cpp, строка 256 · function

```
const FOpenColorIOColorConversionSettings * FDisplayClusterConfigurationICVFX_StageSettings::FindLightcardOCIOConfiguration(const FString & InViewportId) const
```

Возвращает результат Lightcard.LightcardOCIO.FindOCIOConfiguration с аргументами InViewportId, ViewportOCIO. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 256–259

```
258 Возвращает Lightcard.LightcardOCIO.FindOCIOConfiguration(InViewportId, ViewportOCIO)
```

<a id="sym-803703"></a>

## FDisplayClusterConfigurationICVFX_StageSettings::GetCameraOverlappingRenderMode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes_ICVFX.cpp, строка 261 · function

```
EDisplayClusterShaderParametersICVFX_CameraOverlappingRenderMode FDisplayClusterConfigurationICVFX_StageSettings::GetCameraOverlappingRenderMode() const
```

AST · строки 261–269

```
263 Если (bEnableInnerFrustumChromakeyOverlap)
265   Возвращает EDisplayClusterShaderParametersICVFX_CameraOverlappingRenderMode::FinalPass
268 Возвращает EDisplayClusterShaderParametersICVFX_CameraOverlappingRenderMode::None
```

<a id="sym-803704"></a>

## FDisplayClusterConfigurationICVFX_ChromakeySettings::GetChromakeyType

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes_ICVFX.cpp, строка 274 · function

```
EDisplayClusterShaderParametersICVFX_ChromakeySource FDisplayClusterConfigurationICVFX_ChromakeySettings::GetChromakeyType(const FDisplayClusterConfigurationICVFX_StageSettings & InStageSettings) const
```

AST · строки 274–295

```
276 Если (bEnable)
278   Выбор ветви — switch (ChromakeyType)
280     Ветка EDisplayClusterConfigurationICVFX_ChromakeyType::InnerFrustum
281       Возвращает EDisplayClusterShaderParametersICVFX_ChromakeySource::FrameColor
283     Ветка EDisplayClusterConfigurationICVFX_ChromakeyType::CustomChromakey
284       Возвращает EDisplayClusterShaderParametersICVFX_ChromakeySource::ChromakeyLayers
286     Ветка EDisplayClusterConfigurationICVFX_ChromakeyType::Disabled
287       Возвращает EDisplayClusterShaderParametersICVFX_ChromakeySource::Default
289     Ветка default
290       Выходит из ближайшего цикла или switch — break;
294 Возвращает EDisplayClusterShaderParametersICVFX_ChromakeySource::Disabled
```

<a id="sym-803705"></a>

## FDisplayClusterConfigurationICVFX_ChromakeySettings::GetWritableChromakeyRenderSettings

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes_ICVFX.cpp, строка 297 · function

```
FDisplayClusterConfigurationICVFX_ChromakeyRenderSettings * FDisplayClusterConfigurationICVFX_ChromakeySettings::GetWritableChromakeyRenderSettings(const FDisplayClusterConfigurationICVFX_StageSettings & InStageSettings)
```

Применяет унарный оператор & к ChromakeyRenderTexture и возвращает результат.

AST · строки 297–301

```
300 Возвращает &ChromakeyRenderTexture
```

<a id="sym-803706"></a>

## FDisplayClusterConfigurationICVFX_ChromakeySettings::GetChromakeyRenderSettings

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes_ICVFX.cpp, строка 303 · function

```
const FDisplayClusterConfigurationICVFX_ChromakeyRenderSettings * FDisplayClusterConfigurationICVFX_ChromakeySettings::GetChromakeyRenderSettings(const FDisplayClusterConfigurationICVFX_StageSettings & InStageSettings) const
```

Применяет унарный оператор & к ChromakeyRenderTexture и возвращает результат.

AST · строки 303–307

```
306 Возвращает &ChromakeyRenderTexture
```

<a id="sym-803707"></a>

## FDisplayClusterConfigurationICVFX_ChromakeySettings::GetChromakeyColor

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes_ICVFX.cpp, строка 309 · function

```
const FLinearColor & FDisplayClusterConfigurationICVFX_ChromakeySettings::GetChromakeyColor(const FDisplayClusterConfigurationICVFX_StageSettings & InStageSettings) const
```

Границы Ctags · строки 309–323

```
311 Выбор ветви — switch(ChromakeySettingsSource)
313   Ветка EDisplayClusterConfigurationICVFX_ChromakeySettingsSource::Viewport
315     Возвращает InStageSettings.GlobalChromakey.ChromakeyColor
317   Ветка default
318     Выходит из ближайшего цикла или switch — break;
322 Возвращает ChromakeyColor
```

<a id="sym-803708"></a>

## FDisplayClusterConfigurationICVFX_ChromakeySettings::GetOverlapChromakeyColor

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes_ICVFX.cpp, строка 325 · function

```
const FLinearColor & FDisplayClusterConfigurationICVFX_ChromakeySettings::GetOverlapChromakeyColor(const FDisplayClusterConfigurationICVFX_StageSettings & InStageSettings) const
```

Границы Ctags · строки 325–331

```
330 Возвращает InStageSettings.GlobalChromakey.ChromakeyColor
```

<a id="sym-803709"></a>

## FDisplayClusterConfigurationICVFX_ChromakeySettings::ImplGetChromakeyMarkers

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes_ICVFX.cpp, строка 333 · function

```
const FDisplayClusterConfigurationICVFX_ChromakeyMarkers * FDisplayClusterConfigurationICVFX_ChromakeySettings::ImplGetChromakeyMarkers(const FDisplayClusterConfigurationICVFX_ChromakeyMarkers * InValue) const
```

AST · строки 333–343

```
336 Если (!InValue || !InValue->bEnable || InValue->MarkerTileRGBA == nullptr)
338   Возвращает nullptr
342 Возвращает InValue
```

<a id="sym-803710"></a>

## FDisplayClusterConfigurationICVFX_ChromakeySettings::GetChromakeyMarkers

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes_ICVFX.cpp, строка 345 · function

```
const FDisplayClusterConfigurationICVFX_ChromakeyMarkers * FDisplayClusterConfigurationICVFX_ChromakeySettings::GetChromakeyMarkers(const FDisplayClusterConfigurationICVFX_StageSettings & InStageSettings) const
```

AST · строки 345–359

```
347 Выбор ветви — switch (ChromakeySettingsSource)
349   Ветка EDisplayClusterConfigurationICVFX_ChromakeySettingsSource::Viewport
351     Возвращает ImplGetChromakeyMarkers(&InStageSettings.GlobalChromakey.ChromakeyMarkers)
353   Ветка default
354     Выходит из ближайшего цикла или switch — break;
358 Возвращает ImplGetChromakeyMarkers(&ChromakeyMarkers)
```

<a id="sym-803711"></a>

## FDisplayClusterConfigurationICVFX_ChromakeySettings::GetOverlapChromakeyMarkers

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes_ICVFX.cpp, строка 361 · function

```
const FDisplayClusterConfigurationICVFX_ChromakeyMarkers * FDisplayClusterConfigurationICVFX_ChromakeySettings::GetOverlapChromakeyMarkers(const FDisplayClusterConfigurationICVFX_StageSettings & InStageSettings) const
```

AST · строки 361–368

```
364 Объявляет — FDisplayClusterConfigurationICVFX_ChromakeyMarkers const* OutChromakeyMarkers = &InStageSettings.GlobalChromakey.ChromakeyMarkers;
367 Возвращает ImplGetChromakeyMarkers(OutChromakeyMarkers)
```

<a id="sym-803712"></a>

## FDisplayClusterConfigurationICVFX_VisibilityList::IsVisibilityListValid

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes_ICVFX.cpp, строка 373 · function

```
bool FDisplayClusterConfigurationICVFX_VisibilityList::IsVisibilityListValid() const
```

AST · строки 373–408

```
375 Перебор — for (const FString& ComponentNameIt : RootActorComponentNames)
377   Если (!ComponentNameIt.IsEmpty())
379     Возвращает true
383 Перебор — for (const TSoftObjectPtr<AActor>& ActorSOPtrIt : Actors)
385   Если (ActorSOPtrIt.IsValid())
387     Возвращает true
391 Перебор — for (const FActorLayer& ActorLayerIt : ActorLayers)
393   Если (!ActorLayerIt.Name.IsNone())
395     Возвращает true
399 Перебор — for (const TSoftObjectPtr<AActor>& AutoAddedActor : AutoAddedActors)
401   Если (AutoAddedActor.IsValid())
403     Возвращает true
407 Возвращает false
```

<a id="sym-803713"></a>

## FDisplayClusterConfigurationICVFX_LightcardSettings::ShouldUseLightCard

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes_ICVFX.cpp, строка 413 · function

```
bool FDisplayClusterConfigurationICVFX_LightcardSettings::ShouldUseLightCard(const FDisplayClusterConfigurationICVFX_StageSettings & InStageSettings) const
```

AST · строки 413–432

```
415 Если (!bEnable)
418   Возвращает false
421 Если (RenderSettings.Replace.bAllowReplace)
423   Если (RenderSettings.Replace.SourceTexture == nullptr)
426     Возвращает false
431 Возвращает ShowOnlyList.IsVisibilityListValid()
```

<a id="sym-803714"></a>

## FDisplayClusterConfigurationICVFX_LightcardSettings::ShouldUseUVLightCard

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes_ICVFX.cpp, строка 434 · function

```
bool FDisplayClusterConfigurationICVFX_LightcardSettings::ShouldUseUVLightCard(const FDisplayClusterConfigurationICVFX_StageSettings & InStageSettings) const
```

Возвращает результат ShouldUseLightCard с аргументами InStageSettings. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 434–438

```
437 Возвращает ShouldUseLightCard(InStageSettings)
```

<a id="sym-803715"></a>

## FDisplayClusterConfigurationICVFX_LightcardSettings::GetLightCardRenderModeOverride

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes_ICVFX.cpp, строка 440 · function

```
EDisplayClusterShaderParametersICVFX_LightCardRenderMode FDisplayClusterConfigurationICVFX_LightcardSettings::GetLightCardRenderModeOverride(const UDisplayClusterConfigurationViewport * InViewportConfiguration) const
```

AST · строки 440–465

```
442 Если (!bEnable || (InViewportConfiguration && !InViewportConfiguration->ICVFX.bAllowICVFX))
445   Возвращает EDisplayClusterShaderParametersICVFX_LightCardRenderMode::None
448 Если (InViewportConfiguration && InViewportConfiguration->ICVFX.LightcardRenderMode != EDisplayClusterConfigurationICVFX_OverrideLightcardRenderMode::Default)
451   Выбор ветви — switch (InViewportConfiguration->ICVFX.LightcardRenderMode)
453     Ветка EDisplayClusterConfigurationICVFX_OverrideLightcardRenderMode::Over
454       Возвращает EDisplayClusterShaderParametersICVFX_LightCardRenderMode::Over
456     Ветка EDisplayClusterConfigurationICVFX_OverrideLightcardRenderMode::Under
457       Возвращает EDisplayClusterShaderParametersICVFX_LightCardRenderMode::Under
459     Ветка default
460       Выходит из ближайшего цикла или switch — break;
464 Возвращает EDisplayClusterShaderParametersICVFX_LightCardRenderMode::None
```

<a id="sym-803716"></a>

## FDisplayClusterConfigurationICVFX_LightcardSettings::GetLightCardRenderMode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes_ICVFX.cpp, строка 467 · function

```
EDisplayClusterShaderParametersICVFX_LightCardRenderMode FDisplayClusterConfigurationICVFX_LightcardSettings::GetLightCardRenderMode(const EDisplayClusterConfigurationICVFX_PerLightcardRenderMode InPerLightcardRenderMode,const UDisplayClusterConfigurationViewport * InViewportConfiguration) const
```

AST · строки 467–518

```
469 Если (!bEnable || (InViewportConfiguration && !InViewportConfiguration->ICVFX.bAllowICVFX))
472   Возвращает EDisplayClusterShaderParametersICVFX_LightCardRenderMode::None
475 Если (InViewportConfiguration && InViewportConfiguration->ICVFX.LightcardRenderMode != EDisplayClusterConfigurationICVFX_OverrideLightcardRenderMode::Default)
478   Выбор ветви — switch (InViewportConfiguration->ICVFX.LightcardRenderMode)
480     Ветка EDisplayClusterConfigurationICVFX_OverrideLightcardRenderMode::Over
481       Возвращает EDisplayClusterShaderParametersICVFX_LightCardRenderMode::Over
483     Ветка EDisplayClusterConfigurationICVFX_OverrideLightcardRenderMode::Under
484       Возвращает EDisplayClusterShaderParametersICVFX_LightCardRenderMode::Under
486     Ветка default
487       Выходит из ближайшего цикла или switch — break;
490   Возвращает EDisplayClusterShaderParametersICVFX_LightCardRenderMode::None
494 Выбор ветви — switch (InPerLightcardRenderMode)
496   Ветка EDisplayClusterConfigurationICVFX_PerLightcardRenderMode::Under
497     Возвращает EDisplayClusterShaderParametersICVFX_LightCardRenderMode::Under
499   Ветка EDisplayClusterConfigurationICVFX_PerLightcardRenderMode::Over
500     Возвращает EDisplayClusterShaderParametersICVFX_LightCardRenderMode::Over
502   Ветка default
503     Выходит из ближайшего цикла или switch — break;
507 Выбор ветви — switch (Blendingmode)
509   Ветка EDisplayClusterConfigurationICVFX_LightcardRenderMode::Under
510     Возвращает EDisplayClusterShaderParametersICVFX_LightCardRenderMode::Under
512   Ветка default
513     Выходит из ближайшего цикла или switch — break;
514 Операция — ;
517 Возвращает EDisplayClusterShaderParametersICVFX_LightCardRenderMode::Over
```

<a id="sym-803717"></a>

## FDisplayClusterConfigurationICVFX_ChromakeyRenderSettings::ShouldUseChromakeyViewport

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes_ICVFX.cpp, строка 523 · function

```
bool FDisplayClusterConfigurationICVFX_ChromakeyRenderSettings::ShouldUseChromakeyViewport(const FDisplayClusterConfigurationICVFX_StageSettings & InStageSettings) const
```

AST · строки 523–536

```
525 Если (Replace.bAllowReplace)
527   Если (Replace.SourceTexture == nullptr)
530     Возвращает false
535 Возвращает ShowOnlyList.IsVisibilityListValid()
```

<a id="sym-803718"></a>

## FDisplayClusterConfigurationICVFX_CameraDepthOfField::UpdateDynamicCompensationLUT

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes_ICVFX.cpp, строка 538 · function

```
void FDisplayClusterConfigurationICVFX_CameraDepthOfField::UpdateDynamicCompensationLUT()
```

AST · строки 538–577

```
540 Вызывает CompensationLUT.LoadSynchronous()
541 Если (CompensationLUT)
543   Объявляет — FSharedImageConstRef CPUTextureRef = CompensationLUT->GetCPUCopy();
544   Если (CPUTextureRef.IsValid() && CPUTextureRef->Format == ERawImageFormat::R32F)
546     Объявляет — TArrayView64<const float> SrcPixels = CPUTextureRef->AsR32F();
547     Объявляет — TArray64<FFloat16> DestPixels;
548     Вызывает DestPixels.AddZeroed(SrcPixels.Num())
550     Цикл — for (int32 Index = 0; Index < SrcPixels.Num(); ++Index)
557       Объявляет — const float ObjectCoC = Index / 32.0f + 1;
558       Объявляет — const float Offset = SrcPixels[Index];
559       Объявляет — const float ScaledOffset = (1 - DepthOfFieldGain) * ObjectCoC + DepthOfFieldGain * Offset;
560       Записывает в DestPixels[Index] значение ScaledOffset
563     Объявляет — TArrayView<uint8> PixelsView((uint8*)DestPixels.GetData(), int64(DestPixels.Num() * sizeof(FFloat16)));
567     Если (UTexture2D* NewTexture = UTexture2D::CreateTransient(CPUTextureRef->GetWidth(), CPUTextureRef->GetHeight(), PF_R16F, NAME_None, PixelsView))
569       Записывает в DynamicCompensationLUT значение NewTexture
570       Записывает в DynamicCompensationLUT->SRGB значение 0
571       Завершает вызов без значения
576 Записывает в DynamicCompensationLUT значение nullptr
```

<a id="sym-803719"></a>

## FDisplayClusterConfigurationICVFX_CameraCustomFrustum::SetupViewInfo

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes_ICVFX.cpp, строка 579 · function

```
void FDisplayClusterConfigurationICVFX_CameraCustomFrustum::SetupViewInfo(const FDisplayClusterConfigurationICVFX_StageSettings & InStageSettings,const FDisplayClusterConfigurationICVFX_CameraSettings & InCameraSettings,FMinimalViewInfo & InOutViewInfo) const
```

AST · строки 579–583

```
580 Пустое тело функции.
```

<a id="sym-803720"></a>

## FDisplayClusterConfigurationICVFX_CameraCustomFrustum::GetCameraFieldOfViewMultiplier

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes_ICVFX.cpp, строка 585 · function

```
float FDisplayClusterConfigurationICVFX_CameraCustomFrustum::GetCameraFieldOfViewMultiplier(const FDisplayClusterConfigurationICVFX_StageSettings & InStageSettings) const
```

AST · строки 585–593

```
587 Если (bEnable)
589   Возвращает FieldOfViewMultiplier
592 Возвращает 1.f
```

<a id="sym-803721"></a>

## FDisplayClusterConfigurationICVFX_CameraCustomFrustum::GetCameraAdaptResolutionRatio

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes_ICVFX.cpp, строка 595 · function

```
float FDisplayClusterConfigurationICVFX_CameraCustomFrustum::GetCameraAdaptResolutionRatio(const FDisplayClusterConfigurationICVFX_StageSettings & InStageSettings) const
```

AST · строки 595–604

```
597 Если (bAdaptResolution)
599   Возвращает GetCameraFieldOfViewMultiplier(InStageSettings)
603 Возвращает 1.f
```

<a id="sym-803722"></a>

## FDisplayClusterConfigurationICVFX_CameraMotionBlur::SetupViewInfo

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes_ICVFX.cpp, строка 606 · function

```
void FDisplayClusterConfigurationICVFX_CameraMotionBlur::SetupViewInfo(const FDisplayClusterConfigurationICVFX_StageSettings & InStageSettings,FMinimalViewInfo & InOutViewInfo) const
```

AST · строки 606–623

```
609 Если (MotionBlurPPS.bReplaceEnable)
612   Записывает в InOutViewInfo.PostProcessBlendWeight значение 1.0f
614   Записывает в InOutViewInfo.PostProcessSettings.MotionBlurAmount значение MotionBlurPPS.MotionBlurAmount
615   Записывает в InOutViewInfo.PostProcessSettings.bOverride_MotionBlurAmount значение true
617   Записывает в InOutViewInfo.PostProcessSettings.MotionBlurMax значение MotionBlurPPS.MotionBlurMax
618   Записывает в InOutViewInfo.PostProcessSettings.bOverride_MotionBlurMax значение true
620   Записывает в InOutViewInfo.PostProcessSettings.MotionBlurPerObjectSize значение MotionBlurPPS.MotionBlurPerObjectSize
621   Записывает в InOutViewInfo.PostProcessSettings.bOverride_MotionBlurPerObjectSize значение true
```

<a id="sym-803723"></a>

## FDisplayClusterConfigurationICVFX_CameraDepthOfField::GetCompensationLUT

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes_ICVFX.cpp, строка 628 · function

```
UTexture2D * FDisplayClusterConfigurationICVFX_CameraDepthOfField::GetCompensationLUT(const FDisplayClusterConfigurationICVFX_StageSettings & InStageSettings) const
```

AST · строки 628–641

```
630 Если (DynamicCompensationLUT)
632   Возвращает ToRawPtr(DynamicCompensationLUT)
635 Если (CompensationLUT.IsValid())
637   Возвращает CompensationLUT.Get()
640 Возвращает nullptr
```

<a id="sym-803724"></a>

## FDisplayClusterConfigurationMediaNodeBackbuffer::IsMediaOutputAssigned

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes_Media.cpp, строка 9 · function

```
bool FDisplayClusterConfigurationMediaNodeBackbuffer::IsMediaOutputAssigned() const
```

AST · строки 9–27

```
12 Объявляет — bool bAnyMediaAssigned = MediaOutputs.ContainsByPredicate([](const FDisplayClusterConfigurationMediaOutput& Item) { return IsValid(Item.MediaOutput); });
18 Если (!bAnyMediaAssigned)
20   Записывает в bAnyMediaAssigned значение TiledMediaOutputs.ContainsByPredicate([](const FDisplayClusterConfigurationMediaUniformTileOutput& Item) { return IsValid(Item.MediaOutput); })
26 Возвращает bAnyMediaAssigned
```

<a id="sym-803725"></a>

## FDisplayClusterConfigurationMediaNodeBackbuffer::IsMediaOutputAssigned::__anon67bd37da0102

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes_Media.cpp, строка 13 · function

```
FDisplayClusterConfigurationMediaNodeBackbuffer::IsMediaOutputAssigned::__anon67bd37da0102(const FDisplayClusterConfigurationMediaOutput& Item)
```

Лямбда AST · строки 13–15

```
12 Захват лямбды — []
14 Возвращает IsValid(Item.MediaOutput)
```

<a id="sym-803726"></a>

## FDisplayClusterConfigurationMediaNodeBackbuffer::IsMediaOutputAssigned::__anon67bd37da0202

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes_Media.cpp, строка 21 · function

```
FDisplayClusterConfigurationMediaNodeBackbuffer::IsMediaOutputAssigned::__anon67bd37da0202(const FDisplayClusterConfigurationMediaUniformTileOutput& Item)
```

Лямбда AST · строки 21–23

```
20 Захват лямбды — []
22 Возвращает IsValid(Item.MediaOutput)
```

<a id="sym-803727"></a>

## FDisplayClusterConfigurationMediaViewport::IsMediaInputAssigned

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes_Media.cpp, строка 33 · function

```
bool FDisplayClusterConfigurationMediaViewport::IsMediaInputAssigned() const
```

Возвращает результат IsValid с аргументами MediaInput.MediaSource. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает IsValid(MediaInput.MediaSource)
```

<a id="sym-803728"></a>

## FDisplayClusterConfigurationMediaViewport::IsMediaOutputAssigned

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes_Media.cpp, строка 38 · function

```
bool FDisplayClusterConfigurationMediaViewport::IsMediaOutputAssigned() const
```

AST · строки 38–47

```
41 Объявляет — const bool bAnyMediaAssigned = MediaOutputs.ContainsByPredicate([](const FDisplayClusterConfigurationMediaOutput& Item) { return IsValid(Item.MediaOutput); });
46 Возвращает bAnyMediaAssigned
```

<a id="sym-803729"></a>

## FDisplayClusterConfigurationMediaViewport::IsMediaOutputAssigned::__anon67bd37da0302

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes_Media.cpp, строка 42 · function

```
FDisplayClusterConfigurationMediaViewport::IsMediaOutputAssigned::__anon67bd37da0302(const FDisplayClusterConfigurationMediaOutput& Item)
```

Лямбда AST · строки 42–44

```
41 Захват лямбды — []
43 Возвращает IsValid(Item.MediaOutput)
```

<a id="sym-803730"></a>

## FDisplayClusterConfigurationMediaICVFX::ShouldMediaICVFXSplitIntoTiles

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes_Media.cpp, строка 53 · function

```
bool FDisplayClusterConfigurationMediaICVFX::ShouldMediaICVFXSplitIntoTiles() const
```

AST · строки 53–75

```
56 Если (!bEnable)
58   Возвращает false
62 Если (SplitType != EDisplayClusterConfigurationMediaSplitType::UniformTiles)
64   Возвращает false
68 Если (!FDisplayClusterConfigurationTile_Settings::IsValid(TiledSplitLayout))
70   Возвращает false
74 Возвращает true
```

<a id="sym-803731"></a>

## FDisplayClusterConfigurationMediaICVFX::GetMediaICVFXTileFlags

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes_Media.cpp, строка 77 · function

```
EDisplayClusterViewportTileFlags FDisplayClusterConfigurationMediaICVFX::GetMediaICVFXTileFlags(const FString & NodeId) const
```

AST · строки 77–93

```
80 Объявляет — const bool bAllowRenderUnbound = ClusterNodesToRenderUnboundTiles.ItemNames.ContainsByPredicate([&NodeId](const FString& Item) { return NodeId.Equals(Item, ESearchCase::IgnoreCase); });
86 Объявляет — EDisplayClusterViewportTileFlags OutTileFlags = EDisplayClusterViewportTileFlags::None;
87 Если (bAllowRenderUnbound)
89   Обновляет OutTileFlags операцией |= с EDisplayClusterViewportTileFlags::AllowUnboundRender
92 Возвращает OutTileFlags
```

<a id="sym-803732"></a>

## FDisplayClusterConfigurationMediaICVFX::GetMediaICVFXTileFlags::__anon67bd37da0402

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes_Media.cpp, строка 81 · function

```
FDisplayClusterConfigurationMediaICVFX::GetMediaICVFXTileFlags::__anon67bd37da0402(const FString& Item)
```

Лямбда AST · строки 81–83

```
80 Захват лямбды — [&NodeId]
82 Возвращает NodeId.Equals(Item, ESearchCase::IgnoreCase)
```

<a id="sym-803733"></a>

## FDisplayClusterConfigurationMediaICVFX::HasAnyMediaInputAssigned

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes_Media.cpp, строка 95 · function

```
bool FDisplayClusterConfigurationMediaICVFX::HasAnyMediaInputAssigned(const FString & NodeId,EDisplayClusterConfigurationMediaSplitType InSplitType) const
```

AST · строки 95–127

```
98 Если (SplitType != InSplitType)
100   Возвращает false
103 Если (InSplitType == EDisplayClusterConfigurationMediaSplitType::FullFrame)
105   Объявляет — const bool bHasInput = IsValid(GetMediaSource(NodeId));
106   Возвращает bHasInput
108 Иначе
108   Если (InSplitType == EDisplayClusterConfigurationMediaSplitType::UniformTiles)
110     Объявляет — TArray<FDisplayClusterConfigurationMediaUniformTileInput> InputTiles;
111     Вызывает GetMediaInputTiles(NodeId, InputTiles)
114     Объявляет — const bool bFoundInputTile = InputTiles.ContainsByPredicate([](const FDisplayClusterConfigurationMediaUniformTileInput& Tile) { return IsValid(Tile.MediaSource); });
119     Возвращает bFoundInputTile
121   Иначе
123     Вызывает checkNoEntry()
126 Возвращает false
```

<a id="sym-803734"></a>

## FDisplayClusterConfigurationMediaICVFX::HasAnyMediaInputAssigned::__anon67bd37da0502

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes_Media.cpp, строка 115 · function

```
FDisplayClusterConfigurationMediaICVFX::HasAnyMediaInputAssigned::__anon67bd37da0502(const FDisplayClusterConfigurationMediaUniformTileInput& Tile)
```

Лямбда AST · строки 115–117

```
114 Захват лямбды — []
116 Возвращает IsValid(Tile.MediaSource)
```

<a id="sym-803735"></a>

## FDisplayClusterConfigurationMediaICVFX::HasAnyMediaOutputAssigned

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes_Media.cpp, строка 129 · function

```
bool FDisplayClusterConfigurationMediaICVFX::HasAnyMediaOutputAssigned(const FString & NodeId,EDisplayClusterConfigurationMediaSplitType InSplitType) const
```

AST · строки 129–165

```
131 Если (SplitType != InSplitType)
133   Возвращает false
136 Если (InSplitType == EDisplayClusterConfigurationMediaSplitType::FullFrame)
138   Объявляет — const TArray<FDisplayClusterConfigurationMediaOutputGroup> NodeOutputGroups = GetMediaOutputGroups(NodeId);
140   Объявляет — const bool bFoundOutput = NodeOutputGroups.ContainsByPredicate([](const FDisplayClusterConfigurationMediaOutputGroup& OutputGroup) { return IsValid(OutputGroup.MediaOutput); });
145   Возвращает bFoundOutput
147 Иначе
147   Если (InSplitType == EDisplayClusterConfigurationMediaSplitType::UniformTiles)
149     Объявляет — TArray<FDisplayClusterConfigurationMediaUniformTileOutput> OutputTiles;
150     Вызывает GetMediaOutputTiles(NodeId, OutputTiles)
152     Объявляет — const bool bFoundOutputTile = OutputTiles.ContainsByPredicate([](const FDisplayClusterConfigurationMediaUniformTileOutput& Tile) { return IsValid(Tile.MediaOutput); });
157     Возвращает bFoundOutputTile
159   Иначе
161     Вызывает checkNoEntry()
164 Возвращает false
```

<a id="sym-803736"></a>

## FDisplayClusterConfigurationMediaICVFX::HasAnyMediaOutputAssigned::__anon67bd37da0602

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes_Media.cpp, строка 141 · function

```
FDisplayClusterConfigurationMediaICVFX::HasAnyMediaOutputAssigned::__anon67bd37da0602(const FDisplayClusterConfigurationMediaOutputGroup& OutputGroup)
```

Лямбда AST · строки 141–143

```
140 Захват лямбды — []
142 Возвращает IsValid(OutputGroup.MediaOutput)
```

<a id="sym-803737"></a>

## FDisplayClusterConfigurationMediaICVFX::HasAnyMediaOutputAssigned::__anon67bd37da0702

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes_Media.cpp, строка 153 · function

```
FDisplayClusterConfigurationMediaICVFX::HasAnyMediaOutputAssigned::__anon67bd37da0702(const FDisplayClusterConfigurationMediaUniformTileOutput& Tile)
```

Лямбда AST · строки 153–155

```
152 Захват лямбды — []
154 Возвращает IsValid(Tile.MediaOutput)
```

<a id="sym-803738"></a>

## FDisplayClusterConfigurationMediaICVFX::GetMediaSource

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes_Media.cpp, строка 168 · function

```
UMediaSource * FDisplayClusterConfigurationMediaICVFX::GetMediaSource(const FString & NodeId) const
```

AST · строки 168–190

```
170 Если (SplitType != EDisplayClusterConfigurationMediaSplitType::FullFrame)
172   Возвращает nullptr
176 Объявляет — const FDisplayClusterConfigurationMediaInputGroup* const FoundGroup = MediaInputGroups.FindByPredicate([&NodeId](const FDisplayClusterConfigurationMediaInputGroup& MediaInputGroup) { return MediaInputGroup.ClusterNodes.ItemNames.ContainsByPredicate([&NodeId](const FString& Item) { return Item.Equals(NodeId, ESearchCase::IgnoreCase); }); });
184 Если (FoundGroup)
186   Возвращает FoundGroup->MediaSource
189 Возвращает nullptr
```

<a id="sym-803739"></a>

## FDisplayClusterConfigurationMediaICVFX::GetMediaSource::__anon67bd37da0802

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes_Media.cpp, строка 177 · function

```
FDisplayClusterConfigurationMediaICVFX::GetMediaSource::__anon67bd37da0802(const FDisplayClusterConfigurationMediaInputGroup& MediaInputGroup)
```

Лямбда AST · строки 177–182

```
176 Захват лямбды — [&NodeId]
178 Возвращает MediaInputGroup.ClusterNodes.ItemNames.ContainsByPredicate([&NodeId](const FString& Item) { return Item.Equals(NodeId, ESearchCase::IgnoreCase); })
```

<a id="sym-803740"></a>

## FDisplayClusterConfigurationMediaICVFX::GetMediaSource::__anon67bd37da0802::__anon67bd37da0902

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes_Media.cpp, строка 179 · function

```
FDisplayClusterConfigurationMediaICVFX::GetMediaSource::__anon67bd37da0802::__anon67bd37da0902(const FString& Item)
```

Лямбда AST · строки 179–181

```
178 Захват лямбды — [&NodeId]
180 Возвращает Item.Equals(NodeId, ESearchCase::IgnoreCase)
```

<a id="sym-803741"></a>

## FDisplayClusterConfigurationMediaICVFX::GetMediaOutputGroups

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes_Media.cpp, строка 193 · function

```
TArray<FDisplayClusterConfigurationMediaOutputGroup> FDisplayClusterConfigurationMediaICVFX::GetMediaOutputGroups(const FString & NodeId) const
```

AST · строки 193–207

```
195 Если (SplitType != EDisplayClusterConfigurationMediaSplitType::FullFrame)
197   Возвращает TArray<FDisplayClusterConfigurationMediaOutputGroup>()
200 Возвращает MediaOutputGroups.FilterByPredicate([&NodeId](const FDisplayClusterConfigurationMediaOutputGroup& Item) { return Item.ClusterNodes.ItemNames.ContainsByPredicate([&NodeId](const FString& Item) { return Item.Equals(NodeId, ESearchCase::IgnoreCase); }); })
```

<a id="sym-803742"></a>

## FDisplayClusterConfigurationMediaICVFX::GetMediaOutputGroups::__anon67bd37da0a02

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes_Media.cpp, строка 201 · function

```
FDisplayClusterConfigurationMediaICVFX::GetMediaOutputGroups::__anon67bd37da0a02(const FDisplayClusterConfigurationMediaOutputGroup& Item)
```

Лямбда AST · строки 201–206

```
200 Захват лямбды — [&NodeId]
202 Возвращает Item.ClusterNodes.ItemNames.ContainsByPredicate([&NodeId](const FString& Item) { return Item.Equals(NodeId, ESearchCase::IgnoreCase); })
```

<a id="sym-803743"></a>

## FDisplayClusterConfigurationMediaICVFX::GetMediaOutputGroups::__anon67bd37da0a02::__anon67bd37da0b02

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes_Media.cpp, строка 203 · function

```
FDisplayClusterConfigurationMediaICVFX::GetMediaOutputGroups::__anon67bd37da0a02::__anon67bd37da0b02(const FString& Item)
```

Лямбда AST · строки 203–205

```
202 Захват лямбды — [&NodeId]
204 Возвращает Item.Equals(NodeId, ESearchCase::IgnoreCase)
```

<a id="sym-803744"></a>

## FDisplayClusterConfigurationMediaICVFX::GetMediaInputTiles

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes_Media.cpp, строка 210 · function

```
bool FDisplayClusterConfigurationMediaICVFX::GetMediaInputTiles(const FString & NodeId,TArray<FDisplayClusterConfigurationMediaUniformTileInput> & OutTiles) const
```

AST · строки 210–233

```
212 Если (SplitType != EDisplayClusterConfigurationMediaSplitType::UniformTiles)
214   Возвращает false
218 Объявляет — const TArray<FDisplayClusterConfigurationMediaTiledInputGroup> FoundInputGroups = TiledMediaInputGroups.FilterByPredicate([&NodeId](const FDisplayClusterConfigurationMediaTiledInputGroup& TiledInputGroup) { return TiledInputGroup.ClusterNodes.ItemNames.ContainsByPredicate([&NodeId](const FString& Item) { return Item.Equals(NodeId, ESearchCase::IgnoreCase); }); });
227 Перебор — for (const FDisplayClusterConfigurationMediaTiledInputGroup& TiledInputGroup : FoundInputGroups)
229   Вызывает OutTiles.Append(TiledInputGroup.Tiles)
232 Возвращает true
```

<a id="sym-803745"></a>

## FDisplayClusterConfigurationMediaICVFX::GetMediaInputTiles::__anon67bd37da0c02

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes_Media.cpp, строка 219 · function

```
FDisplayClusterConfigurationMediaICVFX::GetMediaInputTiles::__anon67bd37da0c02(const FDisplayClusterConfigurationMediaTiledInputGroup& TiledInputGroup)
```

Лямбда AST · строки 219–224

```
218 Захват лямбды — [&NodeId]
220 Возвращает TiledInputGroup.ClusterNodes.ItemNames.ContainsByPredicate([&NodeId](const FString& Item) { return Item.Equals(NodeId, ESearchCase::IgnoreCase); })
```

<a id="sym-803746"></a>

## FDisplayClusterConfigurationMediaICVFX::GetMediaInputTiles::__anon67bd37da0c02::__anon67bd37da0d02

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes_Media.cpp, строка 221 · function

```
FDisplayClusterConfigurationMediaICVFX::GetMediaInputTiles::__anon67bd37da0c02::__anon67bd37da0d02(const FString& Item)
```

Лямбда AST · строки 221–223

```
220 Захват лямбды — [&NodeId]
222 Возвращает Item.Equals(NodeId, ESearchCase::IgnoreCase)
```

<a id="sym-803747"></a>

## FDisplayClusterConfigurationMediaICVFX::GetMediaOutputTiles

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes_Media.cpp, строка 236 · function

```
bool FDisplayClusterConfigurationMediaICVFX::GetMediaOutputTiles(const FString & NodeId,TArray<FDisplayClusterConfigurationMediaUniformTileOutput> & OutTiles) const
```

AST · строки 236–259

```
238 Если (SplitType != EDisplayClusterConfigurationMediaSplitType::UniformTiles)
240   Возвращает false
244 Объявляет — const TArray<FDisplayClusterConfigurationMediaTiledOutputGroup> FoundOutputGroups = TiledMediaOutputGroups.FilterByPredicate([&NodeId](const FDisplayClusterConfigurationMediaTiledOutputGroup& TiledOutputGroup) { return TiledOutputGroup.ClusterNodes.ItemNames.ContainsByPredicate([&NodeId](const FString& Item) { return Item.Equals(NodeId, ESearchCase::IgnoreCase); }); });
253 Перебор — for (const FDisplayClusterConfigurationMediaTiledOutputGroup& TiledOutputGroup : FoundOutputGroups)
255   Вызывает OutTiles.Append(TiledOutputGroup.Tiles)
258 Возвращает true
```

<a id="sym-803748"></a>

## FDisplayClusterConfigurationMediaICVFX::GetMediaOutputTiles::__anon67bd37da0e02

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes_Media.cpp, строка 245 · function

```
FDisplayClusterConfigurationMediaICVFX::GetMediaOutputTiles::__anon67bd37da0e02(const FDisplayClusterConfigurationMediaTiledOutputGroup& TiledOutputGroup)
```

Лямбда AST · строки 245–250

```
244 Захват лямбды — [&NodeId]
246 Возвращает TiledOutputGroup.ClusterNodes.ItemNames.ContainsByPredicate([&NodeId](const FString& Item) { return Item.Equals(NodeId, ESearchCase::IgnoreCase); })
```

<a id="sym-803749"></a>

## FDisplayClusterConfigurationMediaICVFX::GetMediaOutputTiles::__anon67bd37da0e02::__anon67bd37da0f02

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes_Media.cpp, строка 247 · function

```
FDisplayClusterConfigurationMediaICVFX::GetMediaOutputTiles::__anon67bd37da0e02::__anon67bd37da0f02(const FString& Item)
```

Лямбда AST · строки 247–249

```
246 Захват лямбды — [&NodeId]
248 Возвращает Item.Equals(NodeId, ESearchCase::IgnoreCase)
```

<a id="sym-803750"></a>

## FDisplayClusterConfigurationOCIOConfiguration::Serialize

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes_OCIO.cpp, строка 9 · function

```
bool FDisplayClusterConfigurationOCIOConfiguration::Serialize(FArchive & Ar)
```

AST · строки 9–15

```
11 Вызывает Ar.UsingCustomVersion(FUE5ReleaseStreamObjectVersion::GUID)
14 Возвращает false
```

<a id="sym-803751"></a>

## FDisplayClusterConfigurationOCIOConfiguration::PostSerialize

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes_OCIO.cpp, строка 17 · function

```
void FDisplayClusterConfigurationOCIOConfiguration::PostSerialize(const FArchive & Ar)
```

AST · строки 17–30

```
19 Если (Ar.IsLoading())
21   Если (Ar.CustomVer(FUE5ReleaseStreamObjectVersion::GUID) < FUE5ReleaseStreamObjectVersion::OpenColorIODisabledDisplayConfigurationDefault)
24     Если (ColorConfiguration.IsValid())
26       Записывает в bIsEnabled значение true
```

<a id="sym-803752"></a>

## FDisplayClusterConfigurationOCIOProfile::Serialize

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes_OCIO.cpp, строка 35 · function

```
bool FDisplayClusterConfigurationOCIOProfile::Serialize(FArchive & Ar)
```

AST · строки 35–41

```
37 Вызывает Ar.UsingCustomVersion(FUE5ReleaseStreamObjectVersion::GUID)
40 Возвращает false
```

<a id="sym-803753"></a>

## FDisplayClusterConfigurationOCIOProfile::PostSerialize

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes_OCIO.cpp, строка 43 · function

```
void FDisplayClusterConfigurationOCIOProfile::PostSerialize(const FArchive & Ar)
```

AST · строки 43–56

```
45 Если (Ar.IsLoading())
47   Если (Ar.CustomVer(FUE5ReleaseStreamObjectVersion::GUID) < FUE5ReleaseStreamObjectVersion::OpenColorIODisabledDisplayConfigurationDefault)
50     Если (ColorConfiguration.IsValid())
52       Записывает в bIsEnabled значение true
```

<a id="sym-803754"></a>

## FDisplayClusterConfigurationOCIOProfile::IsEnabledForObject

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes_OCIO.cpp, строка 58 · function

```
bool FDisplayClusterConfigurationOCIOProfile::IsEnabledForObject(const FString & InObjectId) const
```

AST · строки 58–72

```
60 Если (bIsEnabled)
62   Перебор — for (const FString& ViewportNameIt : ApplyOCIOToObjects)
64     Если (InObjectId.Compare(ViewportNameIt, ESearchCase::IgnoreCase) == 0)
66       Возвращает true
71 Возвращает false
```

<a id="sym-803755"></a>

## FDisplayClusterConfigurationTile_Settings::IsEnabled

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes_Tile.cpp, строка 10 · function

```
bool FDisplayClusterConfigurationTile_Settings::IsEnabled(const FDisplayClusterConfigurationICVFX_StageSettings & InStageSettings) const
```

AST · строки 10–27

```
14 Если (!bEnabled)
17   Возвращает false
20 Если (!FDisplayClusterConfigurationTile_Settings::IsValid(Layout))
23   Возвращает false
26 Возвращает true
```

<a id="sym-803756"></a>

## FDisplayClusterConfigurationTile_Settings::IsValid

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes_Tile.cpp, строка 29 · function

```
bool FDisplayClusterConfigurationTile_Settings::IsValid(const FIntPoint & InTilesLayout)
```

AST · строки 29–44

```
32 Если (InTilesLayout.X < 1 || InTilesLayout.Y < 1)
34   Возвращает false
38 Если (InTilesLayout.X == 1 && InTilesLayout.Y == 1)
40   Возвращает false
43 Возвращает true
```

<a id="sym-803757"></a>

## UE::DisplayClusterConfiguration::UpscalerSettings::GetConfigurationData

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes_Upscaler.cpp, строка 13 · function

```
void UE::DisplayClusterConfiguration::UpscalerSettings::GetConfigurationData(const FDisplayClusterConfigurationUpscalerSettings & InSettings,FInstancedPropertyBag & OutPropertyBag)
```

Выполняет присваивание OutPropertyBag из InSettings.EditingData. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 13–16

```
15 Записывает в OutPropertyBag значение InSettings.EditingData
```

<a id="sym-803758"></a>

## UE::DisplayClusterConfiguration::UpscalerSettings::ToAntiAliasingMethod

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes_Upscaler.cpp, строка 19 · function

```
EDisplayClusterUpscalerAntiAliasingMethod UE::DisplayClusterConfiguration::UpscalerSettings::ToAntiAliasingMethod(const EDisplayClusterConfigurationUpscalingMethod InUpscalingMethod)
```

AST · строки 19–36

```
22 Выбор ветви — switch (InUpscalingMethod)
24   Ветка EDisplayClusterConfigurationUpscalingMethod::Disable
24     Возвращает EDisplayClusterUpscalerAntiAliasingMethod::None
26   Ветка EDisplayClusterConfigurationUpscalingMethod::FXAA
26     Возвращает EDisplayClusterUpscalerAntiAliasingMethod::FXAA
27   Ветка EDisplayClusterConfigurationUpscalingMethod::MSAA
27     Возвращает EDisplayClusterUpscalerAntiAliasingMethod::MSAA
28   Ветка EDisplayClusterConfigurationUpscalingMethod::TAA
28     Возвращает EDisplayClusterUpscalerAntiAliasingMethod::TAA
29   Ветка EDisplayClusterConfigurationUpscalingMethod::TSR
29     Возвращает EDisplayClusterUpscalerAntiAliasingMethod::TSR
31   Ветка default
32     Выходит из ближайшего цикла или switch — break;
35 Возвращает EDisplayClusterUpscalerAntiAliasingMethod::Default
```

<a id="sym-803759"></a>

## FDisplayClusterConfigurationUpscalerSettings::GetUpscalerSettings

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes_Upscaler.cpp, строка 40 · function

```
bool FDisplayClusterConfigurationUpscalerSettings::GetUpscalerSettings(const FDisplayClusterConfigurationUpscalerSettings * InDefaultUpscalerSettings,FDisplayClusterUpscalerSettings & OutUpscalerSettings) const
```

AST с фрагментами · строки 40–85

```
44 Объявляет — using namespace UE::DisplayClusterConfiguration::UpscalerSettings;
47 Если (const UEnum* EnumClass = StaticEnum<EDisplayClusterConfigurationUpscalingMethod>())
49   Цикл — for (int32 EnumElementIndex = 0; EnumElementIndex < EnumClass->NumEnums(); ++EnumElementIndex)
51     Если (EnumClass->GetNameStringByIndex(EnumElementIndex) == MethodName #if WITH_METADATA && !EnumClass->HasMetaData(TEXT("Hidden"), EnumElementIndex) #endif /** WITH_METADATA */ )
57       Записывает в OutUpscalerSettings.AntiAliasingMethod значение ToAntiAliasingMethod(static_cast<EDisplayClusterConfigurationUpscalingMethod>(EnumElementIndex))
60       Если (OutUpscalerSettings.AntiAliasingMethod == EDisplayClusterUpscalerAntiAliasingMethod::Default && InDefaultUpscalerSettings)
62         Возвращает InDefaultUpscalerSettings->GetUpscalerSettings(nullptr, OutUpscalerSettings)
66       Записывает в OutUpscalerSettings.CustomUpscalerName значение NAME_None
67       Вызывает GetConfigurationData(*this, OutUpscalerSettings.CustomUpscalerSettings)
69       Возвращает true
77 Записывает в OutUpscalerSettings.AntiAliasingMethod значение EDisplayClusterUpscalerAntiAliasingMethod::Default
80 Записывает в OutUpscalerSettings.CustomUpscalerName значение MethodName
81 Вызывает GetConfigurationData(*this, OutUpscalerSettings.CustomUpscalerSettings)
84 Возвращает MethodName != NAME_None
```

<a id="sym-803760"></a>

## UDisplayClusterConfigurationViewport::GetViewportICVFXFlags

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes_Viewport.cpp, строка 10 · function

```
EDisplayClusterViewportICVFXFlags UDisplayClusterConfigurationViewport::GetViewportICVFXFlags(const FDisplayClusterConfigurationICVFX_StageSettings & InStageSettings) const
```

AST · строки 10–77

```
12 Объявляет — EDisplayClusterViewportICVFXFlags OutFlags = EDisplayClusterViewportICVFXFlags::None;
13 Если (ICVFX.bAllowICVFX)
15   Вызывает EnumAddFlags(OutFlags, EDisplayClusterViewportICVFXFlags::Enable)
19 Объявляет — EDisplayClusterConfigurationICVFX_OverrideCameraRenderMode UsedCameraRenderMode = ICVFX.CameraRenderMode;
20 Если (!ICVFX.bAllowInnerFrustum || !InStageSettings.bEnableInnerFrustums)
22   Записывает в UsedCameraRenderMode значение EDisplayClusterConfigurationICVFX_OverrideCameraRenderMode::Disabled
25 Выбор ветви — switch (UsedCameraRenderMode)
28   Ветка EDisplayClusterConfigurationICVFX_OverrideCameraRenderMode::Disabled
29     Вызывает EnumAddFlags(OutFlags, EDisplayClusterViewportICVFXFlags::DisableCamera | EDisplayClusterViewportICVFXFlags::DisableChromakey | EDisplayClusterViewportICVFXFlags::DisableChromakeyMarkers)
30     Выходит из ближайшего цикла или switch — break;
33   Ветка EDisplayClusterConfigurationICVFX_OverrideCameraRenderMode::DisableChromakey
34     Вызывает EnumAddFlags(OutFlags, EDisplayClusterViewportICVFXFlags::DisableChromakey | EDisplayClusterViewportICVFXFlags::DisableChromakeyMarkers)
35     Выходит из ближайшего цикла или switch — break;
38   Ветка EDisplayClusterConfigurationICVFX_OverrideCameraRenderMode::DisableChromakeyMarkers
39     Вызывает EnumAddFlags(OutFlags, EDisplayClusterViewportICVFXFlags::DisableChromakeyMarkers)
40     Выходит из ближайшего цикла или switch — break;
42   Ветка default
43     Выходит из ближайшего цикла или switch — break;
47 Объявляет — const EDisplayClusterShaderParametersICVFX_LightCardRenderMode LightCardRenderMode = InStageSettings.Lightcard.GetLightCardRenderMode(EDisplayClusterConfigurationICVFX_PerLightcardRenderMode::Default, this);
48 Если (LightCardRenderMode == EDisplayClusterShaderParametersICVFX_LightCardRenderMode::None)
50   Вызывает EnumAddFlags(OutFlags, EDisplayClusterViewportICVFXFlags::DisableLightcard)
54 Объявляет — const EDisplayClusterShaderParametersICVFX_LightCardRenderMode LightCardRenderModeOverride = InStageSettings.Lightcard.GetLightCardRenderModeOverride(this);
55 Выбор ветви — switch (LightCardRenderModeOverride)
57   Ветка EDisplayClusterShaderParametersICVFX_LightCardRenderMode::Over
58     Вызывает EnumAddFlags(OutFlags, EDisplayClusterViewportICVFXFlags::LightcardAlwaysOver)
59     Выходит из ближайшего цикла или switch — break;
61   Ветка EDisplayClusterShaderParametersICVFX_LightCardRenderMode::Under
62     Вызывает EnumAddFlags(OutFlags, EDisplayClusterViewportICVFXFlags::LightcardAlwaysUnder)
63     Выходит из ближайшего цикла или switch — break;
65   Ветка default
66     Вызывает EnumAddFlags(OutFlags, EDisplayClusterViewportICVFXFlags::LightcardUseStageSettings)
67     Выходит из ближайшего цикла или switch — break;
71 Если (ICVFX.bReverseCameraPriority)
73   Вызывает EnumAddFlags(OutFlags, EDisplayClusterViewportICVFXFlags::ReverseCameraPriority)
76 Возвращает OutFlags
```

<a id="sym-803761"></a>

## UDisplayClusterConfigurationViewport::GetViewportChromakeyType

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes_Viewport.cpp, строка 79 · function

```
EDisplayClusterShaderParametersICVFX_ChromakeySource UDisplayClusterConfigurationViewport::GetViewportChromakeyType(const FDisplayClusterConfigurationICVFX_StageSettings & InStageSettings,const FString & InCameraId,const struct FDisplayClusterConfigurationICVFX_CameraSettings & InCameraSettings) const
```

AST · строки 79–118

```
85 Объявляет — const EDisplayClusterShaderParametersICVFX_ChromakeySource CameraChromakeySource = InCameraSettings.Chromakey.GetChromakeyType(InStageSettings);
87 Объявляет — const EDisplayClusterViewportICVFXFlags ICVFXFlags = GetViewportICVFXFlags(InStageSettings);
88 Объявляет — const EDisplayClusterConfigurationICVFX_OverrideChromakeyType OverrideChromakeySource = ICVFX.GetOverrideChromakeyType(InCameraId);
90 Если (CameraChromakeySource == EDisplayClusterShaderParametersICVFX_ChromakeySource::Disabled || OverrideChromakeySource == EDisplayClusterConfigurationICVFX_OverrideChromakeyType::Disabled || EnumHasAnyFlags(ICVFXFlags, EDisplayClusterViewportICVFXFlags::DisableCamera | EDisplayClusterViewportICVFXFlags::DisableChromakey) )
95   Возвращает EDisplayClusterShaderParametersICVFX_ChromakeySource::Disabled
99 Выбор ветви — switch (OverrideChromakeySource)
101   Ветка EDisplayClusterConfigurationICVFX_OverrideChromakeyType::InnerFrustum
102     Возвращает EDisplayClusterShaderParametersICVFX_ChromakeySource::FrameColor
104   Ветка EDisplayClusterConfigurationICVFX_OverrideChromakeyType::CustomChromakey
105     Возвращает EDisplayClusterShaderParametersICVFX_ChromakeySource::ChromakeyLayers
107   Ветка default
108     Выходит из ближайшего цикла или switch — break;
112 Если (CameraChromakeySource == EDisplayClusterShaderParametersICVFX_ChromakeySource::Default)
114   Возвращает EDisplayClusterShaderParametersICVFX_ChromakeySource::Disabled
117 Возвращает CameraChromakeySource
```

<a id="sym-803762"></a>

## FDisplayClusterConfigurationViewport_ICVFX::GetOverrideChromakeyType

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes_Viewport.cpp, строка 120 · function

```
EDisplayClusterConfigurationICVFX_OverrideChromakeyType FDisplayClusterConfigurationViewport_ICVFX::GetOverrideChromakeyType(const FString & CameraId) const
```

AST · строки 120–128

```
122 Если (const EDisplayClusterConfigurationICVFX_OverrideChromakeyType* OverrideChromakeyTypePtr = PerCameraOverrideChromakeyType.Find(CameraId))
124   Возвращает *OverrideChromakeyTypePtr
127 Возвращает OverrideChromakeyType
```

<a id="sym-803763"></a>

## FDisplayClusterConfigurationViewport_RemapData::IsValid

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes_ViewportRemap.cpp, строка 5 · function

```
bool FDisplayClusterConfigurationViewport_RemapData::IsValid() const
```

AST · строки 5–12

```
7 Объявляет — bool bIsRotating = IsRotating();
8 Объявляет — bool bIsFlipping = IsFlipping();
9 Объявляет — bool bIsTranslating = !ViewportRegion.ToRect().IsEmpty() || !OutputRegion.ToRect().IsEmpty();
11 Возвращает bIsRotating || bIsFlipping || bIsTranslating
```

<a id="sym-803764"></a>

## FDisplayClusterConfigurationViewport_RemapData::IsRotating

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes_ViewportRemap.cpp, строка 14 · function

```
bool FDisplayClusterConfigurationViewport_RemapData::IsRotating() const
```

AST · строки 14–18

```
16 Объявляет — const float NormalizedAngle = FRotator::NormalizeAxis(Angle);
17 Возвращает FMath::Abs(NormalizedAngle) > KINDA_SMALL_NUMBER
```

<a id="sym-803765"></a>

## FDisplayClusterConfigurationViewport_RemapData::IsFlipping

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationTypes_ViewportRemap.cpp, строка 20 · function

```
bool FDisplayClusterConfigurationViewport_RemapData::IsFlipping() const
```

AST · строки 20–23

```
22 Возвращает bFlipH || bFlipV
```

<a id="sym-803766"></a>

## FDisplayClusterConfigurationUtils::IsSerializingTemplate

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationUtils.cpp, строка 12 · function

```
bool FDisplayClusterConfigurationUtils::IsSerializingTemplate(const FArchive & Ar)
```

AST · строки 12–19

```
14 Объявляет — const FUObjectSerializeContext* SerializeContext = FUObjectThreadContext::Get().GetSerializeContext();
15 Объявляет — const UObject* SerializedObject = SerializeContext ? SerializeContext->SerializedObject : nullptr;
18 Возвращает SerializedObject ? SerializedObject->IsTemplate() : true
```

<a id="sym-803767"></a>

## FDisplayClusterConfigurationUtils::UpdateToLatest

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationUtils.cpp, строка 21 · function

```
void FDisplayClusterConfigurationUtils::UpdateToLatest(UDisplayClusterConfigurationData * Config)
```

AST · строки 21–49

```
24 Если (!IsValid(Config) || !IsValid(Config->Cluster))
26   Завершает вызов без значения
30 Перебор — for (TPair<FString, TObjectPtr<UDisplayClusterConfigurationClusterNode>>& ClusterNode : Config->Cluster->Nodes)
32   Если (!IsValid(ClusterNode.Value))
34     Переходит к следующей итерации — continue;
38   Перебор — for (TPair<FString, TObjectPtr<UDisplayClusterConfigurationViewport>>& Viewport : ClusterNode.Value->Viewports)
40     Если (!IsValid(Viewport.Value))
42       Переходит к следующей итерации — continue;
46     Вызывает RedirectSimpleToMeshPolicy(Viewport.Value)
```

<a id="sym-803768"></a>

## FDisplayClusterConfigurationUtils::RedirectSimpleToMeshPolicy

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationUtils.cpp, строка 52 · function

```
void FDisplayClusterConfigurationUtils::RedirectSimpleToMeshPolicy(UDisplayClusterConfigurationViewport * ViewportCfg)
```

AST · строки 52–87

```
55 Если (!IsValid(ViewportCfg))
57   Завершает вызов без значения
62 Объявляет — FDisplayClusterConfigurationProjection& PolicyCfg = ViewportCfg->ProjectionPolicy;
63 Объявляет — const bool bIsSimplePolicy = PolicyCfg.Type.Equals(TEXT("simple"), ESearchCase::IgnoreCase);
64 Объявляет — const bool bIsMeshPolicy = PolicyCfg.Type.Equals(DisplayClusterProjectionStrings::projection::Mesh, ESearchCase::IgnoreCase);
67 Если (bIsSimplePolicy || bIsMeshPolicy)
71   Объявляет — FString ScreenId;
72   Если (PolicyCfg.Parameters.RemoveAndCopyValue(TEXT("screen"), ScreenId))
75     Вызывает PolicyCfg.Parameters.Emplace(DisplayClusterProjectionStrings::cfg::mesh::Component, MoveTemp(ScreenId))
78     Записывает в PolicyCfg.Type значение DisplayClusterProjectionStrings::projection::Mesh
79     Если (PolicyCfg.Type.Len() > 0)
82       Записывает в PolicyCfg.Type[0] значение FChar::ToUpper(PolicyCfg.Type[0])
```

<a id="sym-803769"></a>

## FDisplayClusterConfigurationUtils::FDisplayClusterConfigurationUtils

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationUtils.h, строка 17 · prototype

```
FDisplayClusterConfigurationUtils::FDisplayClusterConfigurationUtils()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-803770"></a>

## FDisplayClusterConfigurationUtils::IsSerializingTemplate

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationUtils.h, строка 21 · prototype

```
bool FDisplayClusterConfigurationUtils::IsSerializingTemplate(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-0804.md#sym-803766)

Комментарий исходника

```
Returns true if we're serializing a template or archetype. False otherwise.
```

<a id="sym-803771"></a>

## FDisplayClusterConfigurationUtils::UpdateToLatest

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationUtils.h, строка 29 · prototype

```
void FDisplayClusterConfigurationUtils::UpdateToLatest(UDisplayClusterConfigurationData * Config)
```

[Разбор связанной реализации](symbols-0804.md#sym-803767)

Комментарий исходника

```
Updates the config data container to the latest version. It's called internally
after loading the configuration from an external source.

@param Config - Configuration data container
```

<a id="sym-803772"></a>

## FDisplayClusterConfigurationUtils::RedirectSimpleToMeshPolicy

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/DisplayClusterConfigurationUtils.h, строка 36 · prototype

```
void FDisplayClusterConfigurationUtils::RedirectSimpleToMeshPolicy(UDisplayClusterConfigurationViewport * ViewportCfg)
```

[Разбор связанной реализации](symbols-0804.md#sym-803768)

Комментарий исходника

```
Migrates 'simple' to 'mesh' projection policy

@param ViewportCfg - Viewport configuration to modify
```

<a id="sym-803773"></a>

## IDisplayClusterConfigurationDataParser::~IDisplayClusterConfigurationDataParser

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/IDisplayClusterConfigurationDataParser.h, строка 13 · prototype

```
IDisplayClusterConfigurationDataParser::~IDisplayClusterConfigurationDataParser()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-803774"></a>

## IDisplayClusterConfigurationDataParser::LoadData

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/IDisplayClusterConfigurationDataParser.h, строка 17 · prototype

```
UDisplayClusterConfigurationData * IDisplayClusterConfigurationDataParser::LoadData(const FString & FilePath,UObject * Owner=nullptr)
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803775"></a>

## IDisplayClusterConfigurationDataParser::SaveData

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/IDisplayClusterConfigurationDataParser.h, строка 20 · prototype

```
bool IDisplayClusterConfigurationDataParser::SaveData(const UDisplayClusterConfigurationData * ConfigData,const FString & FilePath)
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803776"></a>

## IDisplayClusterConfigurationDataParser::AsString

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/IDisplayClusterConfigurationDataParser.h, строка 23 · prototype

```
bool IDisplayClusterConfigurationDataParser::AsString(const UDisplayClusterConfigurationData * ConfigData,FString & OutString)
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-803777"></a>

## JSON426::DisplayClusterConfigurationJsonHelpers::ToString

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON426/DisplayClusterConfigurationJsonHelpers_426.h, строка 22 · prototype

```
FString JSON426::DisplayClusterConfigurationJsonHelpers::ToString(const ConvertFrom & From)
```

Комментарий исходника

```

TYPE --> STRING
```

<a id="sym-803778"></a>

## JSON426::DisplayClusterConfigurationJsonHelpers::FromString

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON426/DisplayClusterConfigurationJsonHelpers_426.h, строка 28 · prototype

```
ConvertTo JSON426::DisplayClusterConfigurationJsonHelpers::FromString(const FString & From)
```

Комментарий исходника

```

STRING --> TYPE
```

<a id="sym-803779"></a>

## JSON426::DisplayClusterConfigurationJsonHelpers::ToString

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON426/DisplayClusterConfigurationJsonHelpers_426.h, строка 34 · function

```
FString JSON426::DisplayClusterConfigurationJsonHelpers::ToString(const EDisplayClusterConfigurationEyeStereoOffset & From)
```

Границы Ctags · строки 34–53

```
36 Выбор ветви — switch (From)
38   Ветка EDisplayClusterConfigurationEyeStereoOffset::None
39     Возвращает DisplayClusterConfigurationStrings::config::scene::camera::CameraStereoOffsetNone
41   Ветка EDisplayClusterConfigurationEyeStereoOffset::Left
42     Возвращает DisplayClusterConfigurationStrings::config::scene::camera::CameraStereoOffsetLeft
44   Ветка EDisplayClusterConfigurationEyeStereoOffset::Right
45     Возвращает DisplayClusterConfigurationStrings::config::scene::camera::CameraStereoOffsetRight
47   Ветка default
48     Вызывает UE_LOGF(LogDisplayClusterConfiguration, Error, "Unexpected camera stereo offset type")
49     Выходит из ближайшего цикла или switch — break;
52 Возвращает DisplayClusterConfigurationStrings::config::scene::camera::CameraStereoOffsetNone
```

<a id="sym-803780"></a>

## JSON426::DisplayClusterConfigurationJsonHelpers::FromString

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON426/DisplayClusterConfigurationJsonHelpers_426.h, строка 56 · function

```
EDisplayClusterConfigurationEyeStereoOffset JSON426::DisplayClusterConfigurationJsonHelpers::FromString(const FString & From)
```

Границы Ctags · строки 56–74

```
58 Объявляет — EDisplayClusterConfigurationEyeStereoOffset Result = EDisplayClusterConfigurationEyeStereoOffset::None;
60 Если (From.Equals(DisplayClusterConfigurationStrings::config::scene::camera::CameraStereoOffsetNone, ESearchCase::IgnoreCase))
62   Записывает в Result значение EDisplayClusterConfigurationEyeStereoOffset::None
64 Иначе
64   Если (From.Equals(DisplayClusterConfigurationStrings::config::scene::camera::CameraStereoOffsetLeft, ESearchCase::IgnoreCase))
66     Записывает в Result значение EDisplayClusterConfigurationEyeStereoOffset::Left
68   Иначе
68     Если (From.Equals(DisplayClusterConfigurationStrings::config::scene::camera::CameraStereoOffsetRight, ESearchCase::IgnoreCase))
70       Записывает в Result значение EDisplayClusterConfigurationEyeStereoOffset::Right
73 Возвращает Result
```

<a id="sym-803781"></a>

## JSON426::FDisplayClusterConfigurationJsonParser::LoadData

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON426/DisplayClusterConfigurationJsonParser_426.cpp, строка 20 · function

```
UDisplayClusterConfigurationData * JSON426::FDisplayClusterConfigurationJsonParser::LoadData(const FString & FilePath,UObject * Owner)
```

AST · строки 20–46

```
22 Записывает в ConfigDataOwner значение Owner
24 Объявляет — FString JsonText;
27 Если (!FFileHelper::LoadFileToString(JsonText, *FilePath))
29   Вызывает UE_LOGF(LogDisplayClusterConfiguration, Error, "Couldn't read file: %ls", *FilePath)
30   Возвращает nullptr
33 Вызывает UE_LOGF(LogDisplayClusterConfiguration, Log, "nDisplay json configuration: %ls", *JsonText)
36 Если (!FJsonObjectConverter::JsonObjectStringToUStruct<FDisplayClusterConfigurationJsonContainer_426>(JsonText, &JsonData, 0, 0))
38   Вызывает UE_LOGF(LogDisplayClusterConfiguration, Error, "Couldn't deserialize json file: %ls", *FilePath)
39   Возвращает nullptr
42 Записывает в ConfigFile значение FilePath
45 Возвращает ConvertDataToInternalTypes()
```

<a id="sym-803782"></a>

## JSON426::FDisplayClusterConfigurationJsonParser::SaveData

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON426/DisplayClusterConfigurationJsonParser_426.cpp, строка 48 · function

```
bool JSON426::FDisplayClusterConfigurationJsonParser::SaveData(const UDisplayClusterConfigurationData * ConfigData,const FString & FilePath)
```

AST · строки 48–52

```
50 Вызывает UE_LOGF(LogDisplayClusterConfiguration, Error, "Export to JSON 426 is not supported. Use JSON 427 exporter.")
51 Возвращает false
```

<a id="sym-803783"></a>

## JSON426::FDisplayClusterConfigurationJsonParser::AsString

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON426/DisplayClusterConfigurationJsonParser_426.cpp, строка 54 · function

```
bool JSON426::FDisplayClusterConfigurationJsonParser::AsString(const UDisplayClusterConfigurationData * ConfigData,FString & OutString)
```

AST · строки 54–58

```
56 Вызывает UE_LOGF(LogDisplayClusterConfiguration, Error, "Export to JSON 426 is not supported. Use JSON 427 exporter.")
57 Возвращает false
```

<a id="sym-803784"></a>

## JSON426::FDisplayClusterConfigurationJsonParser::ConvertDataToInternalTypes

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON426/DisplayClusterConfigurationJsonParser_426.cpp, строка 60 · function

```
UDisplayClusterConfigurationData * JSON426::FDisplayClusterConfigurationJsonParser::ConvertDataToInternalTypes()
```

AST · строки 60–231

```
62 Объявляет — UDisplayClusterConfigurationData* Config = UDisplayClusterConfigurationData::CreateNewConfigData(ConfigDataOwner, RF_MarkAsRootSet);
63 Вызывает check(Config && Config->Scene && Config->Cluster)
66 Записывает в Config->Meta.ImportDataSource значение EDisplayClusterConfigurationDataSource::Json
67 Записывает в Config->Meta.ImportFilePath значение ConfigFile
69 Объявляет — const FDisplayClusterConfigurationJsonNdisplay_426& CfgJson = JsonData.nDisplay;
72 Записывает в Config->Info.Version значение CfgJson.Version
73 Записывает в Config->Info.Description значение CfgJson.Description
78 Перебор — for (const auto& CfgComp : CfgJson.Scene.Xforms)
80   Объявляет — UDisplayClusterConfigurationSceneComponentXform* Comp = NewObject<UDisplayClusterConfigurationSceneComponentXform>(Config, NAME_None, RF_Transactional);
81   Вызывает check(Comp)
84   Записывает в Comp->ParentId значение CfgComp.Value.Parent
85   Записывает в Comp->Location значение FDisplayClusterConfigurationJsonVector_426::ToVector(CfgComp.Value.Location) * 100.f
86   Записывает в Comp->Rotation значение FDisplayClusterConfigurationJsonRotator_426::ToRotator(CfgComp.Value.Rotation)
88   Вызывает Config->Scene->Xforms.Emplace(CfgComp.Key, Comp)
92 Перебор — for (const auto& CfgComp : CfgJson.Scene.Screens)
94   Объявляет — UDisplayClusterConfigurationSceneComponentScreen* Comp = NewObject<UDisplayClusterConfigurationSceneComponentScreen>(Config, NAME_None, RF_Transactional);
95   Вызывает check(Comp)
98   Записывает в Comp->ParentId значение CfgComp.Value.Parent
99   Записывает в Comp->Location значение FDisplayClusterConfigurationJsonVector_426::ToVector(CfgComp.Value.Location) * 100.f
100   Записывает в Comp->Rotation значение FDisplayClusterConfigurationJsonRotator_426::ToRotator(CfgComp.Value.Rotation)
102   Записывает в Comp->Size значение FDisplayClusterConfigurationJsonSizeFloat_426::ToVector(CfgComp.Value.Size) * 100.f
104   Вызывает Config->Scene->Screens.Emplace(CfgComp.Key, Comp)
108 Перебор — for (const auto& CfgComp : CfgJson.Scene.Cameras)
110   Объявляет — UDisplayClusterConfigurationSceneComponentCamera* Comp = NewObject<UDisplayClusterConfigurationSceneComponentCamera>(Config, NAME_None, RF_Transactional);
111   Вызывает check(Comp)
114   Записывает в Comp->ParentId значение CfgComp.Value.Parent
115   Записывает в Comp->Location значение FDisplayClusterConfigurationJsonVector_426::ToVector(CfgComp.Value.Location) * 100.f
116   Записывает в Comp->Rotation значение FDisplayClusterConfigurationJsonRotator_426::ToRotator(CfgComp.Value.Rotation)
118   Записывает в Comp->InterpupillaryDistance значение CfgComp.Value.InterpupillaryDistance * 100.f
119   Записывает в Comp->bSwapEyes значение CfgComp.Value.SwapEyes
120   Записывает в Comp->StereoOffset значение DisplayClusterConfigurationJsonHelpers::FromString<EDisplayClusterConfigurationEyeStereoOffset>(CfgComp.Value.StereoOffset)
122   Вызывает Config->Scene->Cameras.Emplace(CfgComp.Key, Comp)
130 Записывает в Config->Cluster->PrimaryNode.Id значение CfgJson.Cluster.MasterNode.Id
132 Объявляет — const uint16* ClusterSyncPort = CfgJson.Cluster.MasterNode.Ports.Find(DisplayClusterConfigurationStrings::config::cluster::ports::PortClusterSync);
133 Записывает в Config->Cluster->PrimaryNode.Ports.ClusterSync значение (ClusterSyncPort ? *ClusterSyncPort : 41001)
135 Объявляет — const uint16* ClusterEventsJsonPort = CfgJson.Cluster.MasterNode.Ports.Find(DisplayClusterConfigurationStrings::config::cluster::ports::PortClusterEventsJson);
136 Записывает в Config->Cluster->PrimaryNode.Ports.ClusterEventsJson значение (ClusterEventsJsonPort ? *ClusterEventsJsonPort : 41003)
138 Объявляет — const uint16* ClusterEventsBinaryPort = CfgJson.Cluster.MasterNode.Ports.Find(DisplayClusterConfigurationStrings::config::cluster::ports::PortClusterEventsBinary);
139 Записывает в Config->Cluster->PrimaryNode.Ports.ClusterEventsBinary значение (ClusterEventsBinaryPort ? *ClusterEventsBinaryPort : 41004)
145 Записывает в Config->Cluster->Sync.InputSyncPolicy.Type значение CfgJson.Cluster.Sync.InputSyncPolicy.Type
146 Записывает в Config->Cluster->Sync.InputSyncPolicy.Parameters значение CfgJson.Cluster.Sync.InputSyncPolicy.Parameters
149 Записывает в Config->Cluster->Sync.RenderSyncPolicy.Type значение CfgJson.Cluster.Sync.RenderSyncPolicy.Type
150 Записывает в Config->Cluster->Sync.RenderSyncPolicy.Parameters значение CfgJson.Cluster.Sync.RenderSyncPolicy.Parameters
155 Записывает в Config->Cluster->Network.ConnectRetriesAmount значение DisplayClusterHelpers::map::template ExtractValueFromString( CfgJson.Cluster.Network, FString(DisplayClusterConfigurationStrings::config::cluster::network::NetConnectRetriesAmount), (uint32)15)
158 Записывает в Config->Cluster->Network.ConnectRetryDelay значение DisplayClusterHelpers::map::template ExtractValueFromString( CfgJson.Cluster.Network, FString(DisplayClusterConfigurationStrings::config::cluster::network::NetConnectRetryDelay), (uint32)1000)
161 Записывает в Config->Cluster->Network.GameStartBarrierTimeout значение DisplayClusterHelpers::map::template ExtractValueFromString( CfgJson.Cluster.Network, FString(DisplayClusterConfigurationStrings::config::cluster::network::NetGameStartBarrierTimeout), (uint32)30000)
164 Записывает в Config->Cluster->Network.FrameStartBarrierTimeout значение DisplayClusterHelpers::map::template ExtractValueFromString( CfgJson.Cluster.Network, FString(DisplayClusterConfigurationStrings::config::cluster::network::NetFrameStartBarrierTimeout), (uint32)5000)
167 Записывает в Config->Cluster->Network.FrameEndBarrierTimeout значение DisplayClusterHelpers::map::template ExtractValueFromString( CfgJson.Cluster.Network, FString(DisplayClusterConfigurationStrings::config::cluster::network::NetFrameEndBarrierTimeout), (uint32)5000)
170 Записывает в Config->Cluster->Network.RenderSyncBarrierTimeout значение DisplayClusterHelpers::map::template ExtractValueFromString( CfgJson.Cluster.Network, FString(DisplayClusterConfigurationStrings::config::cluster::network::NetRenderSyncBarrierTimeout), (uint32)5000)
175 Перебор — for (const auto& CfgNode : CfgJson.Cluster.Nodes)
177   Объявляет — UDisplayClusterConfigurationClusterNode* Node = NewObject<UDisplayClusterConfigurationClusterNode>(Config->Cluster, *CfgNode.Key, RF_Transactional);
178   Вызывает check(Node)
181   Записывает в Node->Host значение CfgNode.Value.Host
182   Записывает в Node->bIsSoundEnabled значение CfgNode.Value.Sound
183   Записывает в Node->bIsFullscreen значение CfgNode.Value.FullScreen
184   Записывает в Node->WindowRect значение FDisplayClusterConfigurationRectangle(CfgNode.Value.Window.X, CfgNode.Value.Window.Y, CfgNode.Value.Window.W, CfgNode.Value.Window.H)
187   Перебор — for (const auto& CfgViewport : CfgNode.Value.Viewports)
189     Объявляет — UDisplayClusterConfigurationViewport* Viewport = NewObject<UDisplayClusterConfigurationViewport>(Node, *CfgViewport.Key, RF_Transactional | RF_ArchetypeObject | RF_Public);
190     Вызывает check(Viewport)
193     Записывает в Viewport->RenderSettings.BufferRatio значение CfgViewport.Value.BufferRatio
194     Записывает в Viewport->Camera значение CfgViewport.Value.Camera
195     Записывает в Viewport->Region значение FDisplayClusterConfigurationRectangle(CfgViewport.Value.Region.X, CfgViewport.Value.Region.Y, CfgViewport.Value.Region.W, CfgViewport.Value.Region.H)
196     Записывает в Viewport->GPUIndex значение CfgViewport.Value.GPUIndex
199     Записывает в Viewport->ProjectionPolicy.Type значение CfgViewport.Value.ProjectionPolicy.Type
200     Записывает в Viewport->ProjectionPolicy.Parameters значение CfgViewport.Value.ProjectionPolicy.Parameters
203     Вызывает Node->Viewports.Emplace(CfgViewport.Key, Viewport)
207   Перебор — for (const auto& CfgPostprocess : CfgNode.Value.Postprocess)
209     Объявляет — FDisplayClusterConfigurationPostprocess PostprocessOperation;
211     Записывает в PostprocessOperation.Type значение CfgPostprocess.Value.Type
212     Записывает в PostprocessOperation.Parameters значение CfgPostprocess.Value.Parameters
214     Вызывает Node->Postprocess.Emplace(CfgPostprocess.Key, PostprocessOperation)
218   Вызывает Config->Cluster->Nodes.Emplace(CfgNode.Key, Node)
223 Записывает в Config->CustomParameters значение CfgJson.CustomParameters
226 Записывает в Config->Diagnostics.bSimulateLag значение CfgJson.Diagnostics.SimulateLag
227 Записывает в Config->Diagnostics.MinLagTime значение CfgJson.Diagnostics.MinLagTime
228 Записывает в Config->Diagnostics.MaxLagTime значение CfgJson.Diagnostics.MaxLagTime
230 Возвращает Config
```

<a id="sym-803785"></a>

## JSON426::FDisplayClusterConfigurationJsonParser::ConvertDataToExternalTypes

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON426/DisplayClusterConfigurationJsonParser_426.cpp, строка 233 · function

```
bool JSON426::FDisplayClusterConfigurationJsonParser::ConvertDataToExternalTypes(const UDisplayClusterConfigurationData * Config)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 233–237

```
236 Возвращает false
```

<a id="sym-803786"></a>

## JSON426::FDisplayClusterConfigurationJsonParser::FDisplayClusterConfigurationJsonParser

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON426/DisplayClusterConfigurationJsonParser_426.h, строка 21 · prototype

```
JSON426::FDisplayClusterConfigurationJsonParser::FDisplayClusterConfigurationJsonParser()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-803787"></a>

## JSON426::FDisplayClusterConfigurationJsonParser::~FDisplayClusterConfigurationJsonParser

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON426/DisplayClusterConfigurationJsonParser_426.h, строка 22 · prototype

```
JSON426::FDisplayClusterConfigurationJsonParser::~FDisplayClusterConfigurationJsonParser()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-803788"></a>

## JSON426::FDisplayClusterConfigurationJsonParser::LoadData

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON426/DisplayClusterConfigurationJsonParser_426.h, строка 26 · prototype

```
UDisplayClusterConfigurationData * JSON426::FDisplayClusterConfigurationJsonParser::LoadData(const FString & FilePath,UObject * Owner=nullptr)
```

[Разбор связанной реализации](symbols-0804.md#sym-803781)

Комментарий исходника

```
Load data from a specified file
```

<a id="sym-803789"></a>

## JSON426::FDisplayClusterConfigurationJsonParser::SaveData

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON426/DisplayClusterConfigurationJsonParser_426.h, строка 29 · prototype

```
bool JSON426::FDisplayClusterConfigurationJsonParser::SaveData(const UDisplayClusterConfigurationData * ConfigData,const FString & FilePath)
```

[Разбор связанной реализации](symbols-0804.md#sym-803782)

Комментарий исходника

```
Save data to a specified file
```

<a id="sym-803790"></a>

## JSON426::FDisplayClusterConfigurationJsonParser::AsString

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON426/DisplayClusterConfigurationJsonParser_426.h, строка 32 · prototype

```
bool JSON426::FDisplayClusterConfigurationJsonParser::AsString(const UDisplayClusterConfigurationData * ConfigData,FString & OutString)
```

[Разбор связанной реализации](symbols-0804.md#sym-803783)

Комментарий исходника

```
Convert configuration to string
```

<a id="sym-803791"></a>

## JSON426::FDisplayClusterConfigurationJsonParser::ConvertDataToInternalTypes

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON426/DisplayClusterConfigurationJsonParser_426.h, строка 36 · prototype

```
UDisplayClusterConfigurationData * JSON426::FDisplayClusterConfigurationJsonParser::ConvertDataToInternalTypes()
```

[Разбор связанной реализации](symbols-0804.md#sym-803784)

Комментарий исходника

```
[import data] Fill generic data container with parsed information
```

<a id="sym-803792"></a>

## JSON426::FDisplayClusterConfigurationJsonParser::ConvertDataToExternalTypes

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON426/DisplayClusterConfigurationJsonParser_426.h, строка 38 · prototype

```
bool JSON426::FDisplayClusterConfigurationJsonParser::ConvertDataToExternalTypes(const UDisplayClusterConfigurationData * InData)
```

[Разбор связанной реализации](symbols-0804.md#sym-803785)

Комментарий исходника

```
[export data] Extract data from generic container to specific containers
```

<a id="sym-803793"></a>

## FDisplayClusterConfigurationJsonRectangle_426::FDisplayClusterConfigurationJsonRectangle_426

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON426/DisplayClusterConfigurationJsonTypes_426.h, строка 16 · function

```
FDisplayClusterConfigurationJsonRectangle_426::FDisplayClusterConfigurationJsonRectangle_426()
```

AST · строки 16–18

```
17 Инициализирует — : X(0), Y(0), W(0), H(0)
18 Пустое тело функции.
```

<a id="sym-803794"></a>

## FDisplayClusterConfigurationJsonRectangle_426::FDisplayClusterConfigurationJsonRectangle_426

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON426/DisplayClusterConfigurationJsonTypes_426.h, строка 20 · function

```
FDisplayClusterConfigurationJsonRectangle_426::FDisplayClusterConfigurationJsonRectangle_426(int32 _X,int32 _Y,int32 _W,int32 _H)
```

AST · строки 20–22

```
21 Инициализирует — : X(_X), Y(_Y), W(_W), H(_H)
22 Пустое тело функции.
```

<a id="sym-803795"></a>

## FDisplayClusterConfigurationJsonVector_426::FDisplayClusterConfigurationJsonVector_426

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON426/DisplayClusterConfigurationJsonTypes_426.h, строка 45 · function

```
FDisplayClusterConfigurationJsonVector_426::FDisplayClusterConfigurationJsonVector_426()
```

AST · строки 45–47

```
46 Инициализирует — : FDisplayClusterConfigurationJsonVector_426(0.f, 0.f, 0.f)
47 Пустое тело функции.
```

<a id="sym-803796"></a>

## FDisplayClusterConfigurationJsonVector_426::FDisplayClusterConfigurationJsonVector_426

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON426/DisplayClusterConfigurationJsonTypes_426.h, строка 49 · function

```
FDisplayClusterConfigurationJsonVector_426::FDisplayClusterConfigurationJsonVector_426(float _X,float _Y,float _Z)
```

AST · строки 49–51

```
50 Инициализирует — : X(_X), Y(_Y), Z(_Z)
51 Пустое тело функции.
```

<a id="sym-803797"></a>

## FDisplayClusterConfigurationJsonVector_426::FDisplayClusterConfigurationJsonVector_426

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON426/DisplayClusterConfigurationJsonTypes_426.h, строка 53 · function

```
FDisplayClusterConfigurationJsonVector_426::FDisplayClusterConfigurationJsonVector_426(const FVector & Vector)
```

AST · строки 53–55

```
54 Инициализирует — : FDisplayClusterConfigurationJsonVector_426(Vector.X, Vector.Y, Vector.Z)
55 Пустое тело функции.
```

<a id="sym-803798"></a>

## FDisplayClusterConfigurationJsonVector_426::ToVector

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON426/DisplayClusterConfigurationJsonTypes_426.h, строка 68 · function

```
FVector FDisplayClusterConfigurationJsonVector_426::ToVector(const FDisplayClusterConfigurationJsonVector_426 & Data)
```

Возвращает результат FVector с аргументами Data.X, Data.Y, Data.Z. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–71

```
70 Возвращает FVector(Data.X, Data.Y, Data.Z)
```

<a id="sym-803799"></a>

## FDisplayClusterConfigurationJsonVector_426::FromVector

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON426/DisplayClusterConfigurationJsonTypes_426.h, строка 73 · function

```
FDisplayClusterConfigurationJsonVector_426 FDisplayClusterConfigurationJsonVector_426::FromVector(const FVector & Vector)
```

Возвращает результат FDisplayClusterConfigurationJsonVector_426 с аргументами Vector.X, Vector.Y, Vector.Z. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–76

```
75 Возвращает FDisplayClusterConfigurationJsonVector_426(Vector.X, Vector.Y, Vector.Z)
```

<a id="sym-803800"></a>

## FDisplayClusterConfigurationJsonRotator_426::FDisplayClusterConfigurationJsonRotator_426

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON426/DisplayClusterConfigurationJsonTypes_426.h, строка 86 · function

```
FDisplayClusterConfigurationJsonRotator_426::FDisplayClusterConfigurationJsonRotator_426()
```

AST · строки 86–88

```
87 Инициализирует — : FDisplayClusterConfigurationJsonRotator_426(0.f, 0.f, 0.f)
88 Пустое тело функции.
```

<a id="sym-803801"></a>

## FDisplayClusterConfigurationJsonRotator_426::FDisplayClusterConfigurationJsonRotator_426

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON426/DisplayClusterConfigurationJsonTypes_426.h, строка 90 · function

```
FDisplayClusterConfigurationJsonRotator_426::FDisplayClusterConfigurationJsonRotator_426(float P,float Y,float R)
```

AST · строки 90–92

```
91 Инициализирует — : Pitch(P), Yaw(Y), Roll(R)
92 Пустое тело функции.
```

<a id="sym-803802"></a>

## FDisplayClusterConfigurationJsonRotator_426::FDisplayClusterConfigurationJsonRotator_426

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON426/DisplayClusterConfigurationJsonTypes_426.h, строка 94 · function

```
FDisplayClusterConfigurationJsonRotator_426::FDisplayClusterConfigurationJsonRotator_426(const FRotator & Rotator)
```

AST · строки 94–96

```
95 Инициализирует — : FDisplayClusterConfigurationJsonRotator_426(Rotator.Pitch, Rotator.Yaw, Rotator.Roll)
96 Пустое тело функции.
```

<a id="sym-803803"></a>

## FDisplayClusterConfigurationJsonRotator_426::ToRotator

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON426/DisplayClusterConfigurationJsonTypes_426.h, строка 109 · function

```
FRotator FDisplayClusterConfigurationJsonRotator_426::ToRotator(const FDisplayClusterConfigurationJsonRotator_426 & Data)
```

Возвращает результат FRotator с аргументами Data.Pitch, Data.Yaw, Data.Roll. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–112

```
111 Возвращает FRotator(Data.Pitch, Data.Yaw, Data.Roll)
```

<a id="sym-803804"></a>

## FDisplayClusterConfigurationJsonRotator_426::FromRotator

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON426/DisplayClusterConfigurationJsonTypes_426.h, строка 114 · function

```
FDisplayClusterConfigurationJsonRotator_426 FDisplayClusterConfigurationJsonRotator_426::FromRotator(const FRotator & Rotator)
```

Возвращает результат FDisplayClusterConfigurationJsonRotator_426 с аргументами Rotator.Pitch, Rotator.Yaw, Rotator.Roll. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–117

```
116 Возвращает FDisplayClusterConfigurationJsonRotator_426(Rotator.Pitch, Rotator.Yaw, Rotator.Roll)
```

<a id="sym-803805"></a>

## FDisplayClusterConfigurationJsonSizeInt_426::FDisplayClusterConfigurationJsonSizeInt_426

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON426/DisplayClusterConfigurationJsonTypes_426.h, строка 127 · function

```
FDisplayClusterConfigurationJsonSizeInt_426::FDisplayClusterConfigurationJsonSizeInt_426()
```

AST · строки 127–129

```
128 Инициализирует — : FDisplayClusterConfigurationJsonSizeInt_426(0, 0)
129 Пустое тело функции.
```

<a id="sym-803806"></a>

## FDisplayClusterConfigurationJsonSizeInt_426::FDisplayClusterConfigurationJsonSizeInt_426

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON426/DisplayClusterConfigurationJsonTypes_426.h, строка 131 · function

```
FDisplayClusterConfigurationJsonSizeInt_426::FDisplayClusterConfigurationJsonSizeInt_426(int W,int H)
```

AST · строки 131–133

```
132 Инициализирует — : Width(W), Height(H)
133 Пустое тело функции.
```

<a id="sym-803807"></a>

## FDisplayClusterConfigurationJsonSizeInt_426::ToPoint

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON426/DisplayClusterConfigurationJsonTypes_426.h, строка 143 · function

```
FIntPoint FDisplayClusterConfigurationJsonSizeInt_426::ToPoint(const FDisplayClusterConfigurationJsonSizeInt_426 & Data)
```

Возвращает результат FIntPoint с аргументами Data.Width, Data.Height. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 143–146

```
145 Возвращает FIntPoint(Data.Width, Data.Height)
```

<a id="sym-803808"></a>

## FDisplayClusterConfigurationJsonSizeInt_426::FromPoint

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON426/DisplayClusterConfigurationJsonTypes_426.h, строка 148 · function

```
FDisplayClusterConfigurationJsonSizeInt_426 FDisplayClusterConfigurationJsonSizeInt_426::FromPoint(const FIntPoint & Point)
```

Возвращает результат FDisplayClusterConfigurationJsonSizeInt_426 с аргументами Point.X, Point.Y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 148–151

```
150 Возвращает FDisplayClusterConfigurationJsonSizeInt_426(Point.X, Point.Y)
```

<a id="sym-803809"></a>

## FDisplayClusterConfigurationJsonSizeFloat_426::FDisplayClusterConfigurationJsonSizeFloat_426

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON426/DisplayClusterConfigurationJsonTypes_426.h, строка 161 · function

```
FDisplayClusterConfigurationJsonSizeFloat_426::FDisplayClusterConfigurationJsonSizeFloat_426()
```

AST · строки 161–163

```
162 Инициализирует — : FDisplayClusterConfigurationJsonSizeFloat_426(0.f, 0.f)
163 Пустое тело функции.
```

<a id="sym-803810"></a>

## FDisplayClusterConfigurationJsonSizeFloat_426::FDisplayClusterConfigurationJsonSizeFloat_426

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON426/DisplayClusterConfigurationJsonTypes_426.h, строка 165 · function

```
FDisplayClusterConfigurationJsonSizeFloat_426::FDisplayClusterConfigurationJsonSizeFloat_426(float W,float H)
```

AST · строки 165–167

```
166 Инициализирует — : Width(W), Height(H)
167 Пустое тело функции.
```

<a id="sym-803811"></a>

## FDisplayClusterConfigurationJsonSizeFloat_426::FDisplayClusterConfigurationJsonSizeFloat_426

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON426/DisplayClusterConfigurationJsonTypes_426.h, строка 169 · function

```
FDisplayClusterConfigurationJsonSizeFloat_426::FDisplayClusterConfigurationJsonSizeFloat_426(const FVector2D & Vector)
```

AST · строки 169–171

```
170 Инициализирует — : FDisplayClusterConfigurationJsonSizeFloat_426(Vector.X, Vector.Y)
171 Пустое тело функции.
```

<a id="sym-803812"></a>

## FDisplayClusterConfigurationJsonSizeFloat_426::ToVector

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON426/DisplayClusterConfigurationJsonTypes_426.h, строка 181 · function

```
FVector2D FDisplayClusterConfigurationJsonSizeFloat_426::ToVector(const FDisplayClusterConfigurationJsonSizeFloat_426 & Data)
```

Возвращает результат FVector2D с аргументами Data.Width, Data.Height. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 181–184

```
183 Возвращает FVector2D(Data.Width, Data.Height)
```

<a id="sym-803813"></a>

## FDisplayClusterConfigurationJsonSizeFloat_426::FromVector

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON426/DisplayClusterConfigurationJsonTypes_426.h, строка 186 · function

```
FDisplayClusterConfigurationJsonSizeFloat_426 FDisplayClusterConfigurationJsonSizeFloat_426::FromVector(const FVector2D & Vector)
```

Возвращает результат FDisplayClusterConfigurationJsonSizeFloat_426 с аргументами Vector.X, Vector.Y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 186–189

```
188 Возвращает FDisplayClusterConfigurationJsonSizeFloat_426(Vector.X, Vector.Y)
```

<a id="sym-803814"></a>

## FDisplayClusterConfigurationJsonSceneComponentXform_426::FDisplayClusterConfigurationJsonSceneComponentXform_426

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON426/DisplayClusterConfigurationJsonTypes_426.h, строка 220 · function

```
FDisplayClusterConfigurationJsonSceneComponentXform_426::FDisplayClusterConfigurationJsonSceneComponentXform_426()
```

AST · строки 220–222

```
221 Инициализирует — : FDisplayClusterConfigurationJsonSceneComponentXform_426(FString(), FVector::ZeroVector, FRotator::ZeroRotator)
222 Пустое тело функции.
```

<a id="sym-803815"></a>

## FDisplayClusterConfigurationJsonSceneComponentXform_426::FDisplayClusterConfigurationJsonSceneComponentXform_426

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON426/DisplayClusterConfigurationJsonTypes_426.h, строка 224 · function

```
FDisplayClusterConfigurationJsonSceneComponentXform_426::FDisplayClusterConfigurationJsonSceneComponentXform_426(const FString & InParent,const FVector & InLocation,const FRotator & InRotation)
```

AST · строки 224–228

```
225 Инициализирует — : Parent(InParent) , Location(InLocation) , Rotation(InRotation)
228 Пустое тело функции.
```

<a id="sym-803816"></a>

## FDisplayClusterConfigurationJsonSceneComponentCamera_426::FDisplayClusterConfigurationJsonSceneComponentCamera_426

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON426/DisplayClusterConfigurationJsonTypes_426.h, строка 248 · function

```
FDisplayClusterConfigurationJsonSceneComponentCamera_426::FDisplayClusterConfigurationJsonSceneComponentCamera_426()
```

AST · строки 248–250

```
249 Инициализирует — : FDisplayClusterConfigurationJsonSceneComponentCamera_426(FString(), FVector::ZeroVector, FRotator::ZeroRotator, 0.064f, false, DisplayClusterConfigurationStrings::config::scene::camera::CameraStereoOffsetNone)
250 Пустое тело функции.
```

<a id="sym-803817"></a>

## FDisplayClusterConfigurationJsonSceneComponentCamera_426::FDisplayClusterConfigurationJsonSceneComponentCamera_426

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON426/DisplayClusterConfigurationJsonTypes_426.h, строка 252 · function

```
FDisplayClusterConfigurationJsonSceneComponentCamera_426::FDisplayClusterConfigurationJsonSceneComponentCamera_426(const FString & InParent,const FVector & InLocation,const FRotator & InRotation,float InInterpupillaryDistance,bool bInSwapEyes,FString InStereoOffset)
```

AST · строки 252–257

```
253 Инициализирует — : FDisplayClusterConfigurationJsonSceneComponentXform_426(InParent, InLocation, InRotation) , InterpupillaryDistance(InInterpupillaryDistance) , SwapEyes(bInSwapEyes) , StereoOffset(InStereoOffset)
257 Пустое тело функции.
```

<a id="sym-803818"></a>

## FDisplayClusterConfigurationJsonSceneComponentScreen_426::FDisplayClusterConfigurationJsonSceneComponentScreen_426

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON426/DisplayClusterConfigurationJsonTypes_426.h, строка 277 · function

```
FDisplayClusterConfigurationJsonSceneComponentScreen_426::FDisplayClusterConfigurationJsonSceneComponentScreen_426()
```

AST · строки 277–279

```
278 Инициализирует — : FDisplayClusterConfigurationJsonSceneComponentScreen_426(FString(), FVector::ZeroVector, FRotator::ZeroRotator, FVector2D::ZeroVector)
279 Пустое тело функции.
```

<a id="sym-803819"></a>

## FDisplayClusterConfigurationJsonSceneComponentScreen_426::FDisplayClusterConfigurationJsonSceneComponentScreen_426

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON426/DisplayClusterConfigurationJsonTypes_426.h, строка 281 · function

```
FDisplayClusterConfigurationJsonSceneComponentScreen_426::FDisplayClusterConfigurationJsonSceneComponentScreen_426(const FString & InParent,const FVector & InLocation,const FRotator & InRotation,const FVector2D & InSize)
```

AST · строки 281–284

```
282 Инициализирует — : FDisplayClusterConfigurationJsonSceneComponentXform_426(InParent, InLocation, InRotation) , Size(InSize)
284 Пустое тело функции.
```

<a id="sym-803820"></a>

## JSON427::DisplayClusterConfigurationJsonHelpers::ToString

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON427/DisplayClusterConfigurationJsonHelpers_427.h, строка 39 · prototype

```
FString JSON427::DisplayClusterConfigurationJsonHelpers::ToString(const ConvertFrom & From)
```

Комментарий исходника

```

TYPE --> STRING
```

<a id="sym-803821"></a>

## JSON427::DisplayClusterConfigurationJsonHelpers::FromString

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON427/DisplayClusterConfigurationJsonHelpers_427.h, строка 45 · prototype

```
ConvertTo JSON427::DisplayClusterConfigurationJsonHelpers::FromString(const FString & From)
```

Комментарий исходника

```

STRING --> TYPE
```

<a id="sym-803822"></a>

## JSON427::DisplayClusterConfigurationJsonHelpers::ToString

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON427/DisplayClusterConfigurationJsonHelpers_427.h, строка 51 · function

```
FString JSON427::DisplayClusterConfigurationJsonHelpers::ToString(const EDisplayClusterConfigurationEyeStereoOffset & From)
```

Границы Ctags · строки 51–70

```
53 Выбор ветви — switch (From)
55   Ветка EDisplayClusterConfigurationEyeStereoOffset::None
56     Возвращает DisplayClusterConfigurationStrings::config::scene::camera::CameraStereoOffsetNone
58   Ветка EDisplayClusterConfigurationEyeStereoOffset::Left
59     Возвращает DisplayClusterConfigurationStrings::config::scene::camera::CameraStereoOffsetLeft
61   Ветка EDisplayClusterConfigurationEyeStereoOffset::Right
62     Возвращает DisplayClusterConfigurationStrings::config::scene::camera::CameraStereoOffsetRight
64   Ветка default
65     Вызывает UE_LOGF(LogDisplayClusterConfiguration, Error, "Unexpected camera stereo offset type")
66     Выходит из ближайшего цикла или switch — break;
69 Возвращает DisplayClusterConfigurationStrings::config::scene::camera::CameraStereoOffsetNone
```

<a id="sym-803823"></a>

## JSON427::DisplayClusterConfigurationJsonHelpers::FromString

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON427/DisplayClusterConfigurationJsonHelpers_427.h, строка 73 · function

```
EDisplayClusterConfigurationEyeStereoOffset JSON427::DisplayClusterConfigurationJsonHelpers::FromString(const FString & From)
```

Границы Ctags · строки 73–91

```
75 Объявляет — EDisplayClusterConfigurationEyeStereoOffset Result = EDisplayClusterConfigurationEyeStereoOffset::None;
77 Если (From.Equals(DisplayClusterConfigurationStrings::config::scene::camera::CameraStereoOffsetNone, ESearchCase::IgnoreCase))
79   Записывает в Result значение EDisplayClusterConfigurationEyeStereoOffset::None
81 Иначе
81   Если (From.Equals(DisplayClusterConfigurationStrings::config::scene::camera::CameraStereoOffsetLeft, ESearchCase::IgnoreCase))
83     Записывает в Result значение EDisplayClusterConfigurationEyeStereoOffset::Left
85   Иначе
85     Если (From.Equals(DisplayClusterConfigurationStrings::config::scene::camera::CameraStereoOffsetRight, ESearchCase::IgnoreCase))
87       Записывает в Result значение EDisplayClusterConfigurationEyeStereoOffset::Right
90 Возвращает Result
```

<a id="sym-803824"></a>

## JSON427::DisplayClusterConfigurationJsonHelpers::ToString

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON427/DisplayClusterConfigurationJsonHelpers_427.h, строка 95 · function

```
FString JSON427::DisplayClusterConfigurationJsonHelpers::ToString(const EDisplayClusterConfigurationViewportOverscanMode & InOverscanMode)
```

Границы Ctags · строки 95–111

```
97 Выбор ветви — switch (InOverscanMode)
99   Ветка EDisplayClusterConfigurationViewportOverscanMode::Pixels
100     Возвращает JSON427::config::node::viewport::overscan::OverscanPixels
102   Ветка EDisplayClusterConfigurationViewportOverscanMode::Percent
103     Возвращает JSON427::config::node::viewport::overscan::OverscanPercent
105   Ветка default
106     Вызывает UE_LOGF(LogDisplayClusterConfiguration, Error, "Unexpected overscan type")
107     Выходит из ближайшего цикла или switch — break;
110 Возвращает JSON427::config::node::viewport::overscan::OverscanNone
```

<a id="sym-803825"></a>

## JSON427::DisplayClusterConfigurationJsonHelpers::FromString

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON427/DisplayClusterConfigurationJsonHelpers_427.h, строка 114 · function

```
EDisplayClusterConfigurationViewportOverscanMode JSON427::DisplayClusterConfigurationJsonHelpers::FromString(const FString & InOverscanModeString)
```

Границы Ctags · строки 114–128

```
116 Объявляет — EDisplayClusterConfigurationViewportOverscanMode Result = EDisplayClusterConfigurationViewportOverscanMode::Percent;
118 Если (InOverscanModeString.Equals(JSON427::config::node::viewport::overscan::OverscanPixels, ESearchCase::IgnoreCase))
120   Записывает в Result значение EDisplayClusterConfigurationViewportOverscanMode::Pixels
122 Иначе
122   Если (InOverscanModeString.Equals(JSON427::config::node::viewport::overscan::OverscanPercent, ESearchCase::IgnoreCase))
124     Записывает в Result значение EDisplayClusterConfigurationViewportOverscanMode::Percent
127 Возвращает Result
```

<a id="sym-803826"></a>

## JSON427::FDisplayClusterConfigurationJsonParser::LoadData

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON427/DisplayClusterConfigurationJsonParser_427.cpp, строка 20 · function

```
UDisplayClusterConfigurationData * JSON427::FDisplayClusterConfigurationJsonParser::LoadData(const FString & FilePath,UObject * Owner)
```

AST · строки 20–46

```
22 Записывает в ConfigDataOwner значение Owner
24 Объявляет — FString JsonText;
27 Если (!FFileHelper::LoadFileToString(JsonText, *FilePath))
29   Вызывает UE_LOGF(LogDisplayClusterConfiguration, Error, "Couldn't read file: %ls", *FilePath)
30   Возвращает nullptr
33 Вызывает UE_LOGF(LogDisplayClusterConfiguration, Log, "nDisplay json configuration: %ls", *JsonText)
36 Если (!FJsonObjectConverter::JsonObjectStringToUStruct<FDisplayClusterConfigurationJsonContainer_427>(JsonText, &JsonData, 0, 0))
38   Вызывает UE_LOGF(LogDisplayClusterConfiguration, Error, "Couldn't deserialize json file: %ls", *FilePath)
39   Возвращает nullptr
42 Записывает в ConfigFile значение FilePath
45 Возвращает ConvertDataToInternalTypes()
```

<a id="sym-803827"></a>

## JSON427::FDisplayClusterConfigurationJsonParser::SaveData

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON427/DisplayClusterConfigurationJsonParser_427.cpp, строка 48 · function

```
bool JSON427::FDisplayClusterConfigurationJsonParser::SaveData(const UDisplayClusterConfigurationData * ConfigData,const FString & FilePath)
```

AST · строки 48–52

```
50 Вызывает UE_LOGF(LogDisplayClusterConfiguration, Error, "Export to JSON 427 is not supported. Use JSON 500 exporter.")
51 Возвращает false
```

<a id="sym-803828"></a>

## JSON427::FDisplayClusterConfigurationJsonParser::AsString

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON427/DisplayClusterConfigurationJsonParser_427.cpp, строка 54 · function

```
bool JSON427::FDisplayClusterConfigurationJsonParser::AsString(const UDisplayClusterConfigurationData * ConfigData,FString & OutString)
```

AST · строки 54–58

```
56 Вызывает UE_LOGF(LogDisplayClusterConfiguration, Error, "Export to JSON 427 is not supported. Use JSON 500 exporter.")
57 Возвращает false
```

<a id="sym-803829"></a>

## JSON427::FDisplayClusterConfigurationJsonParser::ConvertDataToInternalTypes

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON427/DisplayClusterConfigurationJsonParser_427.cpp, строка 60 · function

```
UDisplayClusterConfigurationData * JSON427::FDisplayClusterConfigurationJsonParser::ConvertDataToInternalTypes()
```

AST · строки 60–254

```
62 Объявляет — UDisplayClusterConfigurationData* Config = UDisplayClusterConfigurationData::CreateNewConfigData(ConfigDataOwner, RF_MarkAsRootSet);
63 Вызывает check(Config && Config->Scene && Config->Cluster)
66 Записывает в Config->Meta.ImportDataSource значение EDisplayClusterConfigurationDataSource::Json
67 Записывает в Config->Meta.ImportFilePath значение ConfigFile
69 Объявляет — const FDisplayClusterConfigurationJsonNdisplay_427& CfgJson = JsonData.nDisplay;
72 Записывает в Config->Info.Version значение CfgJson.Version
73 Записывает в Config->Info.Description значение CfgJson.Description
74 Записывает в Config->Info.AssetPath значение CfgJson.AssetPath
77 Записывает в Config->bFollowLocalPlayerCamera значение CfgJson.Misc.bFollowLocalPlayerCamera
78 Записывает в Config->bExitOnEsc значение CfgJson.Misc.bExitOnEsc
83 Перебор — for (const TPair<FString, FDisplayClusterConfigurationJsonSceneComponentCamera_427>& CfgComp : CfgJson.Scene.Cameras)
85   Объявляет — UDisplayClusterConfigurationSceneComponentCamera* Comp = NewObject<UDisplayClusterConfigurationSceneComponentCamera>(Config->Scene, *CfgComp.Key, RF_Transactional);
86   Вызывает check(Comp)
89   Записывает в Comp->ParentId значение CfgComp.Value.ParentId
90   Записывает в Comp->Location значение FDisplayClusterConfigurationJsonVector_427::ToVector(CfgComp.Value.Location)
91   Записывает в Comp->Rotation значение FDisplayClusterConfigurationJsonRotator_427::ToRotator(CfgComp.Value.Rotation)
93   Записывает в Comp->InterpupillaryDistance значение CfgComp.Value.InterpupillaryDistance
94   Записывает в Comp->bSwapEyes значение CfgComp.Value.SwapEyes
95   Записывает в Comp->StereoOffset значение DisplayClusterConfigurationJsonHelpers::FromString<EDisplayClusterConfigurationEyeStereoOffset>(CfgComp.Value.StereoOffset)
97   Вызывает Config->Scene->Cameras.Emplace(CfgComp.Key, Comp)
101 Перебор — for (const TPair<FString, FDisplayClusterConfigurationJsonSceneComponentScreen_427>& CfgComp : CfgJson.Scene.Screens)
103   Объявляет — UDisplayClusterConfigurationSceneComponentScreen* Comp = NewObject<UDisplayClusterConfigurationSceneComponentScreen>(Config->Scene, *CfgComp.Key, RF_Transactional);
104   Вызывает check(Comp)
107   Записывает в Comp->ParentId значение CfgComp.Value.ParentId
108   Записывает в Comp->Location значение FDisplayClusterConfigurationJsonVector_427::ToVector(CfgComp.Value.Location)
109   Записывает в Comp->Rotation значение FDisplayClusterConfigurationJsonRotator_427::ToRotator(CfgComp.Value.Rotation)
111   Записывает в Comp->Size значение FDisplayClusterConfigurationJsonSizeFloat_427::ToVector(CfgComp.Value.Size)
113   Вызывает Config->Scene->Screens.Emplace(CfgComp.Key, Comp)
117 Перебор — for (const TPair<FString, FDisplayClusterConfigurationJsonSceneComponentXform_427>& CfgComp : CfgJson.Scene.Xforms)
119   Объявляет — UDisplayClusterConfigurationSceneComponentXform* Comp = NewObject<UDisplayClusterConfigurationSceneComponentXform>(Config->Scene, *CfgComp.Key, RF_Transactional);
120   Вызывает check(Comp)
123   Записывает в Comp->ParentId значение CfgComp.Value.ParentId
124   Записывает в Comp->Location значение FDisplayClusterConfigurationJsonVector_427::ToVector(CfgComp.Value.Location)
125   Записывает в Comp->Rotation значение FDisplayClusterConfigurationJsonRotator_427::ToRotator(CfgComp.Value.Rotation)
127   Вызывает Config->Scene->Xforms.Emplace(CfgComp.Key, Comp)
135 Записывает в Config->Cluster->PrimaryNode.Id значение CfgJson.Cluster.MasterNode.Id
137 Объявляет — const uint16* ClusterSyncPort = CfgJson.Cluster.MasterNode.Ports.Find(DisplayClusterConfigurationStrings::config::cluster::ports::PortClusterSync);
138 Записывает в Config->Cluster->PrimaryNode.Ports.ClusterSync значение (ClusterSyncPort ? *ClusterSyncPort : 41001)
140 Объявляет — const uint16* ClusterEventsJsonPort = CfgJson.Cluster.MasterNode.Ports.Find(DisplayClusterConfigurationStrings::config::cluster::ports::PortClusterEventsJson);
141 Записывает в Config->Cluster->PrimaryNode.Ports.ClusterEventsJson значение (ClusterEventsJsonPort ? *ClusterEventsJsonPort : 41003)
143 Объявляет — const uint16* ClusterEventsBinaryPort = CfgJson.Cluster.MasterNode.Ports.Find(DisplayClusterConfigurationStrings::config::cluster::ports::PortClusterEventsBinary);
144 Записывает в Config->Cluster->PrimaryNode.Ports.ClusterEventsBinary значение (ClusterEventsBinaryPort ? *ClusterEventsBinaryPort : 41004)
150 Записывает в Config->Cluster->Sync.InputSyncPolicy.Type значение CfgJson.Cluster.Sync.InputSyncPolicy.Type
151 Записывает в Config->Cluster->Sync.InputSyncPolicy.Parameters значение CfgJson.Cluster.Sync.InputSyncPolicy.Parameters
154 Записывает в Config->Cluster->Sync.RenderSyncPolicy.Type значение CfgJson.Cluster.Sync.RenderSyncPolicy.Type
155 Записывает в Config->Cluster->Sync.RenderSyncPolicy.Parameters значение CfgJson.Cluster.Sync.RenderSyncPolicy.Parameters
160 Записывает в Config->Cluster->Network.ConnectRetriesAmount значение DisplayClusterHelpers::map::template ExtractValueFromString( CfgJson.Cluster.Network, FString(DisplayClusterConfigurationStrings::config::cluster::network::NetConnectRetriesAmount), (uint32)15)
163 Записывает в Config->Cluster->Network.ConnectRetryDelay значение DisplayClusterHelpers::map::template ExtractValueFromString( CfgJson.Cluster.Network, FString(DisplayClusterConfigurationStrings::config::cluster::network::NetConnectRetryDelay), (uint32)1000)
166 Записывает в Config->Cluster->Network.GameStartBarrierTimeout значение DisplayClusterHelpers::map::template ExtractValueFromString( CfgJson.Cluster.Network, FString(DisplayClusterConfigurationStrings::config::cluster::network::NetGameStartBarrierTimeout), (uint32)30000)
169 Записывает в Config->Cluster->Network.FrameStartBarrierTimeout значение DisplayClusterHelpers::map::template ExtractValueFromString( CfgJson.Cluster.Network, FString(DisplayClusterConfigurationStrings::config::cluster::network::NetFrameStartBarrierTimeout), (uint32)5000)
172 Записывает в Config->Cluster->Network.FrameEndBarrierTimeout значение DisplayClusterHelpers::map::template ExtractValueFromString( CfgJson.Cluster.Network, FString(DisplayClusterConfigurationStrings::config::cluster::network::NetFrameEndBarrierTimeout), (uint32)5000)
175 Записывает в Config->Cluster->Network.RenderSyncBarrierTimeout значение DisplayClusterHelpers::map::template ExtractValueFromString( CfgJson.Cluster.Network, FString(DisplayClusterConfigurationStrings::config::cluster::network::NetRenderSyncBarrierTimeout), (uint32)5000)
180 Перебор — for (const TPair<FString, FDisplayClusterConfigurationJsonClusterNode_427>& CfgNode : CfgJson.Cluster.Nodes)
182   Объявляет — UDisplayClusterConfigurationClusterNode* Node = NewObject<UDisplayClusterConfigurationClusterNode>(Config->Cluster, *CfgNode.Key, RF_Transactional);
183   Вызывает check(Node)
186   Записывает в Node->Host значение CfgNode.Value.Host
187   Записывает в Node->bIsSoundEnabled значение CfgNode.Value.Sound
188   Записывает в Node->bIsFullscreen значение CfgNode.Value.FullScreen
189   Записывает в Node->WindowRect значение FDisplayClusterConfigurationRectangle(CfgNode.Value.Window.X, CfgNode.Value.Window.Y, CfgNode.Value.Window.W, CfgNode.Value.Window.H)
192   Перебор — for (const TPair<FString, FDisplayClusterConfigurationJsonViewport_427>& CfgViewport : CfgNode.Value.Viewports)
194     Объявляет — UDisplayClusterConfigurationViewport* Viewport = NewObject<UDisplayClusterConfigurationViewport>(Node, *CfgViewport.Key, RF_Transactional | RF_ArchetypeObject | RF_Public);
195     Вызывает check(Viewport)
198     Записывает в Viewport->RenderSettings.BufferRatio значение CfgViewport.Value.BufferRatio
199     Записывает в Viewport->Camera значение CfgViewport.Value.Camera
200     Записывает в Viewport->Region значение FDisplayClusterConfigurationRectangle(CfgViewport.Value.Region.X, CfgViewport.Value.Region.Y, CfgViewport.Value.Region.W, CfgViewport.Value.Region.H)
201     Записывает в Viewport->GPUIndex значение CfgViewport.Value.GPUIndex
204     Записывает в Viewport->ProjectionPolicy.Type значение CfgViewport.Value.ProjectionPolicy.Type
205     Записывает в Viewport->ProjectionPolicy.Parameters значение CfgViewport.Value.ProjectionPolicy.Parameters
207     Записывает в Viewport->RenderSettings.Overscan.Mode значение DisplayClusterConfigurationJsonHelpers::FromString<EDisplayClusterConfigurationViewportOverscanMode>(CfgViewport.Value.Overscan.Mode)
208     Записывает в Viewport->RenderSettings.Overscan.bEnabled значение CfgViewport.Value.Overscan.bEnabled
209     Записывает в Viewport->RenderSettings.Overscan.bOversize значение CfgViewport.Value.Overscan.Oversize
210     Записывает в Viewport->RenderSettings.Overscan.Left значение CfgViewport.Value.Overscan.Left
211     Записывает в Viewport->RenderSettings.Overscan.Right значение CfgViewport.Value.Overscan.Right
212     Записывает в Viewport->RenderSettings.Overscan.Top значение CfgViewport.Value.Overscan.Top
213     Записывает в Viewport->RenderSettings.Overscan.Bottom значение CfgViewport.Value.Overscan.Bottom
216     Вызывает Node->Viewports.Emplace(CfgViewport.Key, Viewport)
220   Перебор — for (const TPair<FString, FDisplayClusterConfigurationJsonPostprocess_427>& CfgPostprocess : CfgNode.Value.Postprocess)
222     Объявляет — FDisplayClusterConfigurationPostprocess PostprocessOperation;
224     Записывает в PostprocessOperation.Type значение CfgPostprocess.Value.Type
225     Записывает в PostprocessOperation.Parameters значение CfgPostprocess.Value.Parameters
227     Вызывает Node->Postprocess.Emplace(CfgPostprocess.Key, PostprocessOperation)
231   Записывает в Node->OutputRemap.bEnable значение CfgNode.Value.OutputRemap.bEnable
232   Записывает в Node->OutputRemap.DataSource значение (CfgNode.Value.OutputRemap.DataSource == "file") ? EDisplayClusterConfigurationFramePostProcess_OutputRemapSource::ExternalFile : EDisplayClusterConfigurationFramePostProcess_OutputRemapSource::StaticMesh
233   Записывает в Node->OutputRemap.ExternalFile значение CfgNode.Value.OutputRemap.ExternalFile
235   Если (!CfgNode.Value.OutputRemap.StaticMeshAsset.IsEmpty())
237     Записывает в Node->OutputRemap.StaticMesh значение Cast<UStaticMesh>(StaticLoadObject(UStaticMesh::StaticClass(), nullptr, *CfgNode.Value.OutputRemap.StaticMeshAsset))
241   Вызывает Config->Cluster->Nodes.Emplace(CfgNode.Key, Node)
246 Записывает в Config->CustomParameters значение CfgJson.CustomParameters
249 Записывает в Config->Diagnostics.bSimulateLag значение CfgJson.Diagnostics.SimulateLag
250 Записывает в Config->Diagnostics.MinLagTime значение CfgJson.Diagnostics.MinLagTime
251 Записывает в Config->Diagnostics.MaxLagTime значение CfgJson.Diagnostics.MaxLagTime
253 Возвращает Config
```

<a id="sym-803830"></a>

## JSON427::FDisplayClusterConfigurationJsonParser::ConvertDataToExternalTypes

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON427/DisplayClusterConfigurationJsonParser_427.cpp, строка 256 · function

```
bool JSON427::FDisplayClusterConfigurationJsonParser::ConvertDataToExternalTypes(const UDisplayClusterConfigurationData * Config)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 256–260

```
259 Возвращает false
```

<a id="sym-803831"></a>

## JSON427::FDisplayClusterConfigurationJsonParser::FDisplayClusterConfigurationJsonParser

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON427/DisplayClusterConfigurationJsonParser_427.h, строка 21 · prototype

```
JSON427::FDisplayClusterConfigurationJsonParser::FDisplayClusterConfigurationJsonParser()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-803832"></a>

## JSON427::FDisplayClusterConfigurationJsonParser::~FDisplayClusterConfigurationJsonParser

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON427/DisplayClusterConfigurationJsonParser_427.h, строка 22 · prototype

```
JSON427::FDisplayClusterConfigurationJsonParser::~FDisplayClusterConfigurationJsonParser()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-803833"></a>

## JSON427::FDisplayClusterConfigurationJsonParser::LoadData

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON427/DisplayClusterConfigurationJsonParser_427.h, строка 26 · prototype

```
UDisplayClusterConfigurationData * JSON427::FDisplayClusterConfigurationJsonParser::LoadData(const FString & FilePath,UObject * Owner=nullptr)
```

[Разбор связанной реализации](symbols-0804.md#sym-803826)

Комментарий исходника

```
Load data from a specified file
```

<a id="sym-803834"></a>

## JSON427::FDisplayClusterConfigurationJsonParser::SaveData

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON427/DisplayClusterConfigurationJsonParser_427.h, строка 29 · prototype

```
bool JSON427::FDisplayClusterConfigurationJsonParser::SaveData(const UDisplayClusterConfigurationData * ConfigData,const FString & FilePath)
```

[Разбор связанной реализации](symbols-0804.md#sym-803827)

Комментарий исходника

```
Save data to a specified file
```

<a id="sym-803835"></a>

## JSON427::FDisplayClusterConfigurationJsonParser::AsString

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON427/DisplayClusterConfigurationJsonParser_427.h, строка 32 · prototype

```
bool JSON427::FDisplayClusterConfigurationJsonParser::AsString(const UDisplayClusterConfigurationData * ConfigData,FString & OutString)
```

[Разбор связанной реализации](symbols-0804.md#sym-803828)

Комментарий исходника

```
Convert configuration to string
```

<a id="sym-803836"></a>

## JSON427::FDisplayClusterConfigurationJsonParser::ConvertDataToInternalTypes

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON427/DisplayClusterConfigurationJsonParser_427.h, строка 36 · prototype

```
UDisplayClusterConfigurationData * JSON427::FDisplayClusterConfigurationJsonParser::ConvertDataToInternalTypes()
```

[Разбор связанной реализации](symbols-0804.md#sym-803829)

Комментарий исходника

```
[import data] Fill generic data container with parsed information
```

<a id="sym-803837"></a>

## JSON427::FDisplayClusterConfigurationJsonParser::ConvertDataToExternalTypes

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON427/DisplayClusterConfigurationJsonParser_427.h, строка 38 · prototype

```
bool JSON427::FDisplayClusterConfigurationJsonParser::ConvertDataToExternalTypes(const UDisplayClusterConfigurationData * InData)
```

[Разбор связанной реализации](symbols-0804.md#sym-803830)

Комментарий исходника

```
[export data] Extract data from generic container to specific containers
```

<a id="sym-803838"></a>

## FDisplayClusterConfigurationJsonRectangle_427::FDisplayClusterConfigurationJsonRectangle_427

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON427/DisplayClusterConfigurationJsonTypes_427.h, строка 16 · function

```
FDisplayClusterConfigurationJsonRectangle_427::FDisplayClusterConfigurationJsonRectangle_427()
```

AST · строки 16–18

```
17 Инициализирует — : X(0), Y(0), W(0), H(0)
18 Пустое тело функции.
```

<a id="sym-803839"></a>

## FDisplayClusterConfigurationJsonRectangle_427::FDisplayClusterConfigurationJsonRectangle_427

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON427/DisplayClusterConfigurationJsonTypes_427.h, строка 20 · function

```
FDisplayClusterConfigurationJsonRectangle_427::FDisplayClusterConfigurationJsonRectangle_427(int32 _X,int32 _Y,int32 _W,int32 _H)
```

AST · строки 20–22

```
21 Инициализирует — : X(_X), Y(_Y), W(_W), H(_H)
22 Пустое тело функции.
```

<a id="sym-803840"></a>

## FDisplayClusterConfigurationJsonVector_427::FDisplayClusterConfigurationJsonVector_427

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON427/DisplayClusterConfigurationJsonTypes_427.h, строка 45 · function

```
FDisplayClusterConfigurationJsonVector_427::FDisplayClusterConfigurationJsonVector_427()
```

AST · строки 45–47

```
46 Инициализирует — : FDisplayClusterConfigurationJsonVector_427(0.f, 0.f, 0.f)
47 Пустое тело функции.
```

<a id="sym-803841"></a>

## FDisplayClusterConfigurationJsonVector_427::FDisplayClusterConfigurationJsonVector_427

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON427/DisplayClusterConfigurationJsonTypes_427.h, строка 49 · function

```
FDisplayClusterConfigurationJsonVector_427::FDisplayClusterConfigurationJsonVector_427(float _X,float _Y,float _Z)
```

AST · строки 49–51

```
50 Инициализирует — : X(_X), Y(_Y), Z(_Z)
51 Пустое тело функции.
```

<a id="sym-803842"></a>

## FDisplayClusterConfigurationJsonVector_427::FDisplayClusterConfigurationJsonVector_427

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON427/DisplayClusterConfigurationJsonTypes_427.h, строка 53 · function

```
FDisplayClusterConfigurationJsonVector_427::FDisplayClusterConfigurationJsonVector_427(const FVector & Vector)
```

AST · строки 53–55

```
54 Инициализирует — : FDisplayClusterConfigurationJsonVector_427(Vector.X, Vector.Y, Vector.Z)
55 Пустое тело функции.
```

<a id="sym-803843"></a>

## FDisplayClusterConfigurationJsonVector_427::ToVector

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON427/DisplayClusterConfigurationJsonTypes_427.h, строка 68 · function

```
FVector FDisplayClusterConfigurationJsonVector_427::ToVector(const FDisplayClusterConfigurationJsonVector_427 & Data)
```

Возвращает результат FVector с аргументами Data.X, Data.Y, Data.Z. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–71

```
70 Возвращает FVector(Data.X, Data.Y, Data.Z)
```

<a id="sym-803844"></a>

## FDisplayClusterConfigurationJsonVector_427::FromVector

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON427/DisplayClusterConfigurationJsonTypes_427.h, строка 73 · function

```
FDisplayClusterConfigurationJsonVector_427 FDisplayClusterConfigurationJsonVector_427::FromVector(const FVector & Vector)
```

Возвращает результат FDisplayClusterConfigurationJsonVector_427 с аргументами Vector.X, Vector.Y, Vector.Z. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–76

```
75 Возвращает FDisplayClusterConfigurationJsonVector_427(Vector.X, Vector.Y, Vector.Z)
```

<a id="sym-803845"></a>

## FDisplayClusterConfigurationJsonRotator_427::FDisplayClusterConfigurationJsonRotator_427

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON427/DisplayClusterConfigurationJsonTypes_427.h, строка 86 · function

```
FDisplayClusterConfigurationJsonRotator_427::FDisplayClusterConfigurationJsonRotator_427()
```

AST · строки 86–88

```
87 Инициализирует — : FDisplayClusterConfigurationJsonRotator_427(0.f, 0.f, 0.f)
88 Пустое тело функции.
```

<a id="sym-803846"></a>

## FDisplayClusterConfigurationJsonRotator_427::FDisplayClusterConfigurationJsonRotator_427

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON427/DisplayClusterConfigurationJsonTypes_427.h, строка 90 · function

```
FDisplayClusterConfigurationJsonRotator_427::FDisplayClusterConfigurationJsonRotator_427(float P,float Y,float R)
```

AST · строки 90–92

```
91 Инициализирует — : Pitch(P), Yaw(Y), Roll(R)
92 Пустое тело функции.
```

<a id="sym-803847"></a>

## FDisplayClusterConfigurationJsonRotator_427::FDisplayClusterConfigurationJsonRotator_427

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON427/DisplayClusterConfigurationJsonTypes_427.h, строка 94 · function

```
FDisplayClusterConfigurationJsonRotator_427::FDisplayClusterConfigurationJsonRotator_427(const FRotator & Rotator)
```

AST · строки 94–96

```
95 Инициализирует — : FDisplayClusterConfigurationJsonRotator_427(Rotator.Pitch, Rotator.Yaw, Rotator.Roll)
96 Пустое тело функции.
```

<a id="sym-803848"></a>

## FDisplayClusterConfigurationJsonRotator_427::ToRotator

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON427/DisplayClusterConfigurationJsonTypes_427.h, строка 109 · function

```
FRotator FDisplayClusterConfigurationJsonRotator_427::ToRotator(const FDisplayClusterConfigurationJsonRotator_427 & Data)
```

Возвращает результат FRotator с аргументами Data.Pitch, Data.Yaw, Data.Roll. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–112

```
111 Возвращает FRotator(Data.Pitch, Data.Yaw, Data.Roll)
```

<a id="sym-803849"></a>

## FDisplayClusterConfigurationJsonRotator_427::FromRotator

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON427/DisplayClusterConfigurationJsonTypes_427.h, строка 114 · function

```
FDisplayClusterConfigurationJsonRotator_427 FDisplayClusterConfigurationJsonRotator_427::FromRotator(const FRotator & Rotator)
```

Возвращает результат FDisplayClusterConfigurationJsonRotator_427 с аргументами Rotator.Pitch, Rotator.Yaw, Rotator.Roll. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–117

```
116 Возвращает FDisplayClusterConfigurationJsonRotator_427(Rotator.Pitch, Rotator.Yaw, Rotator.Roll)
```

<a id="sym-803850"></a>

## FDisplayClusterConfigurationJsonSizeInt_427::FDisplayClusterConfigurationJsonSizeInt_427

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON427/DisplayClusterConfigurationJsonTypes_427.h, строка 127 · function

```
FDisplayClusterConfigurationJsonSizeInt_427::FDisplayClusterConfigurationJsonSizeInt_427()
```

AST · строки 127–129

```
128 Инициализирует — : FDisplayClusterConfigurationJsonSizeInt_427(0, 0)
129 Пустое тело функции.
```

<a id="sym-803851"></a>

## FDisplayClusterConfigurationJsonSizeInt_427::FDisplayClusterConfigurationJsonSizeInt_427

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON427/DisplayClusterConfigurationJsonTypes_427.h, строка 131 · function

```
FDisplayClusterConfigurationJsonSizeInt_427::FDisplayClusterConfigurationJsonSizeInt_427(int W,int H)
```

AST · строки 131–133

```
132 Инициализирует — : Width(W), Height(H)
133 Пустое тело функции.
```

<a id="sym-803852"></a>

## FDisplayClusterConfigurationJsonSizeInt_427::ToPoint

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON427/DisplayClusterConfigurationJsonTypes_427.h, строка 143 · function

```
FIntPoint FDisplayClusterConfigurationJsonSizeInt_427::ToPoint(const FDisplayClusterConfigurationJsonSizeInt_427 & Data)
```

Возвращает результат FIntPoint с аргументами Data.Width, Data.Height. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 143–146

```
145 Возвращает FIntPoint(Data.Width, Data.Height)
```

<a id="sym-803853"></a>

## FDisplayClusterConfigurationJsonSizeInt_427::FromPoint

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON427/DisplayClusterConfigurationJsonTypes_427.h, строка 148 · function

```
FDisplayClusterConfigurationJsonSizeInt_427 FDisplayClusterConfigurationJsonSizeInt_427::FromPoint(const FIntPoint & Point)
```

Возвращает результат FDisplayClusterConfigurationJsonSizeInt_427 с аргументами Point.X, Point.Y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 148–151

```
150 Возвращает FDisplayClusterConfigurationJsonSizeInt_427(Point.X, Point.Y)
```

<a id="sym-803854"></a>

## FDisplayClusterConfigurationJsonSizeFloat_427::FDisplayClusterConfigurationJsonSizeFloat_427

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON427/DisplayClusterConfigurationJsonTypes_427.h, строка 161 · function

```
FDisplayClusterConfigurationJsonSizeFloat_427::FDisplayClusterConfigurationJsonSizeFloat_427()
```

AST · строки 161–163

```
162 Инициализирует — : FDisplayClusterConfigurationJsonSizeFloat_427(0.f, 0.f)
163 Пустое тело функции.
```

<a id="sym-803855"></a>

## FDisplayClusterConfigurationJsonSizeFloat_427::FDisplayClusterConfigurationJsonSizeFloat_427

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON427/DisplayClusterConfigurationJsonTypes_427.h, строка 165 · function

```
FDisplayClusterConfigurationJsonSizeFloat_427::FDisplayClusterConfigurationJsonSizeFloat_427(float W,float H)
```

AST · строки 165–167

```
166 Инициализирует — : Width(W), Height(H)
167 Пустое тело функции.
```

<a id="sym-803856"></a>

## FDisplayClusterConfigurationJsonSizeFloat_427::FDisplayClusterConfigurationJsonSizeFloat_427

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON427/DisplayClusterConfigurationJsonTypes_427.h, строка 169 · function

```
FDisplayClusterConfigurationJsonSizeFloat_427::FDisplayClusterConfigurationJsonSizeFloat_427(const FVector2D & Vector)
```

AST · строки 169–171

```
170 Инициализирует — : FDisplayClusterConfigurationJsonSizeFloat_427(Vector.X, Vector.Y)
171 Пустое тело функции.
```

<a id="sym-803857"></a>

## FDisplayClusterConfigurationJsonSizeFloat_427::ToVector

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON427/DisplayClusterConfigurationJsonTypes_427.h, строка 181 · function

```
FVector2D FDisplayClusterConfigurationJsonSizeFloat_427::ToVector(const FDisplayClusterConfigurationJsonSizeFloat_427 & Data)
```

Возвращает результат FVector2D с аргументами Data.Width, Data.Height. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 181–184

```
183 Возвращает FVector2D(Data.Width, Data.Height)
```

<a id="sym-803858"></a>

## FDisplayClusterConfigurationJsonSizeFloat_427::FromVector

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON427/DisplayClusterConfigurationJsonTypes_427.h, строка 186 · function

```
FDisplayClusterConfigurationJsonSizeFloat_427 FDisplayClusterConfigurationJsonSizeFloat_427::FromVector(const FVector2D & Vector)
```

Возвращает результат FDisplayClusterConfigurationJsonSizeFloat_427 с аргументами Vector.X, Vector.Y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 186–189

```
188 Возвращает FDisplayClusterConfigurationJsonSizeFloat_427(Vector.X, Vector.Y)
```

<a id="sym-803859"></a>

## FDisplayClusterConfigurationJsonMisc_427::FDisplayClusterConfigurationJsonMisc_427

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON427/DisplayClusterConfigurationJsonTypes_427.h, строка 213 · function

```
FDisplayClusterConfigurationJsonMisc_427::FDisplayClusterConfigurationJsonMisc_427()
```

AST · строки 213–216

```
214 Инициализирует — : bFollowLocalPlayerCamera(false) , bExitOnEsc(true)
216 Пустое тело функции.
```

<a id="sym-803860"></a>

## FDisplayClusterConfigurationJsonSceneComponentXform_427::FDisplayClusterConfigurationJsonSceneComponentXform_427

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON427/DisplayClusterConfigurationJsonTypes_427.h, строка 241 · function

```
FDisplayClusterConfigurationJsonSceneComponentXform_427::FDisplayClusterConfigurationJsonSceneComponentXform_427()
```

AST · строки 241–243

```
242 Инициализирует — : FDisplayClusterConfigurationJsonSceneComponentXform_427(FString(), FVector::ZeroVector, FRotator::ZeroRotator)
243 Пустое тело функции.
```

<a id="sym-803861"></a>

## FDisplayClusterConfigurationJsonSceneComponentXform_427::FDisplayClusterConfigurationJsonSceneComponentXform_427

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON427/DisplayClusterConfigurationJsonTypes_427.h, строка 245 · function

```
FDisplayClusterConfigurationJsonSceneComponentXform_427::FDisplayClusterConfigurationJsonSceneComponentXform_427(const FString & InParentId,const FVector & InLocation,const FRotator & InRotation)
```

AST · строки 245–249

```
246 Инициализирует — : ParentId(InParentId) , Location(InLocation) , Rotation(InRotation)
249 Пустое тело функции.
```

<a id="sym-803862"></a>

## FDisplayClusterConfigurationJsonSceneComponentCamera_427::FDisplayClusterConfigurationJsonSceneComponentCamera_427

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON427/DisplayClusterConfigurationJsonTypes_427.h, строка 270 · function

```
FDisplayClusterConfigurationJsonSceneComponentCamera_427::FDisplayClusterConfigurationJsonSceneComponentCamera_427()
```

AST · строки 270–272

```
271 Инициализирует — : FDisplayClusterConfigurationJsonSceneComponentCamera_427(FString(), FVector::ZeroVector, FRotator::ZeroRotator, 6.4f, false, DisplayClusterConfigurationStrings::config::scene::camera::CameraStereoOffsetNone)
272 Пустое тело функции.
```

<a id="sym-803863"></a>

## FDisplayClusterConfigurationJsonSceneComponentCamera_427::FDisplayClusterConfigurationJsonSceneComponentCamera_427

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON427/DisplayClusterConfigurationJsonTypes_427.h, строка 274 · function

```
FDisplayClusterConfigurationJsonSceneComponentCamera_427::FDisplayClusterConfigurationJsonSceneComponentCamera_427(const FString & InParentId,const FVector & InLocation,const FRotator & InRotation,float InInterpupillaryDistance,bool bInSwapEyes,const FString & InStereoOffset)
```

AST · строки 274–279

```
275 Инициализирует — : FDisplayClusterConfigurationJsonSceneComponentXform_427(InParentId, InLocation, InRotation) , InterpupillaryDistance(InInterpupillaryDistance) , SwapEyes(bInSwapEyes) , StereoOffset(InStereoOffset)
279 Пустое тело функции.
```

<a id="sym-803864"></a>

## FDisplayClusterConfigurationJsonSceneComponentScreen_427::FDisplayClusterConfigurationJsonSceneComponentScreen_427

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON427/DisplayClusterConfigurationJsonTypes_427.h, строка 300 · function

```
FDisplayClusterConfigurationJsonSceneComponentScreen_427::FDisplayClusterConfigurationJsonSceneComponentScreen_427()
```

AST · строки 300–302

```
301 Инициализирует — : FDisplayClusterConfigurationJsonSceneComponentScreen_427(FString(), FVector::ZeroVector, FRotator::ZeroRotator, FVector2D(1.f, 1.f))
302 Пустое тело функции.
```

<a id="sym-803865"></a>

## FDisplayClusterConfigurationJsonSceneComponentScreen_427::FDisplayClusterConfigurationJsonSceneComponentScreen_427

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON427/DisplayClusterConfigurationJsonTypes_427.h, строка 304 · function

```
FDisplayClusterConfigurationJsonSceneComponentScreen_427::FDisplayClusterConfigurationJsonSceneComponentScreen_427(const FString & InParentId,const FVector & InLocation,const FRotator & InRotation,const FVector2D & InSize)
```

AST · строки 304–307

```
305 Инициализирует — : FDisplayClusterConfigurationJsonSceneComponentXform_427(InParentId, InLocation, InRotation) , Size(InSize)
307 Пустое тело функции.
```

<a id="sym-803866"></a>

## JSON500::DisplayClusterConfigurationJsonHelpers::ToString

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON500/DisplayClusterConfigurationJsonHelpers_500.h, строка 39 · prototype

```
FString JSON500::DisplayClusterConfigurationJsonHelpers::ToString(const ConvertFrom & From)
```

Комментарий исходника

```

TYPE --> STRING
```

<a id="sym-803867"></a>

## JSON500::DisplayClusterConfigurationJsonHelpers::FromString

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON500/DisplayClusterConfigurationJsonHelpers_500.h, строка 45 · prototype

```
ConvertTo JSON500::DisplayClusterConfigurationJsonHelpers::FromString(const FString & From)
```

Комментарий исходника

```

STRING --> TYPE
```

<a id="sym-803868"></a>

## JSON500::DisplayClusterConfigurationJsonHelpers::ToString

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON500/DisplayClusterConfigurationJsonHelpers_500.h, строка 51 · function

```
FString JSON500::DisplayClusterConfigurationJsonHelpers::ToString(const EDisplayClusterConfigurationEyeStereoOffset & From)
```

Границы Ctags · строки 51–70

```
53 Выбор ветви — switch (From)
55   Ветка EDisplayClusterConfigurationEyeStereoOffset::None
56     Возвращает DisplayClusterConfigurationStrings::config::scene::camera::CameraStereoOffsetNone
58   Ветка EDisplayClusterConfigurationEyeStereoOffset::Left
59     Возвращает DisplayClusterConfigurationStrings::config::scene::camera::CameraStereoOffsetLeft
61   Ветка EDisplayClusterConfigurationEyeStereoOffset::Right
62     Возвращает DisplayClusterConfigurationStrings::config::scene::camera::CameraStereoOffsetRight
64   Ветка default
65     Вызывает UE_LOGF(LogDisplayClusterConfiguration, Error, "Unexpected camera stereo offset type")
66     Выходит из ближайшего цикла или switch — break;
69 Возвращает DisplayClusterConfigurationStrings::config::scene::camera::CameraStereoOffsetNone
```

<a id="sym-803869"></a>

## JSON500::DisplayClusterConfigurationJsonHelpers::FromString

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON500/DisplayClusterConfigurationJsonHelpers_500.h, строка 73 · function

```
EDisplayClusterConfigurationEyeStereoOffset JSON500::DisplayClusterConfigurationJsonHelpers::FromString(const FString & From)
```

Границы Ctags · строки 73–91

```
75 Объявляет — EDisplayClusterConfigurationEyeStereoOffset Result = EDisplayClusterConfigurationEyeStereoOffset::None;
77 Если (From.Equals(DisplayClusterConfigurationStrings::config::scene::camera::CameraStereoOffsetNone, ESearchCase::IgnoreCase))
79   Записывает в Result значение EDisplayClusterConfigurationEyeStereoOffset::None
81 Иначе
81   Если (From.Equals(DisplayClusterConfigurationStrings::config::scene::camera::CameraStereoOffsetLeft, ESearchCase::IgnoreCase))
83     Записывает в Result значение EDisplayClusterConfigurationEyeStereoOffset::Left
85   Иначе
85     Если (From.Equals(DisplayClusterConfigurationStrings::config::scene::camera::CameraStereoOffsetRight, ESearchCase::IgnoreCase))
87       Записывает в Result значение EDisplayClusterConfigurationEyeStereoOffset::Right
90 Возвращает Result
```

<a id="sym-803870"></a>

## JSON500::DisplayClusterConfigurationJsonHelpers::ToString

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON500/DisplayClusterConfigurationJsonHelpers_500.h, строка 95 · function

```
FString JSON500::DisplayClusterConfigurationJsonHelpers::ToString(const EDisplayClusterConfigurationViewportOverscanMode & InOverscanMode)
```

Границы Ctags · строки 95–111

```
97 Выбор ветви — switch (InOverscanMode)
99   Ветка EDisplayClusterConfigurationViewportOverscanMode::Pixels
100     Возвращает JSON500::config::node::viewport::overscan::OverscanPixels
102   Ветка EDisplayClusterConfigurationViewportOverscanMode::Percent
103     Возвращает JSON500::config::node::viewport::overscan::OverscanPercent
105   Ветка default
106     Вызывает UE_LOGF(LogDisplayClusterConfiguration, Error, "Unexpected overscan type")
107     Выходит из ближайшего цикла или switch — break;
110 Возвращает JSON500::config::node::viewport::overscan::OverscanNone
```

<a id="sym-803871"></a>

## JSON500::DisplayClusterConfigurationJsonHelpers::FromString

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON500/DisplayClusterConfigurationJsonHelpers_500.h, строка 114 · function

```
EDisplayClusterConfigurationViewportOverscanMode JSON500::DisplayClusterConfigurationJsonHelpers::FromString(const FString & InOverscanModeString)
```

Границы Ctags · строки 114–128

```
116 Объявляет — EDisplayClusterConfigurationViewportOverscanMode Result = EDisplayClusterConfigurationViewportOverscanMode::Percent;
118 Если (InOverscanModeString.Equals(JSON500::config::node::viewport::overscan::OverscanPixels, ESearchCase::IgnoreCase))
120   Записывает в Result значение EDisplayClusterConfigurationViewportOverscanMode::Pixels
122 Иначе
122   Если (InOverscanModeString.Equals(JSON500::config::node::viewport::overscan::OverscanPercent, ESearchCase::IgnoreCase))
124     Записывает в Result значение EDisplayClusterConfigurationViewportOverscanMode::Percent
127 Возвращает Result
```

<a id="sym-803872"></a>

## JSON500::FDisplayClusterConfigurationJsonParser::LoadData

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON500/DisplayClusterConfigurationJsonParser_500.cpp, строка 20 · function

```
UDisplayClusterConfigurationData * JSON500::FDisplayClusterConfigurationJsonParser::LoadData(const FString & FilePath,UObject * Owner)
```

AST · строки 20–46

```
22 Записывает в ConfigDataOwner значение Owner
24 Объявляет — FString JsonText;
27 Если (!FFileHelper::LoadFileToString(JsonText, *FilePath))
29   Вызывает UE_LOGF(LogDisplayClusterConfiguration, Error, "Couldn't read file: %ls", *FilePath)
30   Возвращает nullptr
33 Вызывает UE_LOGF(LogDisplayClusterConfiguration, Log, "nDisplay json configuration: %ls", *JsonText)
36 Если (!FJsonObjectConverter::JsonObjectStringToUStruct<FDisplayClusterConfigurationJsonContainer_500>(JsonText, &JsonData, 0, 0))
38   Вызывает UE_LOGF(LogDisplayClusterConfiguration, Error, "Couldn't deserialize json file: %ls", *FilePath)
39   Возвращает nullptr
42 Записывает в ConfigFile значение FilePath
45 Возвращает ConvertDataToInternalTypes()
```

<a id="sym-803873"></a>

## JSON500::FDisplayClusterConfigurationJsonParser::SaveData

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON500/DisplayClusterConfigurationJsonParser_500.cpp, строка 48 · function

```
bool JSON500::FDisplayClusterConfigurationJsonParser::SaveData(const UDisplayClusterConfigurationData * ConfigData,const FString & FilePath)
```

AST · строки 48–68

```
50 Объявляет — FString JsonTextOut;
53 Если (!AsString(ConfigData, JsonTextOut))
55   Возвращает false
59 Если (!FFileHelper::SaveStringToFile(JsonTextOut, *FilePath))
61   Вызывает UE_LOGF(LogDisplayClusterConfiguration, Error, "Couldn't save data to file: %ls", *FilePath)
62   Возвращает false
65 Вызывает UE_LOGF(LogDisplayClusterConfiguration, Log, "Configuration data has been successfully saved to file: %ls", *FilePath)
67 Возвращает true
```

<a id="sym-803874"></a>

## JSON500::FDisplayClusterConfigurationJsonParser::AsString

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON500/DisplayClusterConfigurationJsonParser_500.cpp, строка 70 · function

```
bool JSON500::FDisplayClusterConfigurationJsonParser::AsString(const UDisplayClusterConfigurationData * ConfigData,FString & OutString)
```

AST · строки 70–87

```
73 Если (!ConvertDataToExternalTypes(ConfigData))
75   Вызывает UE_LOGF(LogDisplayClusterConfiguration, Error, "Couldn't convert data to json data types")
76   Возвращает false
80 Если (!FJsonObjectConverter::UStructToJsonObjectString<FDisplayClusterConfigurationJsonContainer_500>(JsonData, OutString))
82   Вызывает UE_LOGF(LogDisplayClusterConfiguration, Error, "Couldn't serialize data to json")
83   Возвращает false
86 Возвращает true
```

<a id="sym-803875"></a>

## JSON500::FDisplayClusterConfigurationJsonParser::ConvertDataToInternalTypes

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON500/DisplayClusterConfigurationJsonParser_500.cpp, строка 89 · function

```
UDisplayClusterConfigurationData * JSON500::FDisplayClusterConfigurationJsonParser::ConvertDataToInternalTypes()
```

AST · строки 89–296

```
91 Объявляет — UDisplayClusterConfigurationData* Config = UDisplayClusterConfigurationData::CreateNewConfigData(ConfigDataOwner, RF_MarkAsRootSet);
92 Вызывает check(Config && Config->Scene && Config->Cluster)
95 Записывает в Config->Meta.ImportDataSource значение EDisplayClusterConfigurationDataSource::Json
96 Записывает в Config->Meta.ImportFilePath значение ConfigFile
98 Объявляет — const FDisplayClusterConfigurationJsonNdisplay_500& CfgJson = JsonData.nDisplay;
101 Записывает в Config->Info.Version значение CfgJson.Version
102 Записывает в Config->Info.Description значение CfgJson.Description
103 Записывает в Config->Info.AssetPath значение CfgJson.AssetPath
106 Записывает в Config->bFollowLocalPlayerCamera значение CfgJson.Misc.bFollowLocalPlayerCamera
107 Записывает в Config->bExitOnEsc значение CfgJson.Misc.bExitOnEsc
108 Записывает в Config->bOverrideViewportsFromExternalConfig значение CfgJson.Misc.bOverrideViewportsFromExternalConfig
109 Записывает в Config->bOverrideTransformsFromExternalConfig значение CfgJson.Misc.bOverrideTransformsFromExternalConfig
110 Записывает в Config->RenderFrameSettings.ClusterICVFXOuterViewportBufferRatioMult значение CfgJson.Misc.ClusterOuterViewportsBufferRatio
115 Перебор — for (const TPair<FString, FDisplayClusterConfigurationJsonSceneComponentCamera_500>& CfgComp : CfgJson.Scene.Cameras)
117   Объявляет — UDisplayClusterConfigurationSceneComponentCamera* Comp = NewObject<UDisplayClusterConfigurationSceneComponentCamera>(Config->Scene, *CfgComp.Key, RF_Transactional);
118   Вызывает check(Comp)
121   Записывает в Comp->ParentId значение CfgComp.Value.ParentId
122   Записывает в Comp->Location значение FDisplayClusterConfigurationJsonVector_500::ToVector(CfgComp.Value.Location)
123   Записывает в Comp->Rotation значение FDisplayClusterConfigurationJsonRotator_500::ToRotator(CfgComp.Value.Rotation)
125   Записывает в Comp->InterpupillaryDistance значение CfgComp.Value.InterpupillaryDistance
126   Записывает в Comp->bSwapEyes значение CfgComp.Value.SwapEyes
127   Записывает в Comp->StereoOffset значение DisplayClusterConfigurationJsonHelpers::FromString<EDisplayClusterConfigurationEyeStereoOffset>(CfgComp.Value.StereoOffset)
129   Вызывает Config->Scene->Cameras.Emplace(CfgComp.Key, Comp)
133 Перебор — for (const TPair<FString, FDisplayClusterConfigurationJsonSceneComponentScreen_500>& CfgComp : CfgJson.Scene.Screens)
135   Объявляет — UDisplayClusterConfigurationSceneComponentScreen* Comp = NewObject<UDisplayClusterConfigurationSceneComponentScreen>(Config->Scene, *CfgComp.Key, RF_Transactional);
136   Вызывает check(Comp)
139   Записывает в Comp->ParentId значение CfgComp.Value.ParentId
140   Записывает в Comp->Location значение FDisplayClusterConfigurationJsonVector_500::ToVector(CfgComp.Value.Location)
141   Записывает в Comp->Rotation значение FDisplayClusterConfigurationJsonRotator_500::ToRotator(CfgComp.Value.Rotation)
143   Записывает в Comp->Size значение FDisplayClusterConfigurationJsonSizeFloat_500::ToVector(CfgComp.Value.Size)
145   Вызывает Config->Scene->Screens.Emplace(CfgComp.Key, Comp)
149 Перебор — for (const TPair<FString, FDisplayClusterConfigurationJsonSceneComponentXform_500>& CfgComp : CfgJson.Scene.Xforms)
151   Объявляет — UDisplayClusterConfigurationSceneComponentXform* Comp = NewObject<UDisplayClusterConfigurationSceneComponentXform>(Config->Scene, *CfgComp.Key, RF_Transactional);
152   Вызывает check(Comp)
155   Записывает в Comp->ParentId значение CfgComp.Value.ParentId
156   Записывает в Comp->Location значение FDisplayClusterConfigurationJsonVector_500::ToVector(CfgComp.Value.Location)
157   Записывает в Comp->Rotation значение FDisplayClusterConfigurationJsonRotator_500::ToRotator(CfgComp.Value.Rotation)
159   Вызывает Config->Scene->Xforms.Emplace(CfgComp.Key, Comp)
167 Записывает в Config->Cluster->PrimaryNode.Id значение CfgJson.Cluster.PrimaryNode.Id
169 Объявляет — const uint16* ClusterSyncPort = CfgJson.Cluster.PrimaryNode.Ports.Find(DisplayClusterConfigurationStrings::config::cluster::ports::PortClusterSync);
170 Записывает в Config->Cluster->PrimaryNode.Ports.ClusterSync значение (ClusterSyncPort ? *ClusterSyncPort : 41001)
172 Объявляет — const uint16* ClusterEventsJsonPort = CfgJson.Cluster.PrimaryNode.Ports.Find(DisplayClusterConfigurationStrings::config::cluster::ports::PortClusterEventsJson);
173 Записывает в Config->Cluster->PrimaryNode.Ports.ClusterEventsJson значение (ClusterEventsJsonPort ? *ClusterEventsJsonPort : 41003)
175 Объявляет — const uint16* ClusterEventsBinaryPort = CfgJson.Cluster.PrimaryNode.Ports.Find(DisplayClusterConfigurationStrings::config::cluster::ports::PortClusterEventsBinary);
176 Записывает в Config->Cluster->PrimaryNode.Ports.ClusterEventsBinary значение (ClusterEventsBinaryPort ? *ClusterEventsBinaryPort : 41004)
182 Записывает в Config->Cluster->Sync.InputSyncPolicy.Type значение CfgJson.Cluster.Sync.InputSyncPolicy.Type
183 Записывает в Config->Cluster->Sync.InputSyncPolicy.Parameters значение CfgJson.Cluster.Sync.InputSyncPolicy.Parameters
186 Записывает в Config->Cluster->Sync.RenderSyncPolicy.Type значение CfgJson.Cluster.Sync.RenderSyncPolicy.Type
187 Записывает в Config->Cluster->Sync.RenderSyncPolicy.Parameters значение CfgJson.Cluster.Sync.RenderSyncPolicy.Parameters
192 Записывает в Config->Cluster->Network.ConnectRetriesAmount значение DisplayClusterHelpers::map::template ExtractValueFromString( CfgJson.Cluster.Network, FString(DisplayClusterConfigurationStrings::config::cluster::network::NetConnectRetriesAmount), static_cast<uint32>(Config->Cluster->Network.ConnectRetriesAmount))
195 Записывает в Config->Cluster->Network.ConnectRetryDelay значение DisplayClusterHelpers::map::template ExtractValueFromString( CfgJson.Cluster.Network, FString(DisplayClusterConfigurationStrings::config::cluster::network::NetConnectRetryDelay), static_cast<uint32>(Config->Cluster->Network.ConnectRetryDelay))
198 Записывает в Config->Cluster->Network.GameStartBarrierTimeout значение DisplayClusterHelpers::map::template ExtractValueFromString( CfgJson.Cluster.Network, FString(DisplayClusterConfigurationStrings::config::cluster::network::NetGameStartBarrierTimeout), static_cast<uint32>(Config->Cluster->Network.GameStartBarrierTimeout))
201 Записывает в Config->Cluster->Network.FrameStartBarrierTimeout значение DisplayClusterHelpers::map::template ExtractValueFromString( CfgJson.Cluster.Network, FString(DisplayClusterConfigurationStrings::config::cluster::network::NetFrameStartBarrierTimeout), static_cast<uint32>(Config->Cluster->Network.FrameStartBarrierTimeout))
204 Записывает в Config->Cluster->Network.FrameEndBarrierTimeout значение DisplayClusterHelpers::map::template ExtractValueFromString( CfgJson.Cluster.Network, FString(DisplayClusterConfigurationStrings::config::cluster::network::NetFrameEndBarrierTimeout), static_cast<uint32>(Config->Cluster->Network.FrameEndBarrierTimeout))
207 Записывает в Config->Cluster->Network.RenderSyncBarrierTimeout значение DisplayClusterHelpers::map::template ExtractValueFromString( CfgJson.Cluster.Network, FString(DisplayClusterConfigurationStrings::config::cluster::network::NetRenderSyncBarrierTimeout), static_cast<uint32>(Config->Cluster->Network.RenderSyncBarrierTimeout))
213 Записывает в Config->Cluster->Failover.bEnabled значение CfgJson.Cluster.Failover.bEnabled
214 Записывает в Config->Cluster->Failover.PrimaryBackups.ItemNames значение CfgJson.Cluster.Failover.PrimaryBackups
215 Записывает в Config->Cluster->Failover.CriticalNodes.ItemNames значение CfgJson.Cluster.Failover.CriticalNodes
219 Перебор — for (const TPair<FString, FDisplayClusterConfigurationJsonClusterNode_500>& CfgNode : CfgJson.Cluster.Nodes)
221   Объявляет — UDisplayClusterConfigurationClusterNode* Node = NewObject<UDisplayClusterConfigurationClusterNode>(Config->Cluster, *CfgNode.Key, RF_Transactional);
222   Вызывает check(Node)
225   Записывает в Node->Host значение CfgNode.Value.Host
226   Записывает в Node->bIsSoundEnabled значение CfgNode.Value.Sound
227   Записывает в Node->bIsFullscreen значение CfgNode.Value.FullScreen
228   Записывает в Node->bRenderHeadless значение CfgNode.Value.RenderHeadless
229   Записывает в Node->GraphicsAdapter значение CfgNode.Value.GraphicsAdapter
230   Записывает в Node->bEnableTextureShare значение CfgNode.Value.TextureShare
231   Записывает в Node->WindowRect значение FDisplayClusterConfigurationRectangle(CfgNode.Value.Window.X, CfgNode.Value.Window.Y, CfgNode.Value.Window.W, CfgNode.Value.Window.H)
234   Перебор — for (const TPair<FString, FDisplayClusterConfigurationJsonViewport_500>& CfgViewport : CfgNode.Value.Viewports)
236     Объявляет — UDisplayClusterConfigurationViewport* Viewport = NewObject<UDisplayClusterConfigurationViewport>(Node, *CfgViewport.Key, RF_Transactional | RF_ArchetypeObject | RF_Public);
237     Вызывает check(Viewport)
240     Записывает в Viewport->RenderSettings.BufferRatio значение CfgViewport.Value.BufferRatio
241     Записывает в Viewport->Camera значение CfgViewport.Value.Camera
242     Записывает в Viewport->Region значение FDisplayClusterConfigurationRectangle(CfgViewport.Value.Region.X, CfgViewport.Value.Region.Y, CfgViewport.Value.Region.W, CfgViewport.Value.Region.H)
243     Записывает в Viewport->GPUIndex значение CfgViewport.Value.GPUIndex
246     Записывает в Viewport->ProjectionPolicy.Type значение CfgViewport.Value.ProjectionPolicy.Type
247     Записывает в Viewport->ProjectionPolicy.Parameters значение CfgViewport.Value.ProjectionPolicy.Parameters
249     Записывает в Viewport->RenderSettings.Overscan.Mode значение DisplayClusterConfigurationJsonHelpers::FromString<EDisplayClusterConfigurationViewportOverscanMode>(CfgViewport.Value.Overscan.Mode)
250     Записывает в Viewport->RenderSettings.Overscan.bEnabled значение CfgViewport.Value.Overscan.bEnabled
251     Записывает в Viewport->RenderSettings.Overscan.bOversize значение CfgViewport.Value.Overscan.Oversize
252     Записывает в Viewport->RenderSettings.Overscan.Left значение CfgViewport.Value.Overscan.Left
253     Записывает в Viewport->RenderSettings.Overscan.Right значение CfgViewport.Value.Overscan.Right
254     Записывает в Viewport->RenderSettings.Overscan.Top значение CfgViewport.Value.Overscan.Top
255     Записывает в Viewport->RenderSettings.Overscan.Bottom значение CfgViewport.Value.Overscan.Bottom
258     Вызывает Node->Viewports.Emplace(CfgViewport.Key, Viewport)
262   Перебор — for (const TPair<FString, FDisplayClusterConfigurationJsonPostprocess_500>& CfgPostprocess : CfgNode.Value.Postprocess)
264     Объявляет — FDisplayClusterConfigurationPostprocess PostprocessOperation;
266     Записывает в PostprocessOperation.Type значение CfgPostprocess.Value.Type
267     Записывает в PostprocessOperation.Parameters значение CfgPostprocess.Value.Parameters
269     Вызывает Node->Postprocess.Emplace(CfgPostprocess.Key, PostprocessOperation)
273   Записывает в Node->OutputRemap.bEnable значение CfgNode.Value.OutputRemap.bEnable
274   Записывает в Node->OutputRemap.DataSource значение (CfgNode.Value.OutputRemap.DataSource == "file") ? EDisplayClusterConfigurationFramePostProcess_OutputRemapSource::ExternalFile : EDisplayClusterConfigurationFramePostProcess_OutputRemapSource::StaticMesh
275   Записывает в Node->OutputRemap.ExternalFile значение CfgNode.Value.OutputRemap.ExternalFile
277   Если (!CfgNode.Value.OutputRemap.StaticMeshAsset.IsEmpty())
279     Записывает в Node->OutputRemap.StaticMesh значение Cast<UStaticMesh>(StaticLoadObject(UStaticMesh::StaticClass(), nullptr, *CfgNode.Value.OutputRemap.StaticMeshAsset))
283   Вызывает Config->Cluster->Nodes.Emplace(CfgNode.Key, Node)
288 Записывает в Config->CustomParameters значение CfgJson.CustomParameters
291 Записывает в Config->Diagnostics.bSimulateLag значение CfgJson.Diagnostics.SimulateLag
292 Записывает в Config->Diagnostics.MinLagTime значение CfgJson.Diagnostics.MinLagTime
293 Записывает в Config->Diagnostics.MaxLagTime значение CfgJson.Diagnostics.MaxLagTime
295 Возвращает Config
```

<a id="sym-803876"></a>

## JSON500::FDisplayClusterConfigurationJsonParser::ConvertDataToExternalTypes

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON500/DisplayClusterConfigurationJsonParser_500.cpp, строка 298 · function

```
bool JSON500::FDisplayClusterConfigurationJsonParser::ConvertDataToExternalTypes(const UDisplayClusterConfigurationData * Config)
```

AST · строки 298–520

```
300 Если (!(Config && Config->Scene && Config->Cluster))
302   Вызывает UE_LOGF(LogDisplayClusterConfiguration, Error, "nullptr detected in the configuration data")
303   Возвращает false
306 Объявляет — FDisplayClusterConfigurationJsonNdisplay_500& Json = JsonData.nDisplay;
309 Записывает в Json.Description значение Config->Info.Description
310 Записывает в Json.Version значение FString("5.00")
311 Записывает в Json.AssetPath значение Config->Info.AssetPath
314 Записывает в Json.Misc.bFollowLocalPlayerCamera значение Config->bFollowLocalPlayerCamera
315 Записывает в Json.Misc.bExitOnEsc значение Config->bExitOnEsc
316 Записывает в Json.Misc.bOverrideViewportsFromExternalConfig значение Config->bOverrideViewportsFromExternalConfig
317 Записывает в Json.Misc.bOverrideTransformsFromExternalConfig значение Config->bOverrideTransformsFromExternalConfig
318 Записывает в Json.Misc.ClusterOuterViewportsBufferRatio значение Config->RenderFrameSettings.ClusterICVFXOuterViewportBufferRatioMult
323 Перебор — for (const TPair<FString, TObjectPtr<UDisplayClusterConfigurationSceneComponentCamera>>& Comp : Config->Scene->Cameras)
325   Объявляет — FDisplayClusterConfigurationJsonSceneComponentCamera_500 CfgComp;
328   Записывает в CfgComp.ParentId значение Comp.Value->ParentId
329   Записывает в CfgComp.Location значение FDisplayClusterConfigurationJsonVector_500::FromVector(Comp.Value->Location)
330   Записывает в CfgComp.Rotation значение FDisplayClusterConfigurationJsonRotator_500::FromRotator(Comp.Value->Rotation)
332   Записывает в CfgComp.InterpupillaryDistance значение Comp.Value->InterpupillaryDistance
333   Записывает в CfgComp.SwapEyes значение Comp.Value->bSwapEyes
334   Записывает в CfgComp.StereoOffset значение DisplayClusterConfigurationJsonHelpers::ToString(Comp.Value->StereoOffset)
336   Вызывает Json.Scene.Cameras.Emplace(Comp.Key, CfgComp)
340 Перебор — for (const TPair<FString, TObjectPtr<UDisplayClusterConfigurationSceneComponentScreen>>& Comp : Config->Scene->Screens)
342   Объявляет — FDisplayClusterConfigurationJsonSceneComponentScreen_500 CfgComp;
345   Записывает в CfgComp.ParentId значение Comp.Value->ParentId
346   Записывает в CfgComp.Location значение FDisplayClusterConfigurationJsonVector_500::FromVector(Comp.Value->Location)
347   Записывает в CfgComp.Rotation значение FDisplayClusterConfigurationJsonRotator_500::FromRotator(Comp.Value->Rotation)
349   Записывает в CfgComp.Size значение FDisplayClusterConfigurationJsonSizeFloat_500::FromVector(Comp.Value->Size)
351   Вызывает Json.Scene.Screens.Emplace(Comp.Key, CfgComp)
355 Перебор — for (const TPair<FString, TObjectPtr<UDisplayClusterConfigurationSceneComponentXform>>& Comp : Config->Scene->Xforms)
357   Объявляет — FDisplayClusterConfigurationJsonSceneComponentXform_500 CfgComp;
360   Записывает в CfgComp.ParentId значение Comp.Value->ParentId
361   Записывает в CfgComp.Location значение FDisplayClusterConfigurationJsonVector_500::FromVector(Comp.Value->Location)
362   Записывает в CfgComp.Rotation значение FDisplayClusterConfigurationJsonRotator_500::FromRotator(Comp.Value->Rotation)
364   Вызывает Json.Scene.Xforms.Emplace(Comp.Key, CfgComp)
372 Записывает в Json.Cluster.PrimaryNode.Id значение Config->Cluster->PrimaryNode.Id
373 Вызывает Json.Cluster.PrimaryNode.Ports.Emplace(DisplayClusterConfigurationStrings::config::cluster::ports::PortClusterSync, Config->Cluster->PrimaryNode.Ports.ClusterSync)
374 Вызывает Json.Cluster.PrimaryNode.Ports.Emplace(DisplayClusterConfigurationStrings::config::cluster::ports::PortClusterEventsJson, Config->Cluster->PrimaryNode.Ports.ClusterEventsJson)
375 Вызывает Json.Cluster.PrimaryNode.Ports.Emplace(DisplayClusterConfigurationStrings::config::cluster::ports::PortClusterEventsBinary, Config->Cluster->PrimaryNode.Ports.ClusterEventsBinary)
381 Записывает в Json.Cluster.Sync.InputSyncPolicy.Type значение Config->Cluster->Sync.InputSyncPolicy.Type
382 Записывает в Json.Cluster.Sync.InputSyncPolicy.Parameters значение Config->Cluster->Sync.InputSyncPolicy.Parameters
385 Записывает в Json.Cluster.Sync.RenderSyncPolicy.Type значение Config->Cluster->Sync.RenderSyncPolicy.Type
386 Записывает в Json.Cluster.Sync.RenderSyncPolicy.Parameters значение Config->Cluster->Sync.RenderSyncPolicy.Parameters
391 Вызывает Json.Cluster.Network.Emplace(DisplayClusterConfigurationStrings::config::cluster::network::NetConnectRetriesAmount, DisplayClusterTypesConverter::template ToString(Config->Cluster->Network.ConnectRetriesAmount))
394 Вызывает Json.Cluster.Network.Emplace(DisplayClusterConfigurationStrings::config::cluster::network::NetConnectRetryDelay, DisplayClusterTypesConverter::template ToString(Config->Cluster->Network.ConnectRetryDelay))
397 Вызывает Json.Cluster.Network.Emplace(DisplayClusterConfigurationStrings::config::cluster::network::NetGameStartBarrierTimeout, DisplayClusterTypesConverter::template ToString(Config->Cluster->Network.GameStartBarrierTimeout))
400 Вызывает Json.Cluster.Network.Emplace(DisplayClusterConfigurationStrings::config::cluster::network::NetFrameStartBarrierTimeout, DisplayClusterTypesConverter::template ToString(Config->Cluster->Network.FrameStartBarrierTimeout))
403 Вызывает Json.Cluster.Network.Emplace(DisplayClusterConfigurationStrings::config::cluster::network::NetFrameEndBarrierTimeout, DisplayClusterTypesConverter::template ToString(Config->Cluster->Network.FrameEndBarrierTimeout))
406 Вызывает Json.Cluster.Network.Emplace(DisplayClusterConfigurationStrings::config::cluster::network::NetRenderSyncBarrierTimeout, DisplayClusterTypesConverter::template ToString(Config->Cluster->Network.RenderSyncBarrierTimeout))
412 Записывает в Json.Cluster.Failover.bEnabled значение Config->Cluster->Failover.bEnabled
413 Записывает в Json.Cluster.Failover.PrimaryBackups значение Config->Cluster->Failover.PrimaryBackups.ItemNames
414 Записывает в Json.Cluster.Failover.CriticalNodes значение Config->Cluster->Failover.CriticalNodes.ItemNames
418 Перебор — for (const TPair<FString, TObjectPtr<UDisplayClusterConfigurationClusterNode>>& CfgNode : Config->Cluster->Nodes)
420   Если (!IsValid(CfgNode.Value))
426     Вызывает UE_LOGF(LogDisplayClusterConfiguration, Warning, "Cluster node '%ls' could not be resolved and was omitted from the exported configuration. " "The nDisplay config may need to be recompiled and saved.", *CfgNode.Key)
431     Переходит к следующей итерации — continue;
434   Объявляет — FDisplayClusterConfigurationJsonClusterNode_500 Node;
437   Записывает в Node.Host значение CfgNode.Value->Host
438   Записывает в Node.Sound значение CfgNode.Value->bIsSoundEnabled
439   Записывает в Node.FullScreen значение CfgNode.Value->bIsFullscreen
440   Записывает в Node.RenderHeadless значение CfgNode.Value->bRenderHeadless
441   Записывает в Node.GraphicsAdapter значение CfgNode.Value->GraphicsAdapter
442   Записывает в Node.TextureShare значение CfgNode.Value->bEnableTextureShare
443   Записывает в Node.Window значение FDisplayClusterConfigurationJsonRectangle_500(CfgNode.Value->WindowRect.X, CfgNode.Value->WindowRect.Y, CfgNode.Value->WindowRect.W, CfgNode.Value->WindowRect.H)
446   Перебор — for (const TPair<FString, TObjectPtr<UDisplayClusterConfigurationViewport>>& CfgViewport : CfgNode.Value->Viewports)
448     Если (!IsValid(CfgViewport.Value))
450       Вызывает UE_LOGF(LogDisplayClusterConfiguration, Warning, "Viewport '%ls' on cluster node '%ls' could not be resolved and was omitted from the " "exported configuration. The nDisplay config may need to be recompiled and saved.", *CfgViewport.Key, *CfgNode.Key)
455       Переходит к следующей итерации — continue;
458     Объявляет — FDisplayClusterConfigurationJsonViewport_500 Viewport;
461     Записывает в Viewport.Camera значение CfgViewport.Value->Camera
462     Записывает в Viewport.Region значение FDisplayClusterConfigurationJsonRectangle_500(CfgViewport.Value->Region.X, CfgViewport.Value->Region.Y, CfgViewport.Value->Region.W, CfgViewport.Value->Region.H)
463     Записывает в Viewport.GPUIndex значение CfgViewport.Value->GPUIndex
464     Записывает в Viewport.BufferRatio значение CfgViewport.Value->RenderSettings.BufferRatio
467     Записывает в Viewport.ProjectionPolicy.Type значение CfgViewport.Value->ProjectionPolicy.Type
468     Записывает в Viewport.ProjectionPolicy.Parameters значение CfgViewport.Value->ProjectionPolicy.Parameters
471     Записывает в Viewport.Overscan.Mode значение DisplayClusterConfigurationJsonHelpers::ToString(CfgViewport.Value->RenderSettings.Overscan.Mode)
472     Записывает в Viewport.Overscan.bEnabled значение CfgViewport.Value->RenderSettings.Overscan.bEnabled
473     Записывает в Viewport.Overscan.Oversize значение CfgViewport.Value->RenderSettings.Overscan.bOversize
474     Записывает в Viewport.Overscan.Left значение CfgViewport.Value->RenderSettings.Overscan.Left
475     Записывает в Viewport.Overscan.Right значение CfgViewport.Value->RenderSettings.Overscan.Right
476     Записывает в Viewport.Overscan.Top значение CfgViewport.Value->RenderSettings.Overscan.Top
477     Записывает в Viewport.Overscan.Bottom значение CfgViewport.Value->RenderSettings.Overscan.Bottom
480     Вызывает Node.Viewports.Emplace(CfgViewport.Key, Viewport)
484   Перебор — for (const TPair<FString, FDisplayClusterConfigurationPostprocess>& CfgPostprocess : CfgNode.Value->Postprocess)
486     Объявляет — FDisplayClusterConfigurationJsonPostprocess_500 PostprocessOperation;
488     Записывает в PostprocessOperation.Type значение CfgPostprocess.Value.Type
489     Записывает в PostprocessOperation.Parameters значение CfgPostprocess.Value.Parameters
491     Вызывает Node.Postprocess.Emplace(CfgPostprocess.Key, PostprocessOperation)
496   Записывает в Node.OutputRemap.bEnable значение CfgNode.Value->OutputRemap.bEnable
497   Записывает в Node.OutputRemap.DataSource значение (CfgNode.Value->OutputRemap.DataSource == EDisplayClusterConfigurationFramePostProcess_OutputRemapSource::ExternalFile) ? "file" : "mesh"
498   Записывает в Node.OutputRemap.ExternalFile значение CfgNode.Value->OutputRemap.ExternalFile
500   Если (CfgNode.Value->OutputRemap.StaticMesh)
502     Записывает в Node.OutputRemap.StaticMeshAsset значение CfgNode.Value->OutputRemap.StaticMesh->GetPathName()
507   Вызывает Json.Cluster.Nodes.Emplace(CfgNode.Key, Node)
512 Записывает в Json.CustomParameters значение Config->CustomParameters
515 Записывает в Json.Diagnostics.SimulateLag значение Config->Diagnostics.bSimulateLag
516 Записывает в Json.Diagnostics.MinLagTime значение Config->Diagnostics.MinLagTime
517 Записывает в Json.Diagnostics.MaxLagTime значение Config->Diagnostics.MaxLagTime
519 Возвращает true
```

<a id="sym-803877"></a>

## JSON500::FDisplayClusterConfigurationJsonParser::FDisplayClusterConfigurationJsonParser

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON500/DisplayClusterConfigurationJsonParser_500.h, строка 21 · prototype

```
JSON500::FDisplayClusterConfigurationJsonParser::FDisplayClusterConfigurationJsonParser()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-803878"></a>

## JSON500::FDisplayClusterConfigurationJsonParser::~FDisplayClusterConfigurationJsonParser

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON500/DisplayClusterConfigurationJsonParser_500.h, строка 22 · prototype

```
JSON500::FDisplayClusterConfigurationJsonParser::~FDisplayClusterConfigurationJsonParser()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-803879"></a>

## JSON500::FDisplayClusterConfigurationJsonParser::LoadData

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON500/DisplayClusterConfigurationJsonParser_500.h, строка 26 · prototype

```
UDisplayClusterConfigurationData * JSON500::FDisplayClusterConfigurationJsonParser::LoadData(const FString & FilePath,UObject * Owner=nullptr)
```

[Разбор связанной реализации](symbols-0804.md#sym-803872)

Комментарий исходника

```
Load data from a specified file
```

<a id="sym-803880"></a>

## JSON500::FDisplayClusterConfigurationJsonParser::SaveData

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON500/DisplayClusterConfigurationJsonParser_500.h, строка 29 · prototype

```
bool JSON500::FDisplayClusterConfigurationJsonParser::SaveData(const UDisplayClusterConfigurationData * ConfigData,const FString & FilePath)
```

[Разбор связанной реализации](symbols-0804.md#sym-803873)

Комментарий исходника

```
Save data to a specified file
```

<a id="sym-803881"></a>

## JSON500::FDisplayClusterConfigurationJsonParser::AsString

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON500/DisplayClusterConfigurationJsonParser_500.h, строка 32 · prototype

```
bool JSON500::FDisplayClusterConfigurationJsonParser::AsString(const UDisplayClusterConfigurationData * ConfigData,FString & OutString)
```

[Разбор связанной реализации](symbols-0804.md#sym-803874)

Комментарий исходника

```
Convert configuration to string
```

<a id="sym-803882"></a>

## JSON500::FDisplayClusterConfigurationJsonParser::ConvertDataToInternalTypes

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON500/DisplayClusterConfigurationJsonParser_500.h, строка 36 · prototype

```
UDisplayClusterConfigurationData * JSON500::FDisplayClusterConfigurationJsonParser::ConvertDataToInternalTypes()
```

[Разбор связанной реализации](symbols-0804.md#sym-803875)

Комментарий исходника

```
[import data] Fill generic data container with parsed information
```

<a id="sym-803883"></a>

## JSON500::FDisplayClusterConfigurationJsonParser::ConvertDataToExternalTypes

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON500/DisplayClusterConfigurationJsonParser_500.h, строка 38 · prototype

```
bool JSON500::FDisplayClusterConfigurationJsonParser::ConvertDataToExternalTypes(const UDisplayClusterConfigurationData * InData)
```

[Разбор связанной реализации](symbols-0804.md#sym-803876)

Комментарий исходника

```
[export data] Extract data from generic container to specific containers
```

<a id="sym-803884"></a>

## FDisplayClusterConfigurationJsonRectangle_500::FDisplayClusterConfigurationJsonRectangle_500

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON500/DisplayClusterConfigurationJsonTypes_500.h, строка 17 · function

```
FDisplayClusterConfigurationJsonRectangle_500::FDisplayClusterConfigurationJsonRectangle_500()
```

AST · строки 17–19

```
18 Инициализирует — : X(0), Y(0), W(0), H(0)
19 Пустое тело функции.
```

<a id="sym-803885"></a>

## FDisplayClusterConfigurationJsonRectangle_500::FDisplayClusterConfigurationJsonRectangle_500

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON500/DisplayClusterConfigurationJsonTypes_500.h, строка 21 · function

```
FDisplayClusterConfigurationJsonRectangle_500::FDisplayClusterConfigurationJsonRectangle_500(int32 _X,int32 _Y,int32 _W,int32 _H)
```

AST · строки 21–23

```
22 Инициализирует — : X(_X), Y(_Y), W(_W), H(_H)
23 Пустое тело функции.
```

<a id="sym-803886"></a>

## FDisplayClusterConfigurationJsonVector_500::FDisplayClusterConfigurationJsonVector_500

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON500/DisplayClusterConfigurationJsonTypes_500.h, строка 46 · function

```
FDisplayClusterConfigurationJsonVector_500::FDisplayClusterConfigurationJsonVector_500()
```

AST · строки 46–48

```
47 Инициализирует — : FDisplayClusterConfigurationJsonVector_500(0.f, 0.f, 0.f)
48 Пустое тело функции.
```

<a id="sym-803887"></a>

## FDisplayClusterConfigurationJsonVector_500::FDisplayClusterConfigurationJsonVector_500

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON500/DisplayClusterConfigurationJsonTypes_500.h, строка 50 · function

```
FDisplayClusterConfigurationJsonVector_500::FDisplayClusterConfigurationJsonVector_500(float _X,float _Y,float _Z)
```

AST · строки 50–52

```
51 Инициализирует — : X(_X), Y(_Y), Z(_Z)
52 Пустое тело функции.
```

<a id="sym-803888"></a>

## FDisplayClusterConfigurationJsonVector_500::FDisplayClusterConfigurationJsonVector_500

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON500/DisplayClusterConfigurationJsonTypes_500.h, строка 54 · function

```
FDisplayClusterConfigurationJsonVector_500::FDisplayClusterConfigurationJsonVector_500(const FVector & Vector)
```

AST · строки 54–56

```
55 Инициализирует — : FDisplayClusterConfigurationJsonVector_500(Vector.X, Vector.Y, Vector.Z)
56 Пустое тело функции.
```

<a id="sym-803889"></a>

## FDisplayClusterConfigurationJsonVector_500::ToVector

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON500/DisplayClusterConfigurationJsonTypes_500.h, строка 69 · function

```
FVector FDisplayClusterConfigurationJsonVector_500::ToVector(const FDisplayClusterConfigurationJsonVector_500 & Data)
```

Возвращает результат FVector с аргументами Data.X, Data.Y, Data.Z. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–72

```
71 Возвращает FVector(Data.X, Data.Y, Data.Z)
```

<a id="sym-803890"></a>

## FDisplayClusterConfigurationJsonVector_500::FromVector

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON500/DisplayClusterConfigurationJsonTypes_500.h, строка 74 · function

```
FDisplayClusterConfigurationJsonVector_500 FDisplayClusterConfigurationJsonVector_500::FromVector(const FVector & Vector)
```

Возвращает результат FDisplayClusterConfigurationJsonVector_500 с аргументами Vector.X, Vector.Y, Vector.Z. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–77

```
76 Возвращает FDisplayClusterConfigurationJsonVector_500(Vector.X, Vector.Y, Vector.Z)
```

<a id="sym-803891"></a>

## FDisplayClusterConfigurationJsonRotator_500::FDisplayClusterConfigurationJsonRotator_500

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON500/DisplayClusterConfigurationJsonTypes_500.h, строка 87 · function

```
FDisplayClusterConfigurationJsonRotator_500::FDisplayClusterConfigurationJsonRotator_500()
```

AST · строки 87–89

```
88 Инициализирует — : FDisplayClusterConfigurationJsonRotator_500(0.f, 0.f, 0.f)
89 Пустое тело функции.
```

<a id="sym-803892"></a>

## FDisplayClusterConfigurationJsonRotator_500::FDisplayClusterConfigurationJsonRotator_500

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON500/DisplayClusterConfigurationJsonTypes_500.h, строка 91 · function

```
FDisplayClusterConfigurationJsonRotator_500::FDisplayClusterConfigurationJsonRotator_500(float P,float Y,float R)
```

AST · строки 91–93

```
92 Инициализирует — : Pitch(P), Yaw(Y), Roll(R)
93 Пустое тело функции.
```

<a id="sym-803893"></a>

## FDisplayClusterConfigurationJsonRotator_500::FDisplayClusterConfigurationJsonRotator_500

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON500/DisplayClusterConfigurationJsonTypes_500.h, строка 95 · function

```
FDisplayClusterConfigurationJsonRotator_500::FDisplayClusterConfigurationJsonRotator_500(const FRotator & Rotator)
```

AST · строки 95–97

```
96 Инициализирует — : FDisplayClusterConfigurationJsonRotator_500(Rotator.Pitch, Rotator.Yaw, Rotator.Roll)
97 Пустое тело функции.
```

<a id="sym-803894"></a>

## FDisplayClusterConfigurationJsonRotator_500::ToRotator

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON500/DisplayClusterConfigurationJsonTypes_500.h, строка 110 · function

```
FRotator FDisplayClusterConfigurationJsonRotator_500::ToRotator(const FDisplayClusterConfigurationJsonRotator_500 & Data)
```

Возвращает результат FRotator с аргументами Data.Pitch, Data.Yaw, Data.Roll. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–113

```
112 Возвращает FRotator(Data.Pitch, Data.Yaw, Data.Roll)
```

<a id="sym-803895"></a>

## FDisplayClusterConfigurationJsonRotator_500::FromRotator

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON500/DisplayClusterConfigurationJsonTypes_500.h, строка 115 · function

```
FDisplayClusterConfigurationJsonRotator_500 FDisplayClusterConfigurationJsonRotator_500::FromRotator(const FRotator & Rotator)
```

Возвращает результат FDisplayClusterConfigurationJsonRotator_500 с аргументами Rotator.Pitch, Rotator.Yaw, Rotator.Roll. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–118

```
117 Возвращает FDisplayClusterConfigurationJsonRotator_500(Rotator.Pitch, Rotator.Yaw, Rotator.Roll)
```

<a id="sym-803896"></a>

## FDisplayClusterConfigurationJsonSizeInt_500::FDisplayClusterConfigurationJsonSizeInt_500

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON500/DisplayClusterConfigurationJsonTypes_500.h, строка 128 · function

```
FDisplayClusterConfigurationJsonSizeInt_500::FDisplayClusterConfigurationJsonSizeInt_500()
```

AST · строки 128–130

```
129 Инициализирует — : FDisplayClusterConfigurationJsonSizeInt_500(0, 0)
130 Пустое тело функции.
```

<a id="sym-803897"></a>

## FDisplayClusterConfigurationJsonSizeInt_500::FDisplayClusterConfigurationJsonSizeInt_500

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON500/DisplayClusterConfigurationJsonTypes_500.h, строка 132 · function

```
FDisplayClusterConfigurationJsonSizeInt_500::FDisplayClusterConfigurationJsonSizeInt_500(int W,int H)
```

AST · строки 132–134

```
133 Инициализирует — : Width(W), Height(H)
134 Пустое тело функции.
```

<a id="sym-803898"></a>

## FDisplayClusterConfigurationJsonSizeInt_500::ToPoint

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON500/DisplayClusterConfigurationJsonTypes_500.h, строка 144 · function

```
FIntPoint FDisplayClusterConfigurationJsonSizeInt_500::ToPoint(const FDisplayClusterConfigurationJsonSizeInt_500 & Data)
```

Возвращает результат FIntPoint с аргументами Data.Width, Data.Height. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 144–147

```
146 Возвращает FIntPoint(Data.Width, Data.Height)
```

<a id="sym-803899"></a>

## FDisplayClusterConfigurationJsonSizeInt_500::FromPoint

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON500/DisplayClusterConfigurationJsonTypes_500.h, строка 149 · function

```
FDisplayClusterConfigurationJsonSizeInt_500 FDisplayClusterConfigurationJsonSizeInt_500::FromPoint(const FIntPoint & Point)
```

Возвращает результат FDisplayClusterConfigurationJsonSizeInt_500 с аргументами Point.X, Point.Y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 149–152

```
151 Возвращает FDisplayClusterConfigurationJsonSizeInt_500(Point.X, Point.Y)
```

<a id="sym-803900"></a>

## FDisplayClusterConfigurationJsonSizeFloat_500::FDisplayClusterConfigurationJsonSizeFloat_500

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON500/DisplayClusterConfigurationJsonTypes_500.h, строка 162 · function

```
FDisplayClusterConfigurationJsonSizeFloat_500::FDisplayClusterConfigurationJsonSizeFloat_500()
```

AST · строки 162–164

```
163 Инициализирует — : FDisplayClusterConfigurationJsonSizeFloat_500(0.f, 0.f)
164 Пустое тело функции.
```

<a id="sym-803901"></a>

## FDisplayClusterConfigurationJsonSizeFloat_500::FDisplayClusterConfigurationJsonSizeFloat_500

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON500/DisplayClusterConfigurationJsonTypes_500.h, строка 166 · function

```
FDisplayClusterConfigurationJsonSizeFloat_500::FDisplayClusterConfigurationJsonSizeFloat_500(float W,float H)
```

AST · строки 166–168

```
167 Инициализирует — : Width(W), Height(H)
168 Пустое тело функции.
```

<a id="sym-803902"></a>

## FDisplayClusterConfigurationJsonSizeFloat_500::FDisplayClusterConfigurationJsonSizeFloat_500

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON500/DisplayClusterConfigurationJsonTypes_500.h, строка 170 · function

```
FDisplayClusterConfigurationJsonSizeFloat_500::FDisplayClusterConfigurationJsonSizeFloat_500(const FVector2D & Vector)
```

AST · строки 170–172

```
171 Инициализирует — : FDisplayClusterConfigurationJsonSizeFloat_500(Vector.X, Vector.Y)
172 Пустое тело функции.
```

<a id="sym-803903"></a>

## FDisplayClusterConfigurationJsonSizeFloat_500::ToVector

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON500/DisplayClusterConfigurationJsonTypes_500.h, строка 182 · function

```
FVector2D FDisplayClusterConfigurationJsonSizeFloat_500::ToVector(const FDisplayClusterConfigurationJsonSizeFloat_500 & Data)
```

Возвращает результат FVector2D с аргументами Data.Width, Data.Height. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 182–185

```
184 Возвращает FVector2D(Data.Width, Data.Height)
```

<a id="sym-803904"></a>

## FDisplayClusterConfigurationJsonSizeFloat_500::FromVector

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON500/DisplayClusterConfigurationJsonTypes_500.h, строка 187 · function

```
FDisplayClusterConfigurationJsonSizeFloat_500 FDisplayClusterConfigurationJsonSizeFloat_500::FromVector(const FVector2D & Vector)
```

Возвращает результат FDisplayClusterConfigurationJsonSizeFloat_500 с аргументами Vector.X, Vector.Y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 187–190

```
189 Возвращает FDisplayClusterConfigurationJsonSizeFloat_500(Vector.X, Vector.Y)
```

<a id="sym-803905"></a>

## FDisplayClusterConfigurationJsonMisc_500::FDisplayClusterConfigurationJsonMisc_500

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON500/DisplayClusterConfigurationJsonTypes_500.h, строка 214 · function

```
FDisplayClusterConfigurationJsonMisc_500::FDisplayClusterConfigurationJsonMisc_500()
```

AST · строки 214–220

```
215 Инициализирует — : bFollowLocalPlayerCamera(false) , bExitOnEsc(true) , bOverrideViewportsFromExternalConfig(false) , bOverrideTransformsFromExternalConfig(false) , ClusterOuterViewportsBufferRatio(0.66f)
220 Пустое тело функции.
```

<a id="sym-803906"></a>

## FDisplayClusterConfigurationJsonSceneComponentXform_500::FDisplayClusterConfigurationJsonSceneComponentXform_500

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON500/DisplayClusterConfigurationJsonTypes_500.h, строка 254 · function

```
FDisplayClusterConfigurationJsonSceneComponentXform_500::FDisplayClusterConfigurationJsonSceneComponentXform_500()
```

AST · строки 254–256

```
255 Инициализирует — : FDisplayClusterConfigurationJsonSceneComponentXform_500(FString(), FVector::ZeroVector, FRotator::ZeroRotator)
256 Пустое тело функции.
```

<a id="sym-803907"></a>

## FDisplayClusterConfigurationJsonSceneComponentXform_500::FDisplayClusterConfigurationJsonSceneComponentXform_500

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON500/DisplayClusterConfigurationJsonTypes_500.h, строка 258 · function

```
FDisplayClusterConfigurationJsonSceneComponentXform_500::FDisplayClusterConfigurationJsonSceneComponentXform_500(const FString & InParentId,const FVector & InLocation,const FRotator & InRotation)
```

AST · строки 258–262

```
259 Инициализирует — : ParentId(InParentId) , Location(InLocation) , Rotation(InRotation)
262 Пустое тело функции.
```

<a id="sym-803908"></a>

## FDisplayClusterConfigurationJsonSceneComponentCamera_500::FDisplayClusterConfigurationJsonSceneComponentCamera_500

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON500/DisplayClusterConfigurationJsonTypes_500.h, строка 283 · function

```
FDisplayClusterConfigurationJsonSceneComponentCamera_500::FDisplayClusterConfigurationJsonSceneComponentCamera_500()
```

AST · строки 283–285

```
284 Инициализирует — : FDisplayClusterConfigurationJsonSceneComponentCamera_500(FString(), FVector::ZeroVector, FRotator::ZeroRotator, 6.4f, false, DisplayClusterConfigurationStrings::config::scene::camera::CameraStereoOffsetNone)
285 Пустое тело функции.
```

<a id="sym-803909"></a>

## FDisplayClusterConfigurationJsonSceneComponentCamera_500::FDisplayClusterConfigurationJsonSceneComponentCamera_500

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON500/DisplayClusterConfigurationJsonTypes_500.h, строка 287 · function

```
FDisplayClusterConfigurationJsonSceneComponentCamera_500::FDisplayClusterConfigurationJsonSceneComponentCamera_500(const FString & InParentId,const FVector & InLocation,const FRotator & InRotation,float InInterpupillaryDistance,bool bInSwapEyes,const FString & InStereoOffset)
```

AST · строки 287–292

```
288 Инициализирует — : FDisplayClusterConfigurationJsonSceneComponentXform_500(InParentId, InLocation, InRotation) , InterpupillaryDistance(InInterpupillaryDistance) , SwapEyes(bInSwapEyes) , StereoOffset(InStereoOffset)
292 Пустое тело функции.
```

<a id="sym-803910"></a>

## FDisplayClusterConfigurationJsonSceneComponentScreen_500::FDisplayClusterConfigurationJsonSceneComponentScreen_500

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON500/DisplayClusterConfigurationJsonTypes_500.h, строка 313 · function

```
FDisplayClusterConfigurationJsonSceneComponentScreen_500::FDisplayClusterConfigurationJsonSceneComponentScreen_500()
```

AST · строки 313–315

```
314 Инициализирует — : FDisplayClusterConfigurationJsonSceneComponentScreen_500(FString(), FVector::ZeroVector, FRotator::ZeroRotator, FVector2D(1.f, 1.f))
315 Пустое тело функции.
```

<a id="sym-803911"></a>

## FDisplayClusterConfigurationJsonSceneComponentScreen_500::FDisplayClusterConfigurationJsonSceneComponentScreen_500

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/Formats/JSON500/DisplayClusterConfigurationJsonTypes_500.h, строка 317 · function

```
FDisplayClusterConfigurationJsonSceneComponentScreen_500::FDisplayClusterConfigurationJsonSceneComponentScreen_500(const FString & InParentId,const FVector & InLocation,const FRotator & InRotation,const FVector2D & InSize)
```

AST · строки 317–320

```
318 Инициализирует — : FDisplayClusterConfigurationJsonSceneComponentXform_500(InParentId, InLocation, InRotation) , Size(InSize)
320 Пустое тело функции.
```

<a id="sym-803912"></a>

## FDisplayClusterConfigurationVersionChecker::GetConfigVersion

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/VersionChecker/DisplayClusterConfigurationVersionChecker.cpp, строка 15 · function

```
EDisplayClusterConfigurationVersion FDisplayClusterConfigurationVersionChecker::GetConfigVersion(const FString & FilePath) const
```

AST · строки 15–28

```
18 Объявляет — EConfigFileType FileType = GetConfigFileType(FilePath);
20 Выбор ветви — switch (FileType)
22   Ветка EConfigFileType::Json
23     Возвращает GetConfigVersionJson(FilePath)
25   Ветка default
26     Возвращает EDisplayClusterConfigurationVersion::Unknown
```

<a id="sym-803913"></a>

## FDisplayClusterConfigurationVersionChecker::GetConfigVersionJson

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/VersionChecker/DisplayClusterConfigurationVersionChecker.cpp, строка 30 · function

```
EDisplayClusterConfigurationVersion FDisplayClusterConfigurationVersionChecker::GetConfigVersionJson(const FString & FilePath) const
```

AST · строки 30–68

```
32 Объявляет — FString JsonText;
35 Если (!FFileHelper::LoadFileToString(JsonText, *FilePath))
37   Вызывает UE_LOGF(LogDisplayClusterConfiguration, Error, "Couldn't read file: %ls", *FilePath)
38   Возвращает EDisplayClusterConfigurationVersion::Unknown
42 Объявляет — FDisplayClusterConfigurationVersionContainer JsonData;
43 Если (!FJsonObjectConverter::JsonObjectStringToUStruct<FDisplayClusterConfigurationVersionContainer>(JsonText, &JsonData, 0, 0))
45   Вызывает UE_LOGF(LogDisplayClusterConfiguration, Error, "Couldn't deserialize json file: %ls", *FilePath)
46   Возвращает EDisplayClusterConfigurationVersion::Unknown
50 Если (JsonData.nDisplay.Version.Equals(TEXT("23")) || // 426 was exporting .ndisplay configs with version "23" JsonData.nDisplay.Version.Equals(TEXT("4.23")) || // This and the following are just in case somebody manually has changed the version field JsonData.nDisplay.Version.Equals(TEXT("26")) || JsonData.nDisplay.Version.Equals(TEXT("4.26")))
55   Возвращает EDisplayClusterConfigurationVersion::Version_426
57 Иначе
57   Если (JsonData.nDisplay.Version.Equals(TEXT("4.27")))
59     Возвращает EDisplayClusterConfigurationVersion::Version_427
61   Иначе
61     Если (JsonData.nDisplay.Version.Equals(TEXT("5.00")))
63       Возвращает EDisplayClusterConfigurationVersion::Version_500
67 Возвращает EDisplayClusterConfigurationVersion::Unknown
```

<a id="sym-803914"></a>

## FDisplayClusterConfigurationVersionChecker::GetConfigFileType

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/VersionChecker/DisplayClusterConfigurationVersionChecker.cpp, строка 70 · function

```
FDisplayClusterConfigurationVersionChecker::EConfigFileType FDisplayClusterConfigurationVersionChecker::GetConfigFileType(const FString & InConfigPath) const
```

AST · строки 70–81

```
72 Объявляет — const FString Extension = FPaths::GetExtension(InConfigPath).ToLower();
73 Если (Extension.Equals(FString(DisplayClusterConfigurationStrings::file::FileExtJson), ESearchCase::IgnoreCase))
75   Вызывает UE_LOGF(LogDisplayClusterConfiguration, Log, "JSON config: %ls", *InConfigPath)
76   Возвращает EConfigFileType::Json
79 Вызывает UE_LOGF(LogDisplayClusterConfiguration, Warning, "Unknown file extension: %ls", *Extension)
80 Возвращает EConfigFileType::Unknown
```

<a id="sym-803915"></a>

## FDisplayClusterConfigurationVersionChecker::FDisplayClusterConfigurationVersionChecker

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/VersionChecker/DisplayClusterConfigurationVersionChecker.h, строка 15 · prototype

```
FDisplayClusterConfigurationVersionChecker::FDisplayClusterConfigurationVersionChecker()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-803916"></a>

## FDisplayClusterConfigurationVersionChecker::~FDisplayClusterConfigurationVersionChecker

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/VersionChecker/DisplayClusterConfigurationVersionChecker.h, строка 16 · prototype

```
FDisplayClusterConfigurationVersionChecker::~FDisplayClusterConfigurationVersionChecker()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-803917"></a>

## FDisplayClusterConfigurationVersionChecker::GetConfigVersion

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/VersionChecker/DisplayClusterConfigurationVersionChecker.h, строка 20 · prototype

```
EDisplayClusterConfigurationVersion FDisplayClusterConfigurationVersionChecker::GetConfigVersion(const FString & FilePath) const
```

[Разбор связанной реализации](symbols-0804.md#sym-803912)

Комментарий исходника

```
Returns version of a specified config file
```

<a id="sym-803918"></a>

## FDisplayClusterConfigurationVersionChecker::GetConfigVersionJson

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/VersionChecker/DisplayClusterConfigurationVersionChecker.h, строка 24 · prototype

```
EDisplayClusterConfigurationVersion FDisplayClusterConfigurationVersionChecker::GetConfigVersionJson(const FString & FilePath) const
```

[Разбор связанной реализации](symbols-0804.md#sym-803913)

Комментарий исходника

```
Helper function to deal with JSON files that might be of different version
```

<a id="sym-803919"></a>

## FDisplayClusterConfigurationVersionChecker::GetConfigFileType

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Private/VersionChecker/DisplayClusterConfigurationVersionChecker.h, строка 33 · prototype

```
EConfigFileType FDisplayClusterConfigurationVersionChecker::GetConfigFileType(const FString & InConfigPath) const
```

[Разбор связанной реализации](symbols-0804.md#sym-803914)

<a id="sym-803920"></a>

## FDisplayClusterConfigurationInfo::FDisplayClusterConfigurationInfo

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes.h, строка 30 · function

```
FDisplayClusterConfigurationInfo::FDisplayClusterConfigurationInfo()
```

AST · строки 30–32

```
31 Инициализирует — : Version(DisplayClusterConfiguration::GetCurrentConfigurationSchemeMarker())
32 Пустое тело функции.
```

<a id="sym-803921"></a>

## UDisplayClusterConfigurationSceneComponent::UDisplayClusterConfigurationSceneComponent

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes.h, строка 53 · function

```
UDisplayClusterConfigurationSceneComponent::UDisplayClusterConfigurationSceneComponent()
```

AST · строки 53–55

```
54 Инициализирует — : UDisplayClusterConfigurationSceneComponent(FString(), FVector::ZeroVector, FRotator::ZeroRotator)
55 Пустое тело функции.
```

<a id="sym-803922"></a>

## UDisplayClusterConfigurationSceneComponent::UDisplayClusterConfigurationSceneComponent

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes.h, строка 57 · function

```
UDisplayClusterConfigurationSceneComponent::UDisplayClusterConfigurationSceneComponent(const FString & InParentId,const FVector & InLocation,const FRotator & InRotation)
```

AST · строки 57–61

```
58 Инициализирует — : ParentId(InParentId) , Location(InLocation) , Rotation(InRotation)
61 Пустое тело функции.
```

<a id="sym-803923"></a>

## UDisplayClusterConfigurationSceneComponentXform::UDisplayClusterConfigurationSceneComponentXform

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes.h, строка 81 · function

```
UDisplayClusterConfigurationSceneComponentXform::UDisplayClusterConfigurationSceneComponentXform()
```

AST · строки 81–83

```
82 Инициализирует — : UDisplayClusterConfigurationSceneComponentXform(FString(), FVector::ZeroVector, FRotator::ZeroRotator)
83 Пустое тело функции.
```

<a id="sym-803924"></a>

## UDisplayClusterConfigurationSceneComponentXform::UDisplayClusterConfigurationSceneComponentXform

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes.h, строка 85 · function

```
UDisplayClusterConfigurationSceneComponentXform::UDisplayClusterConfigurationSceneComponentXform(const FString & InParentId,const FVector & InLocation,const FRotator & InRotation)
```

AST · строки 85–87

```
86 Инициализирует — : UDisplayClusterConfigurationSceneComponent(InParentId , InLocation, InRotation)
87 Пустое тело функции.
```

<a id="sym-803925"></a>

## UDisplayClusterConfigurationSceneComponentScreen::UDisplayClusterConfigurationSceneComponentScreen

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes.h, строка 97 · function

```
UDisplayClusterConfigurationSceneComponentScreen::UDisplayClusterConfigurationSceneComponentScreen()
```

AST · строки 97–99

```
98 Инициализирует — : UDisplayClusterConfigurationSceneComponentScreen(FString(), FVector::ZeroVector, FRotator::ZeroRotator, FVector2D(100.f, 100.f))
99 Пустое тело функции.
```

<a id="sym-803926"></a>

## UDisplayClusterConfigurationSceneComponentScreen::UDisplayClusterConfigurationSceneComponentScreen

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes.h, строка 101 · function

```
UDisplayClusterConfigurationSceneComponentScreen::UDisplayClusterConfigurationSceneComponentScreen(const FString & InParentId,const FVector & InLocation,const FRotator & InRotation,const FVector2D & InSize)
```

AST · строки 101–104

```
102 Инициализирует — : UDisplayClusterConfigurationSceneComponent(InParentId, InLocation, InRotation) , Size(InSize)
104 Пустое тело функции.
```

<a id="sym-803927"></a>

## UDisplayClusterConfigurationSceneComponentCamera::UDisplayClusterConfigurationSceneComponentCamera

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes.h, строка 118 · function

```
UDisplayClusterConfigurationSceneComponentCamera::UDisplayClusterConfigurationSceneComponentCamera()
```

AST · строки 118–120

```
119 Инициализирует — : UDisplayClusterConfigurationSceneComponentCamera(FString(), FVector::ZeroVector, FRotator::ZeroRotator, 6.4f, false, EDisplayClusterConfigurationEyeStereoOffset::None)
120 Пустое тело функции.
```

<a id="sym-803928"></a>

## UDisplayClusterConfigurationSceneComponentCamera::UDisplayClusterConfigurationSceneComponentCamera

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes.h, строка 122 · function

```
UDisplayClusterConfigurationSceneComponentCamera::UDisplayClusterConfigurationSceneComponentCamera(const FString & InParentId,const FVector & InLocation,const FRotator & InRotation,float InInterpupillaryDistance,bool bInSwapEyes,EDisplayClusterConfigurationEyeStereoOffset InStereoOffset)
```

AST · строки 122–128

```
124 Инициализирует — : UDisplayClusterConfigurationSceneComponent(InParentId, InLocation, InRotation) , InterpupillaryDistance(InInterpupillaryDistance) , bSwapEyes(bInSwapEyes) , StereoOffset(InStereoOffset)
128 Пустое тело функции.
```

<a id="sym-803929"></a>

## UDisplayClusterConfigurationScene::GetObjectsToExport

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes.h, строка 158 · prototype

```
void UDisplayClusterConfigurationScene::GetObjectsToExport(TArray<UObject * > & OutObjects)
```

[Разбор связанной реализации](symbols-0804.md#sym-803661)

<a id="sym-803930"></a>

## FDisplayClusterConfigurationPrimaryNodePorts::FDisplayClusterConfigurationPrimaryNodePorts

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes.h, строка 171 · prototype

```
FDisplayClusterConfigurationPrimaryNodePorts::FDisplayClusterConfigurationPrimaryNodePorts()
```

[Разбор связанной реализации](symbols-0804.md#sym-803662)

<a id="sym-803931"></a>

## FDisplayClusterConfigurationClusterSync::FDisplayClusterConfigurationClusterSync

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes.h, строка 220 · prototype

```
FDisplayClusterConfigurationClusterSync::FDisplayClusterConfigurationClusterSync()
```

[Разбор связанной реализации](symbols-0804.md#sym-803663)

<a id="sym-803932"></a>

## FDisplayClusterConfigurationNetworkSettings::FDisplayClusterConfigurationNetworkSettings

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes.h, строка 238 · prototype

```
FDisplayClusterConfigurationNetworkSettings::FDisplayClusterConfigurationNetworkSettings()
```

[Разбор связанной реализации](symbols-0804.md#sym-803664)

<a id="sym-803933"></a>

## FDisplayClusterConfigurationFailoverSettings::FDisplayClusterConfigurationFailoverSettings

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes.h, строка 274 · prototype

```
FDisplayClusterConfigurationFailoverSettings::FDisplayClusterConfigurationFailoverSettings()
```

[Разбор связанной реализации](symbols-0804.md#sym-803665)

<a id="sym-803934"></a>

## UDisplayClusterConfigurationClusterNode::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes.h, строка 316 · prototype

```
UDisplayClusterConfigurationClusterNode::DECLARE_MULTICAST_DELEGATE_OneParam(FOnPostEditChangeChainProperty,const FPropertyChangedChainEvent &)
```

Явное объявление · строки 316–316

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPostEditChangeChainProperty,const FPropertyChangedChainEvent &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-803935"></a>

## UDisplayClusterConfigurationClusterNode::UDisplayClusterConfigurationClusterNode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes.h, строка 321 · prototype

```
UDisplayClusterConfigurationClusterNode::UDisplayClusterConfigurationClusterNode()
```

[Разбор связанной реализации](symbols-0804.md#sym-803655)

<a id="sym-803936"></a>

## UDisplayClusterConfigurationClusterNode::GetViewportIds

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes.h, строка 324 · prototype

```
void UDisplayClusterConfigurationClusterNode::GetViewportIds(TArray<FString> & OutViewportIds) const
```

[Разбор связанной реализации](symbols-0804.md#sym-803667)

<a id="sym-803937"></a>

## UDisplayClusterConfigurationClusterNode::GetViewport

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes.h, строка 327 · prototype

```
UDisplayClusterConfigurationViewport * UDisplayClusterConfigurationClusterNode::GetViewport(const FString & ViewportId) const
```

[Разбор связанной реализации](symbols-0804.md#sym-803668)

<a id="sym-803938"></a>

## UDisplayClusterConfigurationClusterNode::GetReferencedMeshNames

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes.h, строка 331 · prototype

```
void UDisplayClusterConfigurationClusterNode::GetReferencedMeshNames(TArray<FString> & OutMeshNames) const
```

[Разбор связанной реализации](symbols-0804.md#sym-803669)

Комментарий исходника

```
Return all references to meshes from policy, and other
```

<a id="sym-803939"></a>

## UDisplayClusterConfigurationClusterNode::PostLoad

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes.h, строка 335 · prototype

```
void UDisplayClusterConfigurationClusterNode::PostLoad()
```

[Разбор связанной реализации](symbols-0804.md#sym-803653)

<a id="sym-803940"></a>

## UDisplayClusterConfigurationClusterNode::Serialize

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes.h, строка 336 · prototype

```
void UDisplayClusterConfigurationClusterNode::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0804.md#sym-803654)

<a id="sym-803941"></a>

## UDisplayClusterConfigurationClusterNode::PostEditChangeChainProperty

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes.h, строка 339 · prototype

```
void UDisplayClusterConfigurationClusterNode::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0804.md#sym-803651)

<a id="sym-803942"></a>

## UDisplayClusterConfigurationClusterNode::GetObjectsToExport

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes.h, строка 413 · prototype

```
void UDisplayClusterConfigurationClusterNode::GetObjectsToExport(TArray<UObject * > & OutObjects)
```

[Разбор связанной реализации](symbols-0804.md#sym-803657)

<a id="sym-803943"></a>

## UDisplayClusterConfigurationHostDisplayData::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes.h, строка 422 · prototype

```
UDisplayClusterConfigurationHostDisplayData::DECLARE_MULTICAST_DELEGATE_OneParam(FOnPostEditChangeChainProperty,const FPropertyChangedChainEvent &)
```

Явное объявление · строки 422–422

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPostEditChangeChainProperty,const FPropertyChangedChainEvent &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-803944"></a>

## UDisplayClusterConfigurationHostDisplayData::UDisplayClusterConfigurationHostDisplayData

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes.h, строка 427 · prototype

```
UDisplayClusterConfigurationHostDisplayData::UDisplayClusterConfigurationHostDisplayData()
```

[Разбор связанной реализации](symbols-0804.md#sym-803656)

<a id="sym-803945"></a>

## UDisplayClusterConfigurationHostDisplayData::PostEditChangeChainProperty

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes.h, строка 432 · prototype

```
void UDisplayClusterConfigurationHostDisplayData::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0804.md#sym-803652)

Комментарий исходника

```
UObject interface
```

<a id="sym-803946"></a>

## UDisplayClusterConfigurationCluster::PostLoad

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes.h, строка 502 · prototype

```
void UDisplayClusterConfigurationCluster::PostLoad()
```

[Разбор связанной реализации](symbols-0804.md#sym-803658)

Комментарий исходника

```
~ Begin UObject interface
```

<a id="sym-803947"></a>

## UDisplayClusterConfigurationCluster::GetObjectsToExport

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes.h, строка 506 · prototype

```
void UDisplayClusterConfigurationCluster::GetObjectsToExport(TArray<UObject * > & OutObjects)
```

[Разбор связанной реализации](symbols-0804.md#sym-803659)

<a id="sym-803948"></a>

## UDisplayClusterConfigurationCluster::GetReferencedMeshNames

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes.h, строка 511 · prototype

```
void UDisplayClusterConfigurationCluster::GetReferencedMeshNames(TArray<FString> & OutMeshNames) const
```

[Разбор связанной реализации](symbols-0804.md#sym-803672)

Комментарий исходника

```
Return all references to meshes from policy, and other
```

<a id="sym-803949"></a>

## UDisplayClusterConfigurationCluster::GetNodeIds

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes.h, строка 515 · prototype

```
void UDisplayClusterConfigurationCluster::GetNodeIds(TArray<FString> & OutNodeIds) const
```

[Разбор связанной реализации](symbols-0804.md#sym-803670)

Комментарий исходника

```
Nodes API
```

<a id="sym-803950"></a>

## UDisplayClusterConfigurationCluster::GetNode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes.h, строка 518 · prototype

```
UDisplayClusterConfigurationClusterNode * UDisplayClusterConfigurationCluster::GetNode(const FString & NodeId) const
```

[Разбор связанной реализации](symbols-0804.md#sym-803671)

<a id="sym-803951"></a>

## UDisplayClusterConfigurationData::UDisplayClusterConfigurationData

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes.h, строка 552 · prototype

```
UDisplayClusterConfigurationData::UDisplayClusterConfigurationData()
```

[Разбор связанной реализации](symbols-0804.md#sym-803633)

<a id="sym-803952"></a>

## UDisplayClusterConfigurationData::GetPrimaryNode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes.h, строка 558 · prototype

```
UDisplayClusterConfigurationClusterNode * UDisplayClusterConfigurationData::GetPrimaryNode() const
```

[Разбор связанной реализации](symbols-0804.md#sym-803634)

Комментарий исходника

```
Returns primary node configuration. Otherwise nullptr.
```

<a id="sym-803953"></a>

## UDisplayClusterConfigurationData::GetNode

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes.h, строка 562 · prototype

```
UDisplayClusterConfigurationClusterNode * UDisplayClusterConfigurationData::GetNode(const FString & NodeId) const
```

[Разбор связанной реализации](symbols-0804.md#sym-803635)

Комментарий исходника

```
Returns specific node configuration. Otherwise nullptr.
```

<a id="sym-803954"></a>

## UDisplayClusterConfigurationData::GetViewport

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes.h, строка 566 · prototype

```
UDisplayClusterConfigurationViewport * UDisplayClusterConfigurationData::GetViewport(const FString & NodeId,const FString & ViewportId) const
```

[Разбор связанной реализации](symbols-0804.md#sym-803636)

Комментарий исходника

```
Viewports API
```

<a id="sym-803955"></a>

## UDisplayClusterConfigurationData::ForEachViewport

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes.h, строка 569 · prototype

```
void UDisplayClusterConfigurationData::ForEachViewport(const TFunction<void (const TObjectPtr<UDisplayClusterConfigurationViewport> &)> & Function) const
```

[Разбор связанной реализации](symbols-0804.md#sym-803637)

Комментарий исходника

```
Execute a function on each viewport in each cluster node
```

<a id="sym-803956"></a>

## UDisplayClusterConfigurationData::AssignPostprocess

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes.h, строка 582 · prototype

```
bool UDisplayClusterConfigurationData::AssignPostprocess(const FString & NodeId,const FString & PostprocessId,const FString & Type,TMap<FString,FString> Parameters,int32 Order=-1)
```

[Разбор связанной реализации](symbols-0804.md#sym-803638)

Комментарий исходника

```
Update\Create node postprocess

@param PostprocessId - Unique postprocess name
@param Type          - Postprocess type id
@param Parameters    - Postprocess parameters
@param Order         - Control the rendering order of post-processing. Larger value is displayed last

@return - true, if success
```

<a id="sym-803957"></a>

## UDisplayClusterConfigurationData::RemovePostprocess

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes.h, строка 585 · prototype

```
bool UDisplayClusterConfigurationData::RemovePostprocess(const FString & NodeId,const FString & PostprocessId)
```

[Разбор связанной реализации](symbols-0804.md#sym-803639)

<a id="sym-803958"></a>

## UDisplayClusterConfigurationData::GetPostprocess

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes.h, строка 588 · prototype

```
bool UDisplayClusterConfigurationData::GetPostprocess(const FString & NodeId,const FString & PostprocessId,FDisplayClusterConfigurationPostprocess & OutPostprocess) const
```

[Разбор связанной реализации](symbols-0804.md#sym-803640)

<a id="sym-803959"></a>

## UDisplayClusterConfigurationData::GetProjectionPolicy

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes.h, строка 591 · prototype

```
bool UDisplayClusterConfigurationData::GetProjectionPolicy(const FString & NodeId,const FString & ViewportId,FDisplayClusterConfigurationProjection & OutProjection) const
```

[Разбор связанной реализации](symbols-0804.md#sym-803641)

<a id="sym-803960"></a>

## UDisplayClusterConfigurationData::GetReferencedMeshNames

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes.h, строка 595 · prototype

```
void UDisplayClusterConfigurationData::GetReferencedMeshNames(TArray<FString> & OutMeshNames) const
```

[Разбор связанной реализации](symbols-0804.md#sym-803673)

Комментарий исходника

```
Return all references to meshes from policy, and other
```

<a id="sym-803961"></a>

## UDisplayClusterConfigurationData::GetNumberOfClusterNodes

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes.h, строка 599 · prototype

```
uint32 UDisplayClusterConfigurationData::GetNumberOfClusterNodes() const
```

[Разбор связанной реализации](symbols-0804.md#sym-803674)

Комментарий исходника

```
Returns number of nodes in current cluster
```

<a id="sym-803962"></a>

## UDisplayClusterConfigurationData::GetPrimaryNodeAddress

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes.h, строка 602 · prototype

```
FString UDisplayClusterConfigurationData::GetPrimaryNodeAddress() const
```

[Разбор связанной реализации](symbols-0804.md#sym-803675)

Комментарий исходника

```
Returns primary node IP address of current cluster
```

<a id="sym-803963"></a>

## UDisplayClusterConfigurationData::CreateNewConfigData

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes.h, строка 644 · prototype

```
UDisplayClusterConfigurationData * UDisplayClusterConfigurationData::CreateNewConfigData(UObject * Owner=nullptr,EObjectFlags ObjectFlags=RF_NoFlags)
```

[Разбор связанной реализации](symbols-0804.md#sym-803676)

Комментарий исходника

```
Create empty config data.
```

<a id="sym-803964"></a>

## UDisplayClusterConfigurationData::PostEditChangeChainProperty

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes.h, строка 674 · prototype

```
void UDisplayClusterConfigurationData::PostEditChangeChainProperty(struct FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0804.md#sym-803677)

Комментарий исходника

```
UObject interface
```

<a id="sym-803965"></a>

## FDisplayClusterReplaceTextureCropRectangle::ToRect

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_Base.h, строка 57 · prototype

```
FIntRect FDisplayClusterReplaceTextureCropRectangle::ToRect() const
```

[Разбор связанной реализации](symbols-0804.md#sym-803631)

<a id="sym-803966"></a>

## FDisplayClusterConfigurationRectangle::FDisplayClusterConfigurationRectangle

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_Base.h, строка 78 · function

```
FDisplayClusterConfigurationRectangle::FDisplayClusterConfigurationRectangle()
```

AST · строки 78–80

```
79 Инициализирует — : X(0), Y(0), W(0), H(0)
80 Пустое тело функции.
```

<a id="sym-803967"></a>

## FDisplayClusterConfigurationRectangle::FDisplayClusterConfigurationRectangle

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_Base.h, строка 82 · function

```
FDisplayClusterConfigurationRectangle::FDisplayClusterConfigurationRectangle(int32 _X,int32 _Y,int32 _W,int32 _H)
```

AST · строки 82–84

```
83 Инициализирует — : X(_X), Y(_Y), W(_W), H(_H)
84 Пустое тело функции.
```

<a id="sym-803968"></a>

## FDisplayClusterConfigurationRectangle::ToRect

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_Base.h, строка 86 · prototype

```
FIntRect FDisplayClusterConfigurationRectangle::ToRect() const
```

[Разбор связанной реализации](symbols-0804.md#sym-803632)

<a id="sym-803969"></a>

## UDisplayClusterConfigurationData_Base::GetExportedObjectsMemberName

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_Base.h, строка 113 · function

```
FName UDisplayClusterConfigurationData_Base::GetExportedObjectsMemberName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UDisplayClusterConfigurationData_Base, ExportedObjects. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–116

```
115 Возвращает GET_MEMBER_NAME_CHECKED(UDisplayClusterConfigurationData_Base, ExportedObjects)
```

<a id="sym-803970"></a>

## UDisplayClusterConfigurationData_Base::Serialize

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_Base.h, строка 119 · prototype

```
void UDisplayClusterConfigurationData_Base::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0804.md#sym-803660)

Комментарий исходника

```
UObject
```

<a id="sym-803971"></a>

## UDisplayClusterConfigurationData_Base::OnPreCompile

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_Base.h, строка 127 · function

```
void UDisplayClusterConfigurationData_Base::OnPreCompile(class FCompilerResultsLog & MessageLog)
```

AST · строки 127–127

```
127 Пустое тело функции.
```

<a id="sym-803972"></a>

## UDisplayClusterConfigurationData_Base::GetObjectsToExport

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_Base.h, строка 132 · function

```
void UDisplayClusterConfigurationData_Base::GetObjectsToExport(TArray<UObject * > & OutObjects)
```

AST · строки 132–132

```
132 Пустое тело функции.
```

<a id="sym-803973"></a>

## FDisplayClusterConfigurationProjection::FDisplayClusterConfigurationProjection

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_Base.h, строка 175 · prototype

```
FDisplayClusterConfigurationProjection::FDisplayClusterConfigurationProjection()
```

[Разбор связанной реализации](symbols-0804.md#sym-803642)

<a id="sym-803974"></a>

## FDisplayClusterConfigurationProjection::ShouldDisplayICVFXCategory

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_Base.h, строка 180 · prototype

```
bool FDisplayClusterConfigurationProjection::ShouldDisplayICVFXCategory() const
```

[Разбор связанной реализации](symbols-0804.md#sym-803643)

Комментарий исходника

```
The ICVFX properties of the viewport will only be displayed in the UI if this function returns true.
```

<a id="sym-803975"></a>

## FDisplayClusterConfigurationICVFX_LightcardCustomOCIO::FindOCIOConfiguration

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_ICVFX.h, строка 37 · prototype

```
const FOpenColorIOColorConversionSettings * FDisplayClusterConfigurationICVFX_LightcardCustomOCIO::FindOCIOConfiguration(const FString & InViewportId) const
```

[Разбор связанной реализации](symbols-0804.md#sym-803682)

Комментарий исходника

```
Return LightCard OCIO configuration for the specified viewport. Return nullptr if no OCIO.
```

<a id="sym-803976"></a>

## FDisplayClusterConfigurationICVFX_ViewportOCIO::FindOCIOConfiguration

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_ICVFX.h, строка 56 · prototype

```
const FOpenColorIOColorConversionSettings * FDisplayClusterConfigurationICVFX_ViewportOCIO::FindOCIOConfiguration(const FString & InViewportId) const
```

[Разбор связанной реализации](symbols-0804.md#sym-803683)

Комментарий исходника

```
Return OCIO configuration for the specified viewport. Return nullptr if no OCIO.
```

<a id="sym-803977"></a>

## FDisplayClusterConfigurationICVFX_CameraOCIO::FindOCIOConfiguration

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_ICVFX.h, строка 75 · prototype

```
const FOpenColorIOColorConversionSettings * FDisplayClusterConfigurationICVFX_CameraOCIO::FindOCIOConfiguration(const FString & InClusterNodeId) const
```

[Разбор связанной реализации](symbols-0804.md#sym-803684)

Комментарий исходника

```
Return InCamera OCIO configuration for the specified cluster node. Return nullptr if no OCIO.
```

<a id="sym-803978"></a>

## FDisplayClusterConfigurationICVFX_CameraOCIO::IsInnerFrustumViewportSettingsEqual

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_ICVFX.h, строка 78 · prototype

```
bool FDisplayClusterConfigurationICVFX_CameraOCIO::IsInnerFrustumViewportSettingsEqual(const FString & InClusterNodeId1,const FString & InClusterNodeId2) const
```

[Разбор связанной реализации](symbols-0804.md#sym-803686)

Комментарий исходника

```
Returns true if the InCamera OCIO configuration is the same for the input nodes.
```

<a id="sym-803979"></a>

## FDisplayClusterConfigurationICVFX_CameraOCIO::IsChromakeyViewportSettingsEqual

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_ICVFX.h, строка 81 · prototype

```
bool FDisplayClusterConfigurationICVFX_CameraOCIO::IsChromakeyViewportSettingsEqual(const FString & InClusterNodeId1,const FString & InClusterNodeId2) const
```

[Разбор связанной реализации](symbols-0804.md#sym-803685)

Комментарий исходника

```
Returns true if the Chromakey OCIO configuration is the same for the input nodes.
```

<a id="sym-803980"></a>

## FDisplayClusterConfigurationICVFX_LightcardOCIO::FindOCIOConfiguration

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_ICVFX.h, строка 100 · prototype

```
const FOpenColorIOColorConversionSettings * FDisplayClusterConfigurationICVFX_LightcardOCIO::FindOCIOConfiguration(const FString & InViewportId,const FDisplayClusterConfigurationICVFX_ViewportOCIO & InViewportOCIO) const
```

[Разбор связанной реализации](symbols-0804.md#sym-803689)

Комментарий исходника

```
Return LightCard OCIO configuration for the specified viewport. Return nullptr if no OCIO.
```

<a id="sym-803981"></a>

## FDisplayClusterConfigurationICVFX_VisibilityList::IsVisibilityListValid

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_ICVFX.h, строка 119 · prototype

```
bool FDisplayClusterConfigurationICVFX_VisibilityList::IsVisibilityListValid() const
```

[Разбор связанной реализации](symbols-0804.md#sym-803712)

Комментарий исходника

```
returns true if there is at least one valid value in the visibility list.
```

<a id="sym-803982"></a>

## FDisplayClusterConfigurationICVFX_ChromakeyRenderSettings::FDisplayClusterConfigurationICVFX_ChromakeyRenderSettings

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_ICVFX.h, строка 246 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FDisplayClusterConfigurationICVFX_ChromakeyRenderSettings::FDisplayClusterConfigurationICVFX_ChromakeyRenderSettings()
```

Явное объявление · строки 246–246

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-803983"></a>

## FDisplayClusterConfigurationICVFX_ChromakeyRenderSettings::~FDisplayClusterConfigurationICVFX_ChromakeyRenderSettings

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_ICVFX.h, строка 247 · prototype

```
FDisplayClusterConfigurationICVFX_ChromakeyRenderSettings::~FDisplayClusterConfigurationICVFX_ChromakeyRenderSettings()
```

Явное объявление · строки 247–247

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-803984"></a>

## FDisplayClusterConfigurationICVFX_ChromakeyRenderSettings::FDisplayClusterConfigurationICVFX_ChromakeyRenderSettings

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_ICVFX.h, строка 248 · prototype

```
FDisplayClusterConfigurationICVFX_ChromakeyRenderSettings::FDisplayClusterConfigurationICVFX_ChromakeyRenderSettings(const FDisplayClusterConfigurationICVFX_ChromakeyRenderSettings &)
```

Явное объявление · строки 248–248

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-803985"></a>

## FDisplayClusterConfigurationICVFX_ChromakeyRenderSettings::FDisplayClusterConfigurationICVFX_ChromakeyRenderSettings

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_ICVFX.h, строка 249 · prototype

```
FDisplayClusterConfigurationICVFX_ChromakeyRenderSettings::FDisplayClusterConfigurationICVFX_ChromakeyRenderSettings(FDisplayClusterConfigurationICVFX_ChromakeyRenderSettings &&)
```

Явное объявление · строки 249–249

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-803986"></a>

## FDisplayClusterConfigurationICVFX_ChromakeyRenderSettings::operator =

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_ICVFX.h, строка 250 · prototype

```
FDisplayClusterConfigurationICVFX_ChromakeyRenderSettings & FDisplayClusterConfigurationICVFX_ChromakeyRenderSettings::operator =(const FDisplayClusterConfigurationICVFX_ChromakeyRenderSettings &)
```

Явное объявление · строки 250–250

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-803987"></a>

## FDisplayClusterConfigurationICVFX_ChromakeyRenderSettings::operator =

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_ICVFX.h, строка 251 · prototype

```
FDisplayClusterConfigurationICVFX_ChromakeyRenderSettings & FDisplayClusterConfigurationICVFX_ChromakeyRenderSettings::operator =(FDisplayClusterConfigurationICVFX_ChromakeyRenderSettings &&)
```

Явное объявление · строки 251–251

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-803988"></a>

## FDisplayClusterConfigurationICVFX_ChromakeyRenderSettings::ShouldUseChromakeyViewport

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_ICVFX.h, строка 256 · prototype

```
bool FDisplayClusterConfigurationICVFX_ChromakeyRenderSettings::ShouldUseChromakeyViewport(const FDisplayClusterConfigurationICVFX_StageSettings & InStageSettings) const
```

[Разбор связанной реализации](symbols-0804.md#sym-803717)

Комментарий исходника

```
true if chromakey viewport is used in  ICVFX.
```

<a id="sym-803989"></a>

## FDisplayClusterConfigurationICVFX_ChromakeyMarkers::FDisplayClusterConfigurationICVFX_ChromakeyMarkers

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_ICVFX.h, строка 303 · prototype

```
FDisplayClusterConfigurationICVFX_ChromakeyMarkers::FDisplayClusterConfigurationICVFX_ChromakeyMarkers()
```

[Разбор связанной реализации](symbols-0804.md#sym-803679)

<a id="sym-803990"></a>

## FDisplayClusterConfigurationICVFX_ChromakeySettings::FDisplayClusterConfigurationICVFX_ChromakeySettings

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_ICVFX.h, строка 337 · function

```
FDisplayClusterConfigurationICVFX_ChromakeySettings::FDisplayClusterConfigurationICVFX_ChromakeySettings()
```

AST · строки 337–340

```
339 Инициализирует — : ChromakeyColor(0, 0.5f, 0)
340 Пустое тело функции.
```

<a id="sym-803991"></a>

## FDisplayClusterConfigurationICVFX_ChromakeySettings::GetChromakeyType

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_ICVFX.h, строка 344 · prototype

```
EDisplayClusterShaderParametersICVFX_ChromakeySource FDisplayClusterConfigurationICVFX_ChromakeySettings::GetChromakeyType(const FDisplayClusterConfigurationICVFX_StageSettings & InStageSettings) const
```

[Разбор связанной реализации](symbols-0804.md#sym-803704)

Комментарий исходника

```
Get Type of Chromakey: disabled, filling all internal frustum or rendering Chromakey actors.
```

<a id="sym-803992"></a>

## FDisplayClusterConfigurationICVFX_ChromakeySettings::GetChromakeyRenderSettings

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_ICVFX.h, строка 349 · prototype

```
const FDisplayClusterConfigurationICVFX_ChromakeyRenderSettings * FDisplayClusterConfigurationICVFX_ChromakeySettings::GetChromakeyRenderSettings(const FDisplayClusterConfigurationICVFX_StageSettings & InStageSettings) const
```

[Разбор связанной реализации](symbols-0804.md#sym-803706)

Комментарий исходника

```
Get the Chromakey render settings
Return nullptr if Chromakey: is disabled or its type does not use rendering
```

<a id="sym-803993"></a>

## FDisplayClusterConfigurationICVFX_ChromakeySettings::GetWritableChromakeyRenderSettings

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_ICVFX.h, строка 354 · prototype

```
FDisplayClusterConfigurationICVFX_ChromakeyRenderSettings * FDisplayClusterConfigurationICVFX_ChromakeySettings::GetWritableChromakeyRenderSettings(const FDisplayClusterConfigurationICVFX_StageSettings & InStageSettings)
```

[Разбор связанной реализации](symbols-0804.md#sym-803705)

Комментарий исходника

```
Get the writable Chromakey render settings
Return nullptr if Chromakey: is disabled or its type does not use rendering
```

<a id="sym-803994"></a>

## FDisplayClusterConfigurationICVFX_ChromakeySettings::GetChromakeyColor

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_ICVFX.h, строка 357 · prototype

```
const FLinearColor & FDisplayClusterConfigurationICVFX_ChromakeySettings::GetChromakeyColor(const FDisplayClusterConfigurationICVFX_StageSettings & InStageSettings) const
```

[Разбор связанной реализации](symbols-0804.md#sym-803707)

Комментарий исходника

```
Get the Chromakey color value
```

<a id="sym-803995"></a>

## FDisplayClusterConfigurationICVFX_ChromakeySettings::GetOverlapChromakeyColor

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_ICVFX.h, строка 360 · prototype

```
const FLinearColor & FDisplayClusterConfigurationICVFX_ChromakeySettings::GetOverlapChromakeyColor(const FDisplayClusterConfigurationICVFX_StageSettings & InStageSettings) const
```

[Разбор связанной реализации](symbols-0804.md#sym-803708)

Комментарий исходника

```
Get the Chromakey overlap color value
```

<a id="sym-803996"></a>

## FDisplayClusterConfigurationICVFX_ChromakeySettings::GetChromakeyMarkers

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_ICVFX.h, строка 365 · prototype

```
const FDisplayClusterConfigurationICVFX_ChromakeyMarkers * FDisplayClusterConfigurationICVFX_ChromakeySettings::GetChromakeyMarkers(const FDisplayClusterConfigurationICVFX_StageSettings & InStageSettings) const
```

[Разбор связанной реализации](symbols-0804.md#sym-803710)

Комментарий исходника

```
Get the Chromakey markers settings
Return nullptr if Chromakey markers is :disabled
```

<a id="sym-803997"></a>

## FDisplayClusterConfigurationICVFX_ChromakeySettings::GetOverlapChromakeyMarkers

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_ICVFX.h, строка 370 · prototype

```
const FDisplayClusterConfigurationICVFX_ChromakeyMarkers * FDisplayClusterConfigurationICVFX_ChromakeySettings::GetOverlapChromakeyMarkers(const FDisplayClusterConfigurationICVFX_StageSettings & InStageSettings) const
```

[Разбор связанной реализации](symbols-0804.md#sym-803711)

Комментарий исходника

```
Get the Chromakey overlap markers settings
Return nullptr if Chromakey overlap markers is disabled
```

<a id="sym-803998"></a>

## FDisplayClusterConfigurationICVFX_ChromakeySettings::ImplGetChromakeyMarkers

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_ICVFX.h, строка 374 · prototype

```
const FDisplayClusterConfigurationICVFX_ChromakeyMarkers * FDisplayClusterConfigurationICVFX_ChromakeySettings::ImplGetChromakeyMarkers(const FDisplayClusterConfigurationICVFX_ChromakeyMarkers * InValue) const
```

[Разбор связанной реализации](symbols-0804.md#sym-803709)

Комментарий исходника

```
Checks the input parameter and returns it or nullptr if it cannot be used.
```

<a id="sym-803999"></a>

## FDisplayClusterConfigurationICVFX_GlobalChromakeySettings::FDisplayClusterConfigurationICVFX_GlobalChromakeySettings

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_ICVFX.h, строка 409 · function

```
FDisplayClusterConfigurationICVFX_GlobalChromakeySettings::FDisplayClusterConfigurationICVFX_GlobalChromakeySettings()
```

AST · строки 409–412

```
411 Инициализирует — : ChromakeyColor(0, 0.5f, 0)
412 Пустое тело функции.
```

<a id="sym-804000"></a>

## FDisplayClusterConfigurationICVFX_LightcardSettings::ShouldUseLightCard

Plugins/Runtime/nDisplay/Source/DisplayClusterConfiguration/Public/DisplayClusterConfigurationTypes_ICVFX.h, строка 456 · prototype

```
bool FDisplayClusterConfigurationICVFX_LightcardSettings::ShouldUseLightCard(const FDisplayClusterConfigurationICVFX_StageSettings & InStageSettings) const
```

[Разбор связанной реализации](symbols-0804.md#sym-803713)

Комментарий исходника

```
Returns true if the use of the LightCard is allowed
```

