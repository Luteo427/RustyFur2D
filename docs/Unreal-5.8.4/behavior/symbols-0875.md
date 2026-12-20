# Записи 874001–875000

[По модулям](README.md) · [Предыдущий том](symbols-0874.md) · [Следующий том](symbols-0876.md)

<a id="sym-874001"></a>

## FDMXPort::GetProtocol

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXPort.h, строка 83 · function

```
const IDMXProtocolPtr & FDMXPort::GetProtocol() const
```

Границы Ctags · строки 83–83

```
83 Возвращает Protocol
```

<a id="sym-874002"></a>

## FDMXPort::IsAutoCompleteDeviceAddressEnabled

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXPort.h, строка 85 · function

```
bool FDMXPort::IsAutoCompleteDeviceAddressEnabled() const
```

AST · строки 85–85

```
85 Возвращает bAutoCompleteDeviceAddressEnabled
```

<a id="sym-874003"></a>

## FDMXPort::GetAutoCompleteDeviceAddress

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXPort.h, строка 87 · function

```
const FString & FDMXPort::GetAutoCompleteDeviceAddress() const
```

Границы Ctags · строки 87–87

```
87 Возвращает AutoCompleteDeviceAddress
```

<a id="sym-874004"></a>

## FDMXPort::GetDeviceAddress

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXPort.h, строка 89 · function

```
const FString & FDMXPort::GetDeviceAddress() const
```

Границы Ctags · строки 89–89

```
89 Возвращает DeviceAddress
```

<a id="sym-874005"></a>

## FDMXPort::GetCommunicationType

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXPort.h, строка 91 · function

```
EDMXCommunicationType FDMXPort::GetCommunicationType() const
```

AST · строки 91–91

```
91 Возвращает CommunicationType
```

<a id="sym-874006"></a>

## FDMXPort::GetLocalUniverseStart

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXPort.h, строка 93 · function

```
int32 FDMXPort::GetLocalUniverseStart() const
```

AST · строки 93–93

```
93 Возвращает LocalUniverseStart
```

<a id="sym-874007"></a>

## FDMXPort::GetLocalUniverseEnd

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXPort.h, строка 95 · function

```
int32 FDMXPort::GetLocalUniverseEnd() const
```

AST · строки 95–95

```
95 Возвращает LocalUniverseStart + NumUniverses - 1
```

<a id="sym-874008"></a>

## FDMXPort::GetExternUniverseStart

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXPort.h, строка 97 · function

```
int32 FDMXPort::GetExternUniverseStart() const
```

AST · строки 97–97

```
97 Возвращает ExternUniverseStart
```

<a id="sym-874009"></a>

## FDMXPort::GetExternUniverseEnd

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXPort.h, строка 99 · function

```
int32 FDMXPort::GetExternUniverseEnd() const
```

AST · строки 99–99

```
99 Возвращает ExternUniverseStart + NumUniverses - 1
```

<a id="sym-874010"></a>

## FDMXPort::IsValidPortSlow

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXPort.h, строка 106 · prototype

```
bool FDMXPort::IsValidPortSlow() const
```

[Разбор связанной реализации](symbols-0874.md#sym-873657)

Комментарий исходника

```
Tests whether the port is valid
```

<a id="sym-874011"></a>

## DECLARE_MULTICAST_DELEGATE

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXPortManager.h, строка 16 · prototype

```
DECLARE_MULTICAST_DELEGATE(FDMXOnPortsChangedDelegate)
```

Явное объявление · строки 16–16

```
Объявляет многоадресный делегат. Аргументы объявления — (FDMXOnPortsChangedDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-874012"></a>

## FDMXPortManager::Get

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXPortManager.h, строка 70 · prototype

```
FDMXPortManager & FDMXPortManager::Get()
```

[Разбор связанной реализации](symbols-0874.md#sym-873659)

<a id="sym-874013"></a>

## FDMXPortManager::GetInputPorts

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXPortManager.h, строка 73 · function

```
const TArray<FDMXInputPortSharedRef> & FDMXPortManager::GetInputPorts() const
```

Границы Ctags · строки 73–73

```
73 Возвращает InputPorts
```

<a id="sym-874014"></a>

## FDMXPortManager::GetOutputPorts

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXPortManager.h, строка 76 · function

```
const TArray<FDMXOutputPortSharedRef> & FDMXPortManager::GetOutputPorts() const
```

Границы Ctags · строки 76–76

```
76 Возвращает OutputPorts
```

<a id="sym-874015"></a>

## FDMXPortManager::ClearBuffers

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXPortManager.h, строка 79 · prototype

```
void FDMXPortManager::ClearBuffers()
```

[Разбор связанной реализации](symbols-0874.md#sym-873660)

Комментарий исходника

```
Clears all buffered data of Input Ports, Output Ports and Raw Listeners. Note, this clears the data, it does not zero it out.
```

<a id="sym-874016"></a>

## FDMXPortManager::GetOnBuffersCleared

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXPortManager.h, строка 82 · function

```
FSimpleMulticastDelegate & FDMXPortManager::GetOnBuffersCleared()
```

Границы Ctags · строки 82–82

```
82 Возвращает OnBuffersClearedDelegate
```

<a id="sym-874017"></a>

## FDMXPortManager::GetInputPortFromConfigChecked

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXPortManager.h, строка 85 · prototype

```
FDMXInputPortSharedRef FDMXPortManager::GetInputPortFromConfigChecked(const FDMXInputPortConfig & InputPortConfig)
```

[Разбор связанной реализации](symbols-0874.md#sym-873661)

Комментарий исходника

```
Gets the input port that corresponds to the input port config. Checks the config is in the DMXProtocolSetting's InputPortConfigs array.
```

<a id="sym-874018"></a>

## FDMXPortManager::GetOutputPortFromConfigChecked

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXPortManager.h, строка 88 · prototype

```
FDMXOutputPortSharedRef FDMXPortManager::GetOutputPortFromConfigChecked(const FDMXOutputPortConfig & OutputPortConfig)
```

[Разбор связанной реализации](symbols-0874.md#sym-873662)

Комментарий исходника

```
Gets the output port that corresponds to the input port config. Checks the config is in the DMXProtocolSetting's OutputPortConfigs array.
```

<a id="sym-874019"></a>

## FDMXPortManager::FindPortByGuid

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXPortManager.h, строка 91 · prototype

```
FDMXPortSharedPtr FDMXPortManager::FindPortByGuid(const FGuid & PortGuid) const
```

[Разбор связанной реализации](symbols-0874.md#sym-873663)

Комментарий исходника

```
Returns the port matching the port guid. Returns nullptr if the port doesn't exist.
```

<a id="sym-874020"></a>

## FDMXPortManager::FindPortByGuidChecked

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXPortManager.h, строка 94 · prototype

```
FDMXPortSharedRef FDMXPortManager::FindPortByGuidChecked(const FGuid & PortGuid) const
```

[Разбор связанной реализации](symbols-0874.md#sym-873666)

Комментарий исходника

```
Returns the port matching the port guid, checked version.
```

<a id="sym-874021"></a>

## FDMXPortManager::FindInputPortByGuid

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXPortManager.h, строка 97 · prototype

```
FDMXInputPortSharedPtr FDMXPortManager::FindInputPortByGuid(const FGuid & PortGuid) const
```

[Разбор связанной реализации](symbols-0874.md#sym-873669)

Комментарий исходника

```
Returns the input port matching the port guid. Returns nullptr if the port doesn't exist.
```

<a id="sym-874022"></a>

## FDMXPortManager::FindInputPortByGuidChecked

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXPortManager.h, строка 100 · prototype

```
FDMXInputPortSharedRef FDMXPortManager::FindInputPortByGuidChecked(const FGuid & PortGuid) const
```

[Разбор связанной реализации](symbols-0874.md#sym-873671)

Комментарий исходника

```
Returns the input port matching the port guid, checkedversion.
```

<a id="sym-874023"></a>

## FDMXPortManager::FindOutputPortByGuid

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXPortManager.h, строка 103 · prototype

```
FDMXOutputPortSharedPtr FDMXPortManager::FindOutputPortByGuid(const FGuid & PortGuid) const
```

[Разбор связанной реализации](symbols-0874.md#sym-873673)

Комментарий исходника

```
Returns the output port matching the port guid. Returns nullptr if the port doesn't exist.
```

<a id="sym-874024"></a>

## FDMXPortManager::FindOutputPortByGuidChecked

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXPortManager.h, строка 106 · prototype

```
FDMXOutputPortSharedRef FDMXPortManager::FindOutputPortByGuidChecked(const FGuid & PortGuid) const
```

[Разбор связанной реализации](symbols-0874.md#sym-873675)

Комментарий исходника

```
Returns the output port matching the port guid, checked version.
```

<a id="sym-874025"></a>

## FDMXPortManager::UpdateFromProtocolSettings

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXPortManager.h, строка 112 · prototype

```
void FDMXPortManager::UpdateFromProtocolSettings(bool bForceUpdateRegistrationWithProtocol=false)
```

[Разбор связанной реализации](symbols-0874.md#sym-873677)

Комментарий исходника

```
Updates ports from protocol settings. Useful when project settings were modified in some way. 
If optional bForceUpdateRegistrationWithProtocol is set to true, ports will reregister with the protocol.
```

<a id="sym-874026"></a>

## FDMXPortManager::SuspendProtocols

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXPortManager.h, строка 120 · prototype

```
void FDMXPortManager::SuspendProtocols()
```

[Разбор связанной реализации](symbols-0874.md#sym-873680)

Комментарий исходника

```
Thread-safe: Suspends the protocols irrevocably, and with it all sending and receiving of DMX via the protocols. 
Useful when UE4 self wants to inject data into ports, rather than communicating with the outside world, e.g. for nDisplay replication.

Note: When protocols are suspended, changes to project settings are no longer reflected and UpdateFromProtocolSettings has no effect.
```

<a id="sym-874027"></a>

## FDMXPortManager::AreProtocolsSuspended

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXPortManager.h, строка 123 · function

```
bool FDMXPortManager::AreProtocolsSuspended()
```

AST · строки 123–123

```
123 Возвращает bProtocolsSuspended
```

<a id="sym-874028"></a>

## FDMXPortManager::GetOrCreateInputPortFromConfig

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXPortManager.h, строка 127 · prototype

```
FDMXInputPortSharedRef FDMXPortManager::GetOrCreateInputPortFromConfig(FDMXInputPortConfig & InputPortConfig)
```

[Разбор связанной реализации](symbols-0874.md#sym-873681)

Комментарий исходника

```
Gets the input port that corresponds to the input port config or creates a new one. Note, the config needs be in the DMXProtocolSetting input ports array.
```

<a id="sym-874029"></a>

## FDMXPortManager::RemoveInputPortChecked

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXPortManager.h, строка 130 · prototype

```
void FDMXPortManager::RemoveInputPortChecked(const FGuid & PortGuid)
```

[Разбор связанной реализации](symbols-0874.md#sym-873682)

Комментарий исходника

```
Removes the input port. Checks that it exists.
```

<a id="sym-874030"></a>

## FDMXPortManager::GetOrCreateOutputPortFromConfig

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXPortManager.h, строка 133 · prototype

```
FDMXOutputPortSharedRef FDMXPortManager::GetOrCreateOutputPortFromConfig(FDMXOutputPortConfig & OutputPortConfig)
```

[Разбор связанной реализации](symbols-0874.md#sym-873683)

Комментарий исходника

```
Gets the output port that corresponds to the input port config or creates a new one. Note, the config needs be in the DMXProtocolSetting input ports array.
```

<a id="sym-874031"></a>

## FDMXPortManager::RemoveOutputPortChecked

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXPortManager.h, строка 136 · prototype

```
void FDMXPortManager::RemoveOutputPortChecked(const FGuid & PortGuid)
```

[Разбор связанной реализации](symbols-0874.md#sym-873684)

Комментарий исходника

```
Removes the output port. Checks that it exists.
```

<a id="sym-874032"></a>

## FDMXPortManager::FDMXPortManager

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXPortManager.h, строка 159 · prototype

```
FDMXPortManager::FDMXPortManager()
```

Явное объявление · строки 159–159

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-874033"></a>

## FDMXPortManager::~FDMXPortManager

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXPortManager.h, строка 160 · prototype

```
FDMXPortManager::~FDMXPortManager()
```

[Разбор связанной реализации](symbols-0874.md#sym-873658)

<a id="sym-874034"></a>

## FDMXPortManager::FDMXPortManager

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXPortManager.h, строка 163 · prototype

```
FDMXPortManager::FDMXPortManager(FDMXPortManager const &)
```

Явное объявление · строки 163–163

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-874035"></a>

## FDMXPortManager::operator =

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXPortManager.h, строка 164 · prototype

```
void FDMXPortManager::operator =(FDMXPortManager const & x)
```

Явное объявление · строки 164–164

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-874036"></a>

## FDMXPortManager::StartupManager

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXPortManager.h, строка 171 · prototype

```
void FDMXPortManager::StartupManager()
```

[Разбор связанной реализации](symbols-0874.md#sym-873685)

Комментарий исходника

```
Initializes the manager
```

<a id="sym-874037"></a>

## FDMXPortManager::ShutdownManager

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXPortManager.h, строка 174 · prototype

```
void FDMXPortManager::ShutdownManager()
```

[Разбор связанной реализации](symbols-0874.md#sym-873686)

Комментарий исходника

```
Destroys the manager.
```

<a id="sym-874038"></a>

## FDMXRawListener::FDMXRawListener

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXRawListener.h, строка 31 · prototype

```
FDMXRawListener::FDMXRawListener()
```

Явное объявление · строки 31–31

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-874039"></a>

## FDMXRawListener::FDMXRawListener

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXRawListener.h, строка 34 · prototype

```
FDMXRawListener::FDMXRawListener(TSharedRef<FDMXPort,ESPMode::ThreadSafe> InOwnerPort)
```

[Разбор связанной реализации](symbols-0874.md#sym-873687)

Комментарий исходника

```
Constructor
```

<a id="sym-874040"></a>

## FDMXRawListener::~FDMXRawListener

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXRawListener.h, строка 37 · prototype

```
FDMXRawListener::~FDMXRawListener()
```

[Разбор связанной реализации](symbols-0874.md#sym-873688)

Комментарий исходника

```
Destructor
```

<a id="sym-874041"></a>

## FDMXRawListener::Start

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXRawListener.h, строка 40 · prototype

```
void FDMXRawListener::Start()
```

[Разбор связанной реализации](symbols-0874.md#sym-873689)

Комментарий исходника

```
Starts receiving the Input
```

<a id="sym-874042"></a>

## FDMXRawListener::Stop

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXRawListener.h, строка 43 · prototype

```
void FDMXRawListener::Stop()
```

[Разбор связанной реализации](symbols-0874.md#sym-873690)

Комментарий исходника

```
Stops receiving the Input
```

<a id="sym-874043"></a>

## FDMXRawListener::EnqueueSignal

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXRawListener.h, строка 51 · prototype

```
void FDMXRawListener::EnqueueSignal(void * Producer,const FDMXSignalSharedRef & Signal)
```

[Разбор связанной реализации](symbols-0874.md#sym-873691)

Комментарий исходника

```
Thread safe single producer. Enqueues a signal. Should not be called besides from the owner port.

@Param Producer				The producer object, tested in debug builds to be the owner port.
@Param Signal				The signal to enqueue
```

<a id="sym-874044"></a>

## FDMXRawListener::DequeueSignal

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXRawListener.h, строка 62 · prototype

```
bool FDMXRawListener::DequeueSignal(void * Consumer,FDMXSignalSharedPtr & OutSignal,int32 & OutLocalUniverseID)
```

[Разбор связанной реализации](symbols-0874.md#sym-873692)

Комментарий исходника

```
Thread safe single consumer. Tries to dequeues a signal from the raw listener. 

@param Consumer				The consumer object, tested to be the same single consumer in debug builds.
@param OutSignal				The dequeued signal. If the function returns true, the outsignal is a valid shared pointer.
@param OutLocalUniverseID	The local universe of the signal.

@return						True if a signal was dequeued.
```

<a id="sym-874045"></a>

## FDMXRawListener::ClearBuffer

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXRawListener.h, строка 65 · prototype

```
void FDMXRawListener::ClearBuffer()
```

[Разбор связанной реализации](symbols-0874.md#sym-873693)

Комментарий исходника

```
Thread-safe. Clears the raw buffer
```

<a id="sym-874046"></a>

## FDMXRawListener::OnPortUpdated

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/IO/DMXRawListener.h, строка 69 · prototype

```
void FDMXRawListener::OnPortUpdated()
```

[Разбор связанной реализации](symbols-0874.md#sym-873695)

Комментарий исходника

```
Called when the port changed
```

<a id="sym-874047"></a>

## IDMXProtocol::IsEnabled

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/Interfaces/IDMXProtocol.h, строка 67 · prototype

```
bool IDMXProtocol::IsEnabled() const
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-874048"></a>

## IDMXProtocol::GetProtocolName

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/Interfaces/IDMXProtocol.h, строка 73 · prototype

```
const FName & IDMXProtocol::GetProtocolName() const
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-874049"></a>

## IDMXProtocol::GetMinUniverseID

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/Interfaces/IDMXProtocol.h, строка 79 · prototype

```
int32 IDMXProtocol::GetMinUniverseID() const
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-874050"></a>

## IDMXProtocol::GetMaxUniverseID

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/Interfaces/IDMXProtocol.h, строка 85 · prototype

```
int32 IDMXProtocol::GetMaxUniverseID() const
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-874051"></a>

## IDMXProtocol::IsValidUniverseID

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/Interfaces/IDMXProtocol.h, строка 88 · prototype

```
bool IDMXProtocol::IsValidUniverseID(int32 UniverseID) const
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-874052"></a>

## IDMXProtocol::MakeValidUniverseID

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/Interfaces/IDMXProtocol.h, строка 91 · prototype

```
int32 IDMXProtocol::MakeValidUniverseID(int32 DesiredUniverseID) const
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-874053"></a>

## IDMXProtocol::GetInputPortCommunicationTypes

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/Interfaces/IDMXProtocol.h, строка 100 · prototype

```
const TArray<EDMXCommunicationType> IDMXProtocol::GetInputPortCommunicationTypes() const
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-874054"></a>

## IDMXProtocol::GetOutputPortCommunicationTypes

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/Interfaces/IDMXProtocol.h, строка 109 · prototype

```
const TArray<EDMXCommunicationType> IDMXProtocol::GetOutputPortCommunicationTypes() const
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-874055"></a>

## IDMXProtocol::SupportsPrioritySettings

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/Interfaces/IDMXProtocol.h, строка 117 · prototype

```
bool IDMXProtocol::SupportsPrioritySettings() const
```

Явное объявление · строки 117–117

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-874056"></a>

## IDMXProtocol::RegisterInputPort

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/Interfaces/IDMXProtocol.h, строка 126 · prototype

```
bool IDMXProtocol::RegisterInputPort(const FDMXInputPortSharedRef & InputPort)
```

Явное объявление · строки 126–126

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-874057"></a>

## IDMXProtocol::UnregisterInputPort

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/Interfaces/IDMXProtocol.h, строка 133 · prototype

```
void IDMXProtocol::UnregisterInputPort(const FDMXInputPortSharedRef & InputPort)
```

Явное объявление · строки 133–133

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-874058"></a>

## IDMXProtocol::RegisterOutputPort

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/Interfaces/IDMXProtocol.h, строка 143 · prototype

```
TArray<TSharedPtr<IDMXSender>> IDMXProtocol::RegisterOutputPort(const FDMXOutputPortSharedRef & OutputPort)
```

Явное объявление · строки 143–143

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-874059"></a>

## IDMXProtocol::UnregisterOutputPort

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/Interfaces/IDMXProtocol.h, строка 150 · prototype

```
void IDMXProtocol::UnregisterOutputPort(const FDMXOutputPortSharedRef & OutputPort)
```

Явное объявление · строки 150–150

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-874060"></a>

## IDMXProtocol::IsCausingLoopback

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/Interfaces/IDMXProtocol.h, строка 161 · prototype

```
bool IDMXProtocol::IsCausingLoopback(EDMXCommunicationType InCommunicationType)
```

Явное объявление · строки 161–161

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-874061"></a>

## IDMXProtocol::GetProtocolFactories

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/Interfaces/IDMXProtocol.h, строка 167 · function

```
const TMap<FName,IDMXProtocolFactory * > & IDMXProtocol::GetProtocolFactories()
```

Границы Ctags · строки 167–172

```
169 Объявляет — static const FName DMXProtocolModuleName = TEXT("DMXProtocol");
170 Объявляет — FDMXProtocolModule& DMXProtocolModule = FModuleManager::GetModuleChecked<FDMXProtocolModule>(DMXProtocolModuleName);
171 Возвращает DMXProtocolModule.GetProtocolFactories()
```

<a id="sym-874062"></a>

## IDMXProtocol::GetProtocols

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/Interfaces/IDMXProtocol.h, строка 174 · function

```
const TMap<FName,IDMXProtocolPtr> & IDMXProtocol::GetProtocols()
```

Границы Ctags · строки 174–179

```
176 Объявляет — static const FName DMXProtocolModuleName = TEXT("DMXProtocol");
177 Объявляет — FDMXProtocolModule& DMXProtocolModule = FModuleManager::GetModuleChecked<FDMXProtocolModule>(DMXProtocolModuleName);
178 Возвращает DMXProtocolModule.GetProtocols()
```

<a id="sym-874063"></a>

## IDMXProtocol::GetProtocolNames

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/Interfaces/IDMXProtocol.h, строка 181 · function

```
const TArray<FName> & IDMXProtocol::GetProtocolNames()
```

Границы Ctags · строки 181–187

```
183 Объявляет — const TMap<FName, IDMXProtocolFactory*>& Protocols = GetProtocolFactories();
184 Объявляет — static TArray<FName> ProtocolNames;
185 Вызывает Protocols.GenerateKeyArray(ProtocolNames)
186 Возвращает ProtocolNames
```

<a id="sym-874064"></a>

## IDMXProtocol::GetFirstProtocolName

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/Interfaces/IDMXProtocol.h, строка 189 · function

```
FName IDMXProtocol::GetFirstProtocolName()
```

AST · строки 189–199

```
191 Объявляет — const TMap<FName, IDMXProtocolFactory*>& ProtocolFactories = IDMXProtocol::GetProtocolFactories();
193 Перебор — for (const auto& Itt : ProtocolFactories)
195   Возвращает Itt.Key
198 Возвращает FName()
```

<a id="sym-874065"></a>

## IDMXProtocol::Get

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/Interfaces/IDMXProtocol.h, строка 206 · function

```
IDMXProtocolPtr IDMXProtocol::Get(const FName & ProtocolName=NAME_None)
```

AST · строки 206–211

```
208 Объявляет — static const FName DMXProtocolModuleName = TEXT("DMXProtocol");
209 Объявляет — FDMXProtocolModule& DMXProtocolModule = FModuleManager::GetModuleChecked<FDMXProtocolModule>(DMXProtocolModuleName);
210 Возвращает DMXProtocolModule.GetProtocol(ProtocolName)
```

<a id="sym-874066"></a>

## IDMXProtocolBase::~IDMXProtocolBase

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/Interfaces/IDMXProtocolBase.h, строка 11 · function

```
IDMXProtocolBase::~IDMXProtocolBase()
```

AST · строки 11–11

```
11 Пустое тело функции.
```

<a id="sym-874067"></a>

## IDMXProtocolBase::Init

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/Interfaces/IDMXProtocolBase.h, строка 13 · prototype

```
bool IDMXProtocolBase::Init()
```

Явное объявление · строки 13–13

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-874068"></a>

## IDMXProtocolBase::Shutdown

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/Interfaces/IDMXProtocolBase.h, строка 15 · prototype

```
bool IDMXProtocolBase::Shutdown()
```

Явное объявление · строки 15–15

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-874069"></a>

## IDMXProtocolBase::Tick

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/Interfaces/IDMXProtocolBase.h, строка 17 · prototype

```
bool IDMXProtocolBase::Tick(float DeltaTime)
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-874070"></a>

## IDMXProtocolFactory::~IDMXProtocolFactory

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/Interfaces/IDMXProtocolFactory.h, строка 10 · function

```
IDMXProtocolFactory::~IDMXProtocolFactory()
```

AST · строки 10–10

```
10 Пустое тело функции.
```

<a id="sym-874071"></a>

## IDMXProtocolFactory::CreateProtocol

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/Interfaces/IDMXProtocolFactory.h, строка 16 · prototype

```
IDMXProtocolPtr IDMXProtocolFactory::CreateProtocol(const FName & ProtocolName)
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-874072"></a>

## IDMXProtocolPacket::~IDMXProtocolPacket

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/Interfaces/IDMXProtocolPacket.h, строка 11 · function

```
IDMXProtocolPacket::~IDMXProtocolPacket()
```

AST · строки 11–11

```
11 Пустое тело функции.
```

<a id="sym-874073"></a>

## IDMXProtocolPacket::Pack

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/Interfaces/IDMXProtocolPacket.h, строка 13 · function

```
TSharedPtr<FBufferArchive> IDMXProtocolPacket::Pack(const uint16 PropertiesNum)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 13–13

```
13 Возвращает nullptr
```

<a id="sym-874074"></a>

## IDMXSender::~IDMXSender

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/Interfaces/IDMXSender.h, строка 16 · function

```
IDMXSender::~IDMXSender()
```

AST · строки 16–17

```
17 Пустое тело функции.
```

<a id="sym-874075"></a>

## IDMXSender::SendDMXSignal

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/Interfaces/IDMXSender.h, строка 20 · prototype

```
void IDMXSender::SendDMXSignal(const FDMXSignalSharedRef & DMXSignal)
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-874076"></a>

## IDMXSender::ClearBuffer

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocol/Public/Interfaces/IDMXSender.h, строка 24 · function

```
void IDMXSender::ClearBuffer()
```

Границы Ctags · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-874077"></a>

## FDMXProtocolArtNet::FDMXProtocolArtNet

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNet.cpp, строка 26 · function

```
FDMXProtocolArtNet::FDMXProtocolArtNet(const FName & InProtocolName)
```

AST · строки 26–28

```
27 Инициализирует — : ProtocolName(InProtocolName)
28 Пустое тело функции.
```

<a id="sym-874078"></a>

## FDMXProtocolArtNet::Init

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNet.cpp, строка 30 · function

```
bool FDMXProtocolArtNet::Init()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 30–33

```
32 Возвращает true
```

<a id="sym-874079"></a>

## FDMXProtocolArtNet::Shutdown

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNet.cpp, строка 35 · function

```
bool FDMXProtocolArtNet::Shutdown()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 35–38

```
37 Возвращает true
```

<a id="sym-874080"></a>

## FDMXProtocolArtNet::Tick

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNet.cpp, строка 40 · function

```
bool FDMXProtocolArtNet::Tick(float DeltaTime)
```

AST · строки 40–44

```
42 Вызывает checkNoEntry()
43 Возвращает true
```

<a id="sym-874081"></a>

## FDMXProtocolArtNet::IsEnabled

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNet.cpp, строка 46 · function

```
bool FDMXProtocolArtNet::IsEnabled() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 46–49

```
48 Возвращает true
```

<a id="sym-874082"></a>

## FDMXProtocolArtNet::GetProtocolName

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNet.cpp, строка 51 · function

```
const FName & FDMXProtocolArtNet::GetProtocolName() const
```

Границы Ctags · строки 51–54

```
53 Возвращает ProtocolName
```

<a id="sym-874083"></a>

## FDMXProtocolArtNet::GetMinUniverseID

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNet.cpp, строка 56 · function

```
int32 FDMXProtocolArtNet::GetMinUniverseID() const
```

AST · строки 56–59

```
58 Возвращает 0
```

<a id="sym-874084"></a>

## FDMXProtocolArtNet::GetMaxUniverseID

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNet.cpp, строка 61 · function

```
int32 FDMXProtocolArtNet::GetMaxUniverseID() const
```

AST · строки 61–64

```
63 Возвращает ARTNET_MAX_UNIVERSE
```

<a id="sym-874085"></a>

## FDMXProtocolArtNet::IsValidUniverseID

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNet.cpp, строка 66 · function

```
bool FDMXProtocolArtNet::IsValidUniverseID(int32 UniverseID) const
```

AST · строки 66–71

```
68 Возвращает UniverseID >= ARTNET_MIN_UNIVERSE && UniverseID <= ARTNET_MAX_UNIVERSE
```

<a id="sym-874086"></a>

## FDMXProtocolArtNet::MakeValidUniverseID

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNet.cpp, строка 73 · function

```
int32 FDMXProtocolArtNet::MakeValidUniverseID(int32 DesiredUniverseID) const
```

AST · строки 73–76

```
75 Возвращает FMath::Clamp(DesiredUniverseID, static_cast<int32>(ARTNET_MIN_UNIVERSE), static_cast<int32>(ARTNET_MAX_UNIVERSE))
```

<a id="sym-874087"></a>

## FDMXProtocolArtNet::SupportsPrioritySettings

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNet.cpp, строка 78 · function

```
bool FDMXProtocolArtNet::SupportsPrioritySettings() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 78–81

```
80 Возвращает false
```

<a id="sym-874088"></a>

## FDMXProtocolArtNet::GetInputPortCommunicationTypes

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNet.cpp, строка 83 · function

```
const TArray<EDMXCommunicationType> FDMXProtocolArtNet::GetInputPortCommunicationTypes() const
```

AST · строки 83–86

```
85 Возвращает InputPortCommunicationTypes
```

<a id="sym-874089"></a>

## FDMXProtocolArtNet::GetOutputPortCommunicationTypes

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNet.cpp, строка 88 · function

```
const TArray<EDMXCommunicationType> FDMXProtocolArtNet::GetOutputPortCommunicationTypes() const
```

AST · строки 88–91

```
90 Возвращает OutputPortCommunicationTypes
```

<a id="sym-874090"></a>

## FDMXProtocolArtNet::RegisterInputPort

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNet.cpp, строка 93 · function

```
bool FDMXProtocolArtNet::RegisterInputPort(const FDMXInputPortSharedRef & InputPort)
```

AST · строки 93–121

```
95 Вызывает check(!InputPort->IsRegistered())
96 Вызывает check(!CachedInputPorts.Contains(InputPort))
98 Объявляет — const FString& NetworkInterfaceAddress = InputPort->GetDeviceAddress();
99 Объявляет — const EDMXCommunicationType CommunicationType = InputPort->GetCommunicationType();
102 Объявляет — TSharedPtr<FDMXProtocolArtNetReceiver> Receiver = FindExistingReceiver(NetworkInterfaceAddress, CommunicationType);
103 Если (!Receiver.IsValid())
105   Записывает в Receiver значение FDMXProtocolArtNetReceiver::TryCreate(SharedThis(this), NetworkInterfaceAddress)
108 Если (!Receiver.IsValid())
110   Вызывает UE_LOGF(LogDMXProtocol, Warning, "Could not create Art-Net receiver for input port %ls", *InputPort->GetPortName())
112   Возвращает false
115 Вызывает Receivers.Add(Receiver)
117 Вызывает Receiver->AssignInputPort(InputPort)
118 Вызывает CachedInputPorts.Add(InputPort)
120 Возвращает true
```

<a id="sym-874091"></a>

## FDMXProtocolArtNet::UnregisterInputPort

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNet.cpp, строка 123 · function

```
void FDMXProtocolArtNet::UnregisterInputPort(const FDMXInputPortSharedRef & InputPort)
```

AST · строки 123–140

```
125 Вызывает check(CachedInputPorts.Contains(InputPort))
126 Вызывает CachedInputPorts.Remove(InputPort)
128 Перебор — for (const TSharedPtr<FDMXProtocolArtNetReceiver>& Receiver : TSet<TSharedPtr<FDMXProtocolArtNetReceiver>>(Receivers))
130   Если (Receiver->ContainsInputPort(InputPort))
132     Вызывает Receiver->UnassignInputPort(InputPort)
134     Если (Receiver->GetNumAssignedInputPorts() == 0)
136       Вызывает Receivers.Remove(Receiver)
```

<a id="sym-874092"></a>

## FDMXProtocolArtNet::RegisterOutputPort

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNet.cpp, строка 142 · function

```
TArray<TSharedPtr<IDMXSender>> FDMXProtocolArtNet::RegisterOutputPort(const FDMXOutputPortSharedRef & OutputPort)
```

AST · строки 142–203

```
144 Вызывает check(!OutputPort->IsRegistered())
145 Вызывает check(!CachedOutputPorts.Contains(OutputPort))
147 Объявляет — const FString& NetworkInterfaceAddress = OutputPort->GetDeviceAddress();
148 Объявляет — const EDMXCommunicationType CommunicationType = OutputPort->GetCommunicationType();
151 Объявляет — TArray<TSharedPtr<IDMXSender>> NewSenders;
152 Если (CommunicationType == EDMXCommunicationType::Broadcast)
154   Объявляет — TSharedPtr<FDMXProtocolArtNetSender> NewSender = FindExistingBroadcastSender(NetworkInterfaceAddress);
155   Если (!NewSender.IsValid())
157     Записывает в NewSender значение FDMXProtocolArtNetSender::TryCreateBroadcastSender(SharedThis(this), NetworkInterfaceAddress)
160   Если (NewSender.IsValid())
162     Вызывает NewSender->AssignOutputPort(OutputPort)
163     Вызывает NewSenders.Add(NewSender)
166 Иначе
166   Если (CommunicationType == EDMXCommunicationType::Unicast)
168     Перебор — for (const FString& UnicastAddress : OutputPort->GetDestinationAddresses())
170       Объявляет — TSharedPtr<FDMXProtocolArtNetSender> NewSender = FindExistingUnicastSender(NetworkInterfaceAddress, UnicastAddress);
171       Если (!NewSender.IsValid())
173         Записывает в NewSender значение FDMXProtocolArtNetSender::TryCreateUnicastSender(SharedThis(this), NetworkInterfaceAddress, UnicastAddress)
176       Если (NewSender.IsValid())
178         Вызывает NewSender->AssignOutputPort(OutputPort)
179         Вызывает NewSenders.Add(NewSender)
183   Иначе
185     Вызывает UE_LOGF(LogDMXProtocol, Error, "Cannot create DMX Protocol Art-Net Sender. The communication type specified is not supported.")
188 Если (NewSenders.Num() > 0)
190   Вызывает CachedOutputPorts.Add(OutputPort)
192 Иначе
194   Вызывает UE_LOGF(LogDMXProtocol, Warning, "Could not create Art-Net sender for output port %ls", *OutputPort->GetPortName())
197 Перебор — for (const TSharedPtr<IDMXSender>& Sender : NewSenders)
199   Вызывает Senders.Add(StaticCastSharedPtr<FDMXProtocolArtNetSender>(Sender))
202 Возвращает NewSenders
```

<a id="sym-874093"></a>

## FDMXProtocolArtNet::UnregisterOutputPort

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNet.cpp, строка 205 · function

```
void FDMXProtocolArtNet::UnregisterOutputPort(const FDMXOutputPortSharedRef & OutputPort)
```

AST · строки 205–222

```
207 Вызывает check(CachedOutputPorts.Contains(OutputPort))
208 Вызывает CachedOutputPorts.Remove(OutputPort)
210 Перебор — for (const TSharedPtr<FDMXProtocolArtNetSender>& Sender : TSet<TSharedPtr<FDMXProtocolArtNetSender>>(Senders))
212   Если (Sender->ContainsOutputPort(OutputPort))
214     Вызывает Sender->UnassignOutputPort(OutputPort)
216     Если (Sender->GetNumAssignedOutputPorts() == 0)
218       Вызывает Senders.Remove(Sender)
```

<a id="sym-874094"></a>

## FDMXProtocolArtNet::IsCausingLoopback

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNet.cpp, строка 224 · function

```
bool FDMXProtocolArtNet::IsCausingLoopback(EDMXCommunicationType InCommunicationType)
```

Результат определяет оператор == для левого операнда InCommunicationType и правого операнда EDMXCommunicationType::Broadcast.

AST · строки 224–227

```
226 Возвращает InCommunicationType == EDMXCommunicationType::Broadcast
```

<a id="sym-874095"></a>

## FDMXProtocolArtNet::FindExistingBroadcastSender

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNet.cpp, строка 229 · function

```
TSharedPtr<FDMXProtocolArtNetSender> FDMXProtocolArtNet::FindExistingBroadcastSender(const FString & NetworkInterfaceAddress) const
```

AST · строки 229–248

```
232 Объявляет — ISocketSubsystem* SocketSubsystem = ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM);
234 Объявляет — TSharedRef<FInternetAddr> InternetAddr = SocketSubsystem->CreateInternetAddr();
235 Вызывает InternetAddr->SetBroadcastAddress()
237 Объявляет — FString BroadcastAddress = InternetAddr->ToString(false);
239 Перебор — for (const TSharedPtr<FDMXProtocolArtNetSender>& Sender : Senders)
241   Если (Sender->EqualsEndpoint(NetworkInterfaceAddress, BroadcastAddress))
243     Возвращает Sender
247 Возвращает nullptr
```

<a id="sym-874096"></a>

## FDMXProtocolArtNet::FindExistingUnicastSender

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNet.cpp, строка 250 · function

```
TSharedPtr<FDMXProtocolArtNetSender> FDMXProtocolArtNet::FindExistingUnicastSender(const FString & NetworkInterfaceAddress,const FString & DestinationAddress) const
```

AST · строки 250–261

```
252 Перебор — for (const TSharedPtr<FDMXProtocolArtNetSender>& Sender : Senders)
254   Если (Sender->EqualsEndpoint(NetworkInterfaceAddress, DestinationAddress))
256     Возвращает Sender
260 Возвращает nullptr
```

<a id="sym-874097"></a>

## FDMXProtocolArtNet::FindExistingReceiver

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNet.cpp, строка 263 · function

```
TSharedPtr<FDMXProtocolArtNetReceiver> FDMXProtocolArtNet::FindExistingReceiver(const FString & IPAddress,EDMXCommunicationType CommunicationType) const
```

AST · строки 263–274

```
265 Перебор — for (const TSharedPtr<FDMXProtocolArtNetReceiver>& Receiver : Receivers)
267   Если (Receiver->EqualsEndpoint(IPAddress))
269     Возвращает Receiver
273 Возвращает nullptr
```

<a id="sym-874098"></a>

## FDMXProtocolArtNet::FDMXProtocolArtNet

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNet.h, строка 20 · prototype

```
FDMXProtocolArtNet::FDMXProtocolArtNet(const FName & InProtocolName)
```

[Разбор связанной реализации](symbols-0875.md#sym-874077)

<a id="sym-874099"></a>

## FDMXProtocolArtNet::Init

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNet.h, строка 23 · prototype

```
bool FDMXProtocolArtNet::Init()
```

[Разбор связанной реализации](symbols-0875.md#sym-874078)

Комментарий исходника

```
~ Begin IDMXProtocolBase implementation
```

<a id="sym-874100"></a>

## FDMXProtocolArtNet::Shutdown

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNet.h, строка 24 · prototype

```
bool FDMXProtocolArtNet::Shutdown()
```

[Разбор связанной реализации](symbols-0875.md#sym-874079)

<a id="sym-874101"></a>

## FDMXProtocolArtNet::Tick

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNet.h, строка 25 · prototype

```
bool FDMXProtocolArtNet::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0875.md#sym-874080)

<a id="sym-874102"></a>

## FDMXProtocolArtNet::IsEnabled

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNet.h, строка 30 · prototype

```
bool FDMXProtocolArtNet::IsEnabled() const
```

[Разбор связанной реализации](symbols-0875.md#sym-874081)

Комментарий исходника

```
~Begin IDMXProtocol implementation
```

<a id="sym-874103"></a>

## FDMXProtocolArtNet::GetProtocolName

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNet.h, строка 31 · prototype

```
const FName & FDMXProtocolArtNet::GetProtocolName() const
```

[Разбор связанной реализации](symbols-0875.md#sym-874082)

<a id="sym-874104"></a>

## FDMXProtocolArtNet::GetInputPortCommunicationTypes

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNet.h, строка 32 · prototype

```
const TArray<EDMXCommunicationType> FDMXProtocolArtNet::GetInputPortCommunicationTypes() const
```

[Разбор связанной реализации](symbols-0875.md#sym-874088)

<a id="sym-874105"></a>

## FDMXProtocolArtNet::GetOutputPortCommunicationTypes

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNet.h, строка 33 · prototype

```
const TArray<EDMXCommunicationType> FDMXProtocolArtNet::GetOutputPortCommunicationTypes() const
```

[Разбор связанной реализации](symbols-0875.md#sym-874089)

<a id="sym-874106"></a>

## FDMXProtocolArtNet::GetMinUniverseID

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNet.h, строка 34 · prototype

```
int32 FDMXProtocolArtNet::GetMinUniverseID() const
```

[Разбор связанной реализации](symbols-0875.md#sym-874083)

<a id="sym-874107"></a>

## FDMXProtocolArtNet::GetMaxUniverseID

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNet.h, строка 35 · prototype

```
int32 FDMXProtocolArtNet::GetMaxUniverseID() const
```

[Разбор связанной реализации](symbols-0875.md#sym-874084)

<a id="sym-874108"></a>

## FDMXProtocolArtNet::IsValidUniverseID

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNet.h, строка 36 · prototype

```
bool FDMXProtocolArtNet::IsValidUniverseID(int32 UniverseID) const
```

[Разбор связанной реализации](symbols-0875.md#sym-874085)

<a id="sym-874109"></a>

## FDMXProtocolArtNet::MakeValidUniverseID

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNet.h, строка 37 · prototype

```
int32 FDMXProtocolArtNet::MakeValidUniverseID(int32 DesiredUniverseID) const
```

[Разбор связанной реализации](symbols-0875.md#sym-874086)

<a id="sym-874110"></a>

## FDMXProtocolArtNet::SupportsPrioritySettings

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNet.h, строка 38 · prototype

```
bool FDMXProtocolArtNet::SupportsPrioritySettings() const
```

[Разбор связанной реализации](symbols-0875.md#sym-874087)

<a id="sym-874111"></a>

## FDMXProtocolArtNet::RegisterInputPort

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNet.h, строка 39 · prototype

```
bool FDMXProtocolArtNet::RegisterInputPort(const FDMXInputPortSharedRef & InputPort)
```

[Разбор связанной реализации](symbols-0875.md#sym-874090)

<a id="sym-874112"></a>

## FDMXProtocolArtNet::UnregisterInputPort

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNet.h, строка 40 · prototype

```
void FDMXProtocolArtNet::UnregisterInputPort(const FDMXInputPortSharedRef & InputPort)
```

[Разбор связанной реализации](symbols-0875.md#sym-874091)

<a id="sym-874113"></a>

## FDMXProtocolArtNet::RegisterOutputPort

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNet.h, строка 41 · prototype

```
TArray<TSharedPtr<IDMXSender>> FDMXProtocolArtNet::RegisterOutputPort(const FDMXOutputPortSharedRef & OutputPort)
```

[Разбор связанной реализации](symbols-0875.md#sym-874092)

<a id="sym-874114"></a>

## FDMXProtocolArtNet::UnregisterOutputPort

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNet.h, строка 42 · prototype

```
void FDMXProtocolArtNet::UnregisterOutputPort(const FDMXOutputPortSharedRef & OutputPort)
```

[Разбор связанной реализации](symbols-0875.md#sym-874093)

<a id="sym-874115"></a>

## FDMXProtocolArtNet::IsCausingLoopback

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNet.h, строка 43 · prototype

```
bool FDMXProtocolArtNet::IsCausingLoopback(EDMXCommunicationType InCommunicationType)
```

[Разбор связанной реализации](symbols-0875.md#sym-874094)

<a id="sym-874116"></a>

## FDMXProtocolArtNet::FindExistingBroadcastSender

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNet.h, строка 54 · prototype

```
TSharedPtr<FDMXProtocolArtNetSender> FDMXProtocolArtNet::FindExistingBroadcastSender(const FString & NetworkInterfaceAddress) const
```

[Разбор связанной реализации](symbols-0875.md#sym-874095)

Комментарий исходника

```
Returns the sender for specified endpoint or nullptr if none exists
```

<a id="sym-874117"></a>

## FDMXProtocolArtNet::FindExistingUnicastSender

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNet.h, строка 57 · prototype

```
TSharedPtr<FDMXProtocolArtNetSender> FDMXProtocolArtNet::FindExistingUnicastSender(const FString & NetworkInterfaceAddress,const FString & DestinationAddress) const
```

[Разбор связанной реализации](symbols-0875.md#sym-874096)

Комментарий исходника

```
Returns the sender for specified endpoint or nullptr if none exists
```

<a id="sym-874118"></a>

## FDMXProtocolArtNet::FindExistingReceiver

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNet.h, строка 60 · prototype

```
TSharedPtr<FDMXProtocolArtNetReceiver> FDMXProtocolArtNet::FindExistingReceiver(const FString & IPAddress,EDMXCommunicationType CommunicationType) const
```

[Разбор связанной реализации](symbols-0875.md#sym-874097)

Комментарий исходника

```
Returns the receiver for specified endpoint or nullptr if none exists
```

<a id="sym-874119"></a>

## IMPLEMENT_MODULE

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNetModule.cpp, строка 15 · prototype

```
IMPLEMENT_MODULE(FDMXProtocolArtNetModule,DMXProtocolArtNet)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-874120"></a>

## FDMXProtocolFactoryArtNet::CreateProtocol

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNetModule.cpp, строка 33 · function

```
IDMXProtocolPtr FDMXProtocolFactoryArtNet::CreateProtocol(const FName & ProtocolName)
```

AST · строки 33–53

```
35 Объявляет — IDMXProtocolPtr ProtocolArtNetPtr = MakeShared<FDMXProtocolArtNet, ESPMode::ThreadSafe>(ProtocolName);
36 Если (ProtocolArtNetPtr->IsEnabled())
38   Если (!ProtocolArtNetPtr->Init())
40     Вызывает UE_LOG_DMXPROTOCOL(Verbose, TEXT("ArtNet failed to initialize!"))
41     Вызывает ProtocolArtNetPtr->Shutdown()
42     Записывает в ProtocolArtNetPtr значение nullptr
45 Иначе
47   Вызывает UE_LOG_DMXPROTOCOL(Verbose, TEXT("ArtNet disabled!"))
48   Вызывает ProtocolArtNetPtr->Shutdown()
49   Записывает в ProtocolArtNetPtr значение nullptr
52 Возвращает ProtocolArtNetPtr
```

<a id="sym-874121"></a>

## FDMXProtocolArtNetModule::StartupModule

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNetModule.cpp, строка 55 · function

```
void FDMXProtocolArtNetModule::StartupModule()
```

AST · строки 55–61

```
57 Записывает в FactoryArtNet значение MakeUnique<FDMXProtocolFactoryArtNet>()
60 Вызывает FDMXProtocolModule::GetOnRequestProtocolRegistration().AddRaw(this, &FDMXProtocolArtNetModule::RegisterWithProtocolModule)
```

<a id="sym-874122"></a>

## FDMXProtocolArtNetModule::ShutdownModule

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNetModule.cpp, строка 63 · function

```
void FDMXProtocolArtNetModule::ShutdownModule()
```

AST · строки 63–75

```
65 Вызывает FDMXProtocolModule::GetOnRequestProtocolRegistration().RemoveAll(this)
68 Объявляет — FDMXProtocolModule* DMXProtocolModule = FModuleManager::GetModulePtr<FDMXProtocolModule>("DMXProtocol");
69 Если (DMXProtocolModule != nullptr)
71   Вызывает DMXProtocolModule->UnregisterProtocol(DMX_PROTOCOLNAME_ARTNET)
74 Вызывает FactoryArtNet.Reset()
```

<a id="sym-874123"></a>

## FDMXProtocolArtNetModule::Get

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNetModule.cpp, строка 77 · function

```
FDMXProtocolArtNetModule & FDMXProtocolArtNetModule::Get()
```

Границы Ctags · строки 77–80

```
79 Возвращает FModuleManager::GetModuleChecked<FDMXProtocolArtNetModule>("DMXProtocolArtNet")
```

<a id="sym-874124"></a>

## FDMXProtocolArtNetModule::RegisterWithProtocolModule

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNetModule.cpp, строка 82 · function

```
void FDMXProtocolArtNetModule::RegisterWithProtocolModule(TArray<FDMXProtocolRegistrationParams> & InOutProtocolRegistrationParamsArray)
```

AST · строки 82–89

```
84 Объявляет — FDMXProtocolRegistrationParams RegistrationParams;
85 Записывает в RegistrationParams.ProtocolName значение DMX_PROTOCOLNAME_ARTNET
86 Записывает в RegistrationParams.ProtocolFactory значение FactoryArtNet.Get()
88 Вызывает InOutProtocolRegistrationParamsArray.Add(RegistrationParams)
```

<a id="sym-874125"></a>

## FDMXProtocolArtNetModule::SendDMXCommandHandler

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNetModule.cpp, строка 91 · function

```
void FDMXProtocolArtNetModule::SendDMXCommandHandler(const TArray<FString> & Args)
```

AST · строки 91–148

```
93 Если (Args.Num() < 2)
95   Вызывает UE_LOG_DMXPROTOCOL(Verbose, TEXT("Not enough arguments. It won't be sent\n" "Command structure is DMX.ArtNet.SendDMX [UniverseID] Channel:Value Channel:Value Channel:Value\n" "For example: DMX.ArtNet.SendDMX 17 10:6 11:7 12:8 13:9"))
98   Завершает вызов без значения
101 Объявляет — uint32 UniverseID = 0;
102 Вызывает LexTryParseString<uint32>(UniverseID, *Args[0])
103 Если (UniverseID > ARTNET_MAX_UNIVERSE)
105   Вызывает UE_LOG_DMXPROTOCOL(Verbose, TEXT("The UniverseID is bigger then the max universe value. It won't be sent\n" "For example: DMX.ArtNet.SendDMX 17 10:6 11:7 12:8 13:9\n" "Where Universe %d should be less then %d"), UniverseID, ARTNET_MAX_UNIVERSE)
108   Завершает вызов без значения
111 Объявляет — TMap<int32, uint8> ChannelToValueMap;
112 Цикл — for (int32 i = 1; i < Args.Num(); i++)
114   Объявляет — FString ChannelAndValue = Args[i];
116   Объявляет — FString KeyStr;
117   Объявляет — FString ValueStr;
118   Вызывает ChannelAndValue.Split(TEXT(":"), &KeyStr, &ValueStr)
120   Объявляет — uint32 Key = 0;
121   Объявляет — uint32 Value = 0;
122   Вызывает LexTryParseString<uint32>(Key, *KeyStr)
123   Если (Key > DMX_UNIVERSE_SIZE)
125     Вызывает UE_LOG_DMXPROTOCOL(Verbose, TEXT("The input channel is bigger then the universe size. It won't be sent\n" "For example: DMX.ArtNet.SendDMX 17 10:6 11:7 12:8 13:9\n" "Where channel %d should be less then %d"), Key, DMX_UNIVERSE_SIZE)
128     Завершает вызов без значения
130   Вызывает LexTryParseString<uint32>(Value, *ValueStr)
131   Если (Value > DMX_MAX_CHANNEL_VALUE)
133     Вызывает UE_LOG_DMXPROTOCOL(Verbose, TEXT("The input value is bigger then the universe size. It won't be sent\n" "For example: DMX.ArtNet.SendDMX 17 10:6 11:7 12:8 13:9\n" "Where value %d should be less then %d"), Value, DMX_MAX_CHANNEL_VALUE)
136     Завершает вызов без значения
138   Вызывает ChannelToValueMap.Add(Key, Value)
141 Перебор — for (const FDMXOutputPortSharedRef& OutputPort : FDMXPortManager::Get().GetOutputPorts())
143   Если (OutputPort->GetProtocol()->GetProtocolName() == DMX_PROTOCOLNAME_ARTNET)
145     Вызывает OutputPort->SendDMX(UniverseID, ChannelToValueMap)
```

<a id="sym-874126"></a>

## FDMXProtocolArtNetModule::ResetDMXSendUniverseHandler

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNetModule.cpp, строка 150 · function

```
void FDMXProtocolArtNetModule::ResetDMXSendUniverseHandler(const TArray<FString> & Args)
```

AST · строки 150–182

```
152 Если (Args.Num() < 1)
154   Вызывает UE_LOG_DMXPROTOCOL(Verbose, TEXT("Not enough arguments. It won't be sent\n" "Command structure is DMX.ArtNet.ResetDMXSend [UniverseID]"))
156   Завершает вызов без значения
159 Объявляет — uint32 UniverseID = 0;
160 Вызывает LexTryParseString<uint32>(UniverseID, *Args[0])
161 Если (UniverseID > ARTNET_MAX_UNIVERSE)
163   Вызывает UE_LOG_DMXPROTOCOL(Verbose, TEXT("The UniverseID is bigger then the max universe value. It won't be sent. It won't be sent\n" "Where Universe %d should be less then %d"), UniverseID, ARTNET_MAX_UNIVERSE)
165   Завершает вызов без значения
169 Объявляет — TMap<int32, uint8> ChannelToValueMap;
170 Цикл — for (int ChannelID = 1; ChannelID <= DMX_MAX_ADDRESS; ChannelID++)
172   Вызывает ChannelToValueMap.Add(ChannelID, 0)
175 Перебор — for (const FDMXOutputPortSharedRef& OutputPort : FDMXPortManager::Get().GetOutputPorts())
177   Если (OutputPort->GetProtocol()->GetProtocolName() == DMX_PROTOCOLNAME_ARTNET)
179     Вызывает OutputPort->SendDMX(UniverseID, ChannelToValueMap)
```

<a id="sym-874127"></a>

## FDMXProtocolArtNetReceiver::FDMXProtocolArtNetReceiver

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNetReceiver.cpp, строка 22 · function

```
FDMXProtocolArtNetReceiver::FDMXProtocolArtNetReceiver(const TSharedPtr<FDMXProtocolArtNet,ESPMode::ThreadSafe> & InArtNetProtocol,FSocket & InSocket,TSharedRef<FInternetAddr> InEndpointInternetAddr)
```

AST · строки 22–38

```
23 Инициализирует — : Protocol(InArtNetProtocol) , Socket(&InSocket) , EndpointInternetAddr(InEndpointInternetAddr) , bStopping(false) , Thread(nullptr)
29 Вызывает check(Socket->GetSocketType() == SOCKTYPE_Datagram)
31 Объявляет — ISocketSubsystem* SocketSubsystem = ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM);
32 Записывает в ReceivedSenderInternetAddr значение SocketSubsystem->CreateInternetAddr()
34 Объявляет — FString ReceiverThreadName = FString(TEXT("ArtNetReceiver_")) + InEndpointInternetAddr->ToString(true);
35 Записывает в Thread значение FRunnableThread::Create(this, *ReceiverThreadName, 0, TPri_TimeCritical, FPlatformAffinity::GetPoolThreadMask())
37 Вызывает UE_LOGF(LogDMXProtocol, VeryVerbose, "Created Art-Net Receiver at %ls", *EndpointInternetAddr->ToString(false))
```

<a id="sym-874128"></a>

## FDMXProtocolArtNetReceiver::~FDMXProtocolArtNetReceiver

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNetReceiver.cpp, строка 40 · function

```
FDMXProtocolArtNetReceiver::~FDMXProtocolArtNetReceiver()
```

AST · строки 40–55

```
42 Если (Thread != nullptr)
44   Вызывает Thread->Kill(true)
45   Операция — delete Thread
48 Если (Socket)
50   Объявляет — ISocketSubsystem* SocketSubsystem = ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM);
51   Вызывает SocketSubsystem->DestroySocket(Socket)
54 Вызывает UE_LOGF(LogDMXProtocol, VeryVerbose, "Destroyed Art-Net Receiver at %ls", *EndpointInternetAddr->ToString(false))
```

<a id="sym-874129"></a>

## FDMXProtocolArtNetReceiver::TryCreate

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNetReceiver.cpp, строка 57 · function

```
TSharedPtr<FDMXProtocolArtNetReceiver> FDMXProtocolArtNetReceiver::TryCreate(const TSharedPtr<FDMXProtocolArtNet,ESPMode::ThreadSafe> & ArtNetProtocol,const FString & IPAddress)
```

AST · строки 57–82

```
59 Объявляет — TSharedPtr<FInternetAddr> EndpointInternetAddr = FDMXProtocolUtils::CreateInternetAddr(IPAddress, ARTNET_PORT);
60 Если (!EndpointInternetAddr.IsValid())
62   Вызывает UE_LOGF(LogDMXProtocol, Warning, "Cannot create Art-Net receiver: Invalid IP address: %ls", *IPAddress)
63   Возвращает nullptr
66 Объявляет — FIPv4Endpoint Endpoint = FIPv4Endpoint(EndpointInternetAddr);
68 Объявляет — FSocket* NewListeningSocket = FUdpSocketBuilder(TEXT("UDPArtNetListeningSocket")) .AsNonBlocking() .AsReusable() .BoundToEndpoint(Endpoint);
73 Если (!NewListeningSocket)
75   Вызывает UE_LOGF(LogDMXProtocol, Warning, "Cannot create Art-Net receiver: Error create ListeningSocket for: %ls", *IPAddress)
76   Возвращает nullptr
79 Объявляет — TSharedPtr<FDMXProtocolArtNetReceiver> NewReceiver = MakeShareable(new FDMXProtocolArtNetReceiver(ArtNetProtocol, *NewListeningSocket, EndpointInternetAddr.ToSharedRef()));
81 Возвращает NewReceiver
```

<a id="sym-874130"></a>

## FDMXProtocolArtNetReceiver::EqualsEndpoint

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNetReceiver.cpp, строка 84 · function

```
bool FDMXProtocolArtNetReceiver::EqualsEndpoint(const FString & IPAddress) const
```

AST · строки 84–93

```
86 Объявляет — TSharedPtr<FInternetAddr> OtherEndpointInternetAddr = FDMXProtocolUtils::CreateInternetAddr(IPAddress, ARTNET_PORT);
87 Если (OtherEndpointInternetAddr.IsValid() && OtherEndpointInternetAddr->CompareEndpoints(*EndpointInternetAddr))
89   Возвращает true
92 Возвращает false
```

<a id="sym-874131"></a>

## FDMXProtocolArtNetReceiver::AssignInputPort

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNetReceiver.cpp, строка 95 · function

```
void FDMXProtocolArtNetReceiver::AssignInputPort(const TSharedPtr<FDMXInputPort,ESPMode::ThreadSafe> & InputPort)
```

AST · строки 95–101

```
97 Вызывает check(!AssignedInputPorts.Contains(InputPort))
99 Объявляет — const FScopeLock LockInputPorts(&AccessInputPortsMutex);
100 Вызывает AssignedInputPorts.Add(InputPort)
```

<a id="sym-874132"></a>

## FDMXProtocolArtNetReceiver::UnassignInputPort

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNetReceiver.cpp, строка 103 · function

```
void FDMXProtocolArtNetReceiver::UnassignInputPort(const TSharedPtr<FDMXInputPort,ESPMode::ThreadSafe> & InputPort)
```

AST · строки 103–109

```
105 Вызывает check(AssignedInputPorts.Contains(InputPort))
107 Объявляет — const FScopeLock LockInputPorts(&AccessInputPortsMutex);
108 Вызывает AssignedInputPorts.Remove(InputPort)
```

<a id="sym-874133"></a>

## FDMXProtocolArtNetReceiver::Init

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNetReceiver.cpp, строка 111 · function

```
bool FDMXProtocolArtNetReceiver::Init()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 111–114

```
113 Возвращает true
```

<a id="sym-874134"></a>

## FDMXProtocolArtNetReceiver::Run

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNetReceiver.cpp, строка 116 · function

```
uint32 FDMXProtocolArtNetReceiver::Run()
```

AST · строки 116–126

```
120 Цикл с условием — while (!bStopping)
122   Вызывает Update(FTimespan::FromMilliseconds(1000.f))
125 Возвращает 0
```

<a id="sym-874135"></a>

## FDMXProtocolArtNetReceiver::Stop

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNetReceiver.cpp, строка 128 · function

```
void FDMXProtocolArtNetReceiver::Stop()
```

Выполняет присваивание bStopping из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 128–131

```
130 Записывает в bStopping значение true
```

<a id="sym-874136"></a>

## FDMXProtocolArtNetReceiver::Exit

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNetReceiver.cpp, строка 133 · function

```
void FDMXProtocolArtNetReceiver::Exit()
```

AST · строки 133–135

```
134 Пустое тело функции.
```

<a id="sym-874137"></a>

## FDMXProtocolArtNetReceiver::Tick

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNetReceiver.cpp, строка 137 · function

```
void FDMXProtocolArtNetReceiver::Tick()
```

AST · строки 137–140

```
139 Вызывает Update(FTimespan::Zero())
```

<a id="sym-874138"></a>

## FDMXProtocolArtNetReceiver::GetSingleThreadInterface

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNetReceiver.cpp, строка 142 · function

```
FSingleThreadRunnable * FDMXProtocolArtNetReceiver::GetSingleThreadInterface()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 142–145

```
144 Возвращает this
```

<a id="sym-874139"></a>

## FDMXProtocolArtNetReceiver::Update

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNetReceiver.cpp, строка 147 · function

```
void FDMXProtocolArtNetReceiver::Update(const FTimespan & SocketWaitTime)
```

AST · строки 147–171

```
149 Если (!Socket->Wait(ESocketWaitConditions::WaitForRead, SocketWaitTime))
151   Завершает вызов без значения
154 Объявляет — uint32 Size = 0;
155 Объявляет — int32 Read = 0;
156 Цикл с условием — while (Socket->HasPendingData(Size))
158   Объявляет — const TSharedRef<FArrayReader> Reader = MakeShared<FArrayReader>(true);
161   Объявляет — constexpr uint32 ArtNetMaxReaderSize = 1024u;
162   Вызывает Reader->SetNumUninitialized(FMath::Min(Size, ArtNetMaxReaderSize))
164   Если (Socket->RecvFrom(Reader->GetData(), Reader->Num(), Read, *ReceivedSenderInternetAddr))
166     Вызывает Reader->RemoveAt(Read, Reader->Num() - Read, EAllowShrinking::No)
168     Вызывает DistributeReceivedData(Reader)
```

<a id="sym-874140"></a>

## FDMXProtocolArtNetReceiver::DistributeReceivedData

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNetReceiver.cpp, строка 173 · function

```
void FDMXProtocolArtNetReceiver::DistributeReceivedData(const TSharedRef<FArrayReader> & PacketReader)
```

AST · строки 173–204

```
175 Ветка препроцессора — #if UE_BUILD_DEBUG
176   Вызывает check(Protocol.IsValid())
179 Выбор ветви — switch (GetPacketOpCode(PacketReader))
181   Ветка ARTNET_POLL
182     Вызывает HandlePool(PacketReader)
183     Выходит из ближайшего цикла или switch — break;
184   Ветка ARTNET_REPLY
185     Вызывает HandleReplyPacket(PacketReader)
186     Выходит из ближайшего цикла или switch — break;
187   Ветка ARTNET_DMX
188     Вызывает HandleDataPacket(PacketReader)
189     Выходит из ближайшего цикла или switch — break;
190   Ветка ARTNET_TODREQUEST
191     Вызывает HandleTodRequest(PacketReader)
192     Выходит из ближайшего цикла или switch — break;
193   Ветка ARTNET_TODDATA
194     Вызывает HandleTodData(PacketReader)
195     Выходит из ближайшего цикла или switch — break;
196   Ветка ARTNET_TODCONTROL
197     Вызывает HandleTodControl(PacketReader)
198     Выходит из ближайшего цикла или switch — break;
199   Ветка ARTNET_RDM
200     Вызывает HandleRdm(PacketReader)
201   Ветка default
202     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-874141"></a>

## FDMXProtocolArtNetReceiver::GetPacketOpCode

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNetReceiver.cpp, строка 206 · function

```
uint16 FDMXProtocolArtNetReceiver::GetPacketOpCode(const TSharedRef<FArrayReader> & Buffer) const
```

AST · строки 206–221

```
208 Объявляет — uint16 OpCode = 0x0000;
209 Объявляет — constexpr uint32 MinCheck = ARTNET_STRING_SIZE + 2;
210 Если (Buffer->Num() > MinCheck)
213   Вызывает Buffer->Seek(ARTNET_STRING_SIZE)
214   Операция — *Buffer << OpCode
217   Вызывает Buffer->Seek(0)
220 Возвращает OpCode
```

<a id="sym-874142"></a>

## FDMXProtocolArtNetReceiver::HandleDataPacket

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNetReceiver.cpp, строка 223 · function

```
void FDMXProtocolArtNetReceiver::HandleDataPacket(const TSharedRef<FArrayReader> & PacketReader)
```

AST · строки 223–251

```
225 Объявляет — uint16 UniverseID = 0x0000;
226 Объявляет — constexpr uint32 MinCheck = ARTNET_UNIVERSE_ADDRESS + 2;
227 Если (PacketReader->Num() > MinCheck)
230   Вызывает PacketReader->Seek(ARTNET_UNIVERSE_ADDRESS)
231   Операция — *PacketReader << UniverseID
234   Вызывает PacketReader->Seek(0)
236   Объявляет — FDMXProtocolArtNetDMXPacket ArtNetDMXPacket;
237   Операция — *PacketReader << ArtNetDMXPacket
239   Объявляет — constexpr int32 Priority = 0;
240   Объявляет — FDMXSignalSharedRef DMXSignal = MakeShared<FDMXSignal, ESPMode::ThreadSafe>(FPlatformTime::Seconds(), UniverseID, Priority, TArray<uint8>(ArtNetDMXPacket.Data, DMX_UNIVERSE_SIZE));
242   Вызывает AccessInputPortsMutex.Lock()
243   Перебор — for (const TSharedPtr<FDMXInputPort, ESPMode::ThreadSafe>& InputPort : AssignedInputPorts)
245     Вызывает InputPort->InputDMXSignal(DMXSignal)
247   Вызывает AccessInputPortsMutex.Unlock()
249   Вызывает INC_DWORD_STAT(STAT_ArtNetPackagesReceived)
```

<a id="sym-874143"></a>

## FDMXProtocolArtNetReceiver::HandlePool

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNetReceiver.cpp, строка 253 · function

```
void FDMXProtocolArtNetReceiver::HandlePool(const TSharedRef<FArrayReader> & PacketReader)
```

AST · строки 253–256

```
254 Пустое тело функции.
```

<a id="sym-874144"></a>

## FDMXProtocolArtNetReceiver::HandleReplyPacket

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNetReceiver.cpp, строка 258 · function

```
void FDMXProtocolArtNetReceiver::HandleReplyPacket(const TSharedRef<FArrayReader> & PacketReader)
```

AST · строки 258–261

```
259 Пустое тело функции.
```

<a id="sym-874145"></a>

## FDMXProtocolArtNetReceiver::HandleTodRequest

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNetReceiver.cpp, строка 263 · function

```
void FDMXProtocolArtNetReceiver::HandleTodRequest(const TSharedRef<FArrayReader> & PacketReader)
```

AST · строки 263–266

```
264 Пустое тело функции.
```

<a id="sym-874146"></a>

## FDMXProtocolArtNetReceiver::HandleTodData

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNetReceiver.cpp, строка 268 · function

```
void FDMXProtocolArtNetReceiver::HandleTodData(const TSharedRef<FArrayReader> & PacketReader)
```

AST · строки 268–271

```
269 Пустое тело функции.
```

<a id="sym-874147"></a>

## FDMXProtocolArtNetReceiver::HandleTodControl

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNetReceiver.cpp, строка 273 · function

```
void FDMXProtocolArtNetReceiver::HandleTodControl(const TSharedRef<FArrayReader> & PacketReader)
```

AST · строки 273–276

```
274 Пустое тело функции.
```

<a id="sym-874148"></a>

## FDMXProtocolArtNetReceiver::HandleRdm

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNetReceiver.cpp, строка 278 · function

```
void FDMXProtocolArtNetReceiver::HandleRdm(const TSharedRef<FArrayReader> & PacketReader)
```

AST · строки 278–281

```
279 Пустое тело функции.
```

<a id="sym-874149"></a>

## FDMXProtocolArtNetReceiver::FDMXProtocolArtNetReceiver

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNetReceiver.h, строка 29 · prototype

```
FDMXProtocolArtNetReceiver::FDMXProtocolArtNetReceiver(const TSharedPtr<FDMXProtocolArtNet,ESPMode::ThreadSafe> & InArtNetProtocol,FSocket & InSocket,TSharedRef<FInternetAddr> InEndpointInternetAddr)
```

[Разбор связанной реализации](symbols-0875.md#sym-874127)

Комментарий исходника

```
Constructor. Hidden on purpose, use Create instead.
```

<a id="sym-874150"></a>

## FDMXProtocolArtNetReceiver::~FDMXProtocolArtNetReceiver

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNetReceiver.h, строка 33 · prototype

```
FDMXProtocolArtNetReceiver::~FDMXProtocolArtNetReceiver()
```

[Разбор связанной реализации](symbols-0875.md#sym-874128)

Комментарий исходника

```
Destructor
```

<a id="sym-874151"></a>

## FDMXProtocolArtNetReceiver::TryCreate

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNetReceiver.h, строка 40 · prototype

```
TSharedPtr<FDMXProtocolArtNetReceiver> FDMXProtocolArtNetReceiver::TryCreate(const TSharedPtr<FDMXProtocolArtNet,ESPMode::ThreadSafe> & ArtNetProtocol,const FString & IPAddress)
```

[Разбор связанной реализации](symbols-0875.md#sym-874129)

Комментарий исходника

```
Creates a new receiver for the specified IP address. returns null if no receiver can be created.
Note: Doesn't test if another receiver on same IP already exists. Use HandlesInputPort to test other instances.
If another receiver exists that handles IPAddress, reuse that instead.
```

<a id="sym-874152"></a>

## FDMXProtocolArtNetReceiver::EqualsEndpoint

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNetReceiver.h, строка 44 · prototype

```
bool FDMXProtocolArtNetReceiver::EqualsEndpoint(const FString & IPAddress) const
```

[Разбор связанной реализации](symbols-0875.md#sym-874130)

Комментарий исходника

```
Returns true if the receiver uses specified IP address
```

<a id="sym-874153"></a>

## FDMXProtocolArtNetReceiver::AssignInputPort

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNetReceiver.h, строка 47 · prototype

```
void FDMXProtocolArtNetReceiver::AssignInputPort(const TSharedPtr<FDMXInputPort,ESPMode::ThreadSafe> & InputPort)
```

[Разбор связанной реализации](symbols-0875.md#sym-874131)

Комментарий исходника

```
Assigns an input port to be handled by this receiver
```

<a id="sym-874154"></a>

## FDMXProtocolArtNetReceiver::UnassignInputPort

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNetReceiver.h, строка 50 · prototype

```
void FDMXProtocolArtNetReceiver::UnassignInputPort(const TSharedPtr<FDMXInputPort,ESPMode::ThreadSafe> & InputPort)
```

[Разбор связанной реализации](symbols-0875.md#sym-874132)

Комментарий исходника

```
Unassigns an input port from this receiver
```

<a id="sym-874155"></a>

## FDMXProtocolArtNetReceiver::ContainsInputPort

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNetReceiver.h, строка 53 · function

```
bool FDMXProtocolArtNetReceiver::ContainsInputPort(const TSharedPtr<FDMXInputPort,ESPMode::ThreadSafe> & InputPort) const
```

Возвращает результат AssignedInputPorts.Contains с аргументами InputPort. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–53

```
53 Возвращает AssignedInputPorts.Contains(InputPort)
```

<a id="sym-874156"></a>

## FDMXProtocolArtNetReceiver::GetNumAssignedInputPorts

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNetReceiver.h, строка 56 · function

```
int32 FDMXProtocolArtNetReceiver::GetNumAssignedInputPorts() const
```

Возвращает результат AssignedInputPorts.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–56

```
56 Возвращает AssignedInputPorts.Num()
```

<a id="sym-874157"></a>

## FDMXProtocolArtNetReceiver::GetAssignedInputPorts

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNetReceiver.h, строка 59 · function

```
const TSet<TSharedPtr<FDMXInputPort,ESPMode::ThreadSafe>> & FDMXProtocolArtNetReceiver::GetAssignedInputPorts() const
```

Границы Ctags · строки 59–59

```
59 Возвращает AssignedInputPorts
```

<a id="sym-874158"></a>

## FDMXProtocolArtNetReceiver::Init

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNetReceiver.h, строка 70 · prototype

```
bool FDMXProtocolArtNetReceiver::Init()
```

[Разбор связанной реализации](symbols-0875.md#sym-874133)

Комментарий исходника

```
~ Begin FRunnable implementation
```

<a id="sym-874159"></a>

## FDMXProtocolArtNetReceiver::Run

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNetReceiver.h, строка 71 · prototype

```
uint32 FDMXProtocolArtNetReceiver::Run()
```

[Разбор связанной реализации](symbols-0875.md#sym-874134)

<a id="sym-874160"></a>

## FDMXProtocolArtNetReceiver::Stop

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNetReceiver.h, строка 72 · prototype

```
void FDMXProtocolArtNetReceiver::Stop()
```

[Разбор связанной реализации](symbols-0875.md#sym-874135)

<a id="sym-874161"></a>

## FDMXProtocolArtNetReceiver::Exit

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNetReceiver.h, строка 73 · prototype

```
void FDMXProtocolArtNetReceiver::Exit()
```

[Разбор связанной реализации](symbols-0875.md#sym-874136)

<a id="sym-874162"></a>

## FDMXProtocolArtNetReceiver::Tick

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNetReceiver.h, строка 77 · prototype

```
void FDMXProtocolArtNetReceiver::Tick()
```

[Разбор связанной реализации](symbols-0875.md#sym-874137)

Комментарий исходника

```
~ Begin FSingleThreadRunnable implementation
```

<a id="sym-874163"></a>

## FDMXProtocolArtNetReceiver::GetSingleThreadInterface

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNetReceiver.h, строка 78 · prototype

```
class:FSingleThreadRunnable * FDMXProtocolArtNetReceiver::GetSingleThreadInterface()
```

[Разбор связанной реализации](symbols-0875.md#sym-874138)

<a id="sym-874164"></a>

## FDMXProtocolArtNetReceiver::Update

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNetReceiver.h, строка 86 · prototype

```
void FDMXProtocolArtNetReceiver::Update(const FTimespan & SocketWaitTime)
```

[Разбор связанной реализации](symbols-0875.md#sym-874139)

Комментарий исходника

```
Updates the thread with data from the socket.  
The socket will wait for specified time unless data is received.
```

<a id="sym-874165"></a>

## FDMXProtocolArtNetReceiver::DistributeReceivedData

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNetReceiver.h, строка 89 · prototype

```
void FDMXProtocolArtNetReceiver::DistributeReceivedData(const TSharedRef<FArrayReader> & PacketReader)
```

[Разбор связанной реализации](symbols-0875.md#sym-874140)

Комментарий исходника

```
Distributes received data to the protocol to be processed further
```

<a id="sym-874166"></a>

## FDMXProtocolArtNetReceiver::GetPacketOpCode

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNetReceiver.h, строка 92 · prototype

```
uint16 FDMXProtocolArtNetReceiver::GetPacketOpCode(const TSharedRef<FArrayReader> & PacketReader) const
```

[Разбор связанной реализации](symbols-0875.md#sym-874141)

Комментарий исходника

```
Get package 2 bytes ID from the buffer, as it was received
```

<a id="sym-874167"></a>

## FDMXProtocolArtNetReceiver::HandleDataPacket

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNetReceiver.h, строка 95 · prototype

```
void FDMXProtocolArtNetReceiver::HandleDataPacket(const TSharedRef<FArrayReader> & PacketReader)
```

[Разбор связанной реализации](symbols-0875.md#sym-874142)

Комментарий исходника

```
Handles a received Art-Net data packet
```

<a id="sym-874168"></a>

## FDMXProtocolArtNetReceiver::HandlePool

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNetReceiver.h, строка 99 · prototype

```
void FDMXProtocolArtNetReceiver::HandlePool(const TSharedRef<FArrayReader> & PacketReader)
```

[Разбор связанной реализации](symbols-0875.md#sym-874143)

Комментарий исходника

```
Handlers for recognized but not implemented packages
```

<a id="sym-874169"></a>

## FDMXProtocolArtNetReceiver::HandleReplyPacket

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNetReceiver.h, строка 100 · prototype

```
void FDMXProtocolArtNetReceiver::HandleReplyPacket(const TSharedRef<FArrayReader> & PacketReader)
```

[Разбор связанной реализации](symbols-0875.md#sym-874144)

<a id="sym-874170"></a>

## FDMXProtocolArtNetReceiver::HandleTodRequest

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNetReceiver.h, строка 101 · prototype

```
void FDMXProtocolArtNetReceiver::HandleTodRequest(const TSharedRef<FArrayReader> & PacketReader)
```

[Разбор связанной реализации](symbols-0875.md#sym-874145)

<a id="sym-874171"></a>

## FDMXProtocolArtNetReceiver::HandleTodData

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNetReceiver.h, строка 102 · prototype

```
void FDMXProtocolArtNetReceiver::HandleTodData(const TSharedRef<FArrayReader> & PacketReader)
```

[Разбор связанной реализации](symbols-0875.md#sym-874146)

<a id="sym-874172"></a>

## FDMXProtocolArtNetReceiver::HandleTodControl

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNetReceiver.h, строка 103 · prototype

```
void FDMXProtocolArtNetReceiver::HandleTodControl(const TSharedRef<FArrayReader> & PacketReader)
```

[Разбор связанной реализации](symbols-0875.md#sym-874147)

<a id="sym-874173"></a>

## FDMXProtocolArtNetReceiver::HandleRdm

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNetReceiver.h, строка 104 · prototype

```
void FDMXProtocolArtNetReceiver::HandleRdm(const TSharedRef<FArrayReader> & PacketReader)
```

[Разбор связанной реализации](symbols-0875.md#sym-874148)

<a id="sym-874174"></a>

## FDMXProtocolArtNetSender::FDMXProtocolArtNetSender

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNetSender.cpp, строка 25 · function

```
FDMXProtocolArtNetSender::FDMXProtocolArtNetSender(const TSharedPtr<FDMXProtocolArtNet,ESPMode::ThreadSafe> & InArtNetProtocol,FSocket & InSocket,TSharedRef<FInternetAddr> InNetworkInterfaceInternetAddr,TSharedRef<FInternetAddr> InDestinationInternetAddr)
```

AST · строки 25–34

```
26 Инициализирует — : Protocol(InArtNetProtocol) , Socket(&InSocket) , NetworkInterfaceInternetAddr(InNetworkInterfaceInternetAddr) , DestinationInternetAddr(InDestinationInternetAddr)
31 Вызывает check(DestinationInternetAddr.IsValid())
33 Вызывает UE_LOGF(LogDMXProtocol, VeryVerbose, "Created Art-Net Sender at %ls sending to %ls", *NetworkInterfaceInternetAddr->ToString(false), *DestinationInternetAddr->ToString(false))
```

<a id="sym-874175"></a>

## FDMXProtocolArtNetSender::~FDMXProtocolArtNetSender

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNetSender.cpp, строка 36 · function

```
FDMXProtocolArtNetSender::~FDMXProtocolArtNetSender()
```

AST · строки 36–45

```
38 Если (Socket)
40   Объявляет — ISocketSubsystem* SocketSubsystem = ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM);
41   Вызывает SocketSubsystem->DestroySocket(Socket)
44 Вызывает UE_LOGF(LogDMXProtocol, VeryVerbose, "Destroyed Art-Net Sender at %ls sending to %ls", *NetworkInterfaceInternetAddr->ToString(false), *DestinationInternetAddr->ToString(false))
```

<a id="sym-874176"></a>

## FDMXProtocolArtNetSender::TryCreateUnicastSender

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNetSender.cpp, строка 47 · function

```
TSharedPtr<FDMXProtocolArtNetSender> FDMXProtocolArtNetSender::TryCreateUnicastSender(const TSharedPtr<FDMXProtocolArtNet,ESPMode::ThreadSafe> & ArtNetProtocol,const FString & InNetworkInterfaceIP,const FString & InUnicastIP)
```

AST · строки 47–86

```
54 Объявляет — TSharedPtr<FInternetAddr> NewNetworkInterfaceInternetAddr = FDMXProtocolUtils::CreateInternetAddr(InNetworkInterfaceIP, ARTNET_SENDER_PORT);
55 Если (!NewNetworkInterfaceInternetAddr.IsValid())
57   Вызывает UE_LOGF(LogDMXProtocol, Warning, "Cannot create Art-Net sender: Invalid IP address: %ls", *InNetworkInterfaceIP)
58   Возвращает nullptr
61 Объявляет — FIPv4Endpoint NewNetworkInterfaceEndpoint = FIPv4Endpoint(NewNetworkInterfaceInternetAddr);
63 Объявляет — FSocket* NewSocket = FUdpSocketBuilder(TEXT("UDPArtNetUnicastSocket")) .AsBlocking() .AsReusable() .BoundToEndpoint(NewNetworkInterfaceEndpoint);
69 Если (!NewSocket)
71   Вызывает UE_LOGF(LogDMXProtocol, Warning, "Invalid Network Interface IP %ls for DMX Port. Please update your Output Port in Project Settings -> Plugins -> DMX Plugin", *InNetworkInterfaceIP)
72   Возвращает nullptr
76 Объявляет — TSharedPtr<FInternetAddr> NewUnicastInternetAddr = FDMXProtocolUtils::CreateInternetAddr(InUnicastIP, ARTNET_PORT);
77 Если (!NewUnicastInternetAddr.IsValid())
79   Вызывает UE_LOGF(LogDMXProtocol, Warning, "Invalid Unicast IP %ls for DMX Port. Please update your Output Port in Project Settings -> Plugins -> DMX Plugin", *InUnicastIP)
80   Возвращает nullptr
83 Объявляет — TSharedPtr<FDMXProtocolArtNetSender> NewSender = MakeShareable(new FDMXProtocolArtNetSender(ArtNetProtocol, *NewSocket, NewNetworkInterfaceInternetAddr.ToSharedRef(), NewUnicastInternetAddr.ToSharedRef()));
85 Возвращает NewSender
```

<a id="sym-874177"></a>

## FDMXProtocolArtNetSender::TryCreateBroadcastSender

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNetSender.cpp, строка 88 · function

```
TSharedPtr<FDMXProtocolArtNetSender> FDMXProtocolArtNetSender::TryCreateBroadcastSender(const TSharedPtr<FDMXProtocolArtNet,ESPMode::ThreadSafe> & ArtNetProtocol,const FString & InNetworkInterfaceIP)
```

AST · строки 88–122

```
94 Объявляет — TSharedPtr<FInternetAddr> NewNetworkInterfaceInternetAddr = FDMXProtocolUtils::CreateInternetAddr(InNetworkInterfaceIP, ARTNET_SENDER_PORT);
95 Если (!NewNetworkInterfaceInternetAddr.IsValid())
97   Вызывает UE_LOGF(LogDMXProtocol, Warning, "Cannot create Art-Net sender: Invalid IP address: %ls", *InNetworkInterfaceIP)
98   Возвращает nullptr
101 Объявляет — FIPv4Endpoint NewNetworkInterfaceEndpoint = FIPv4Endpoint(NewNetworkInterfaceInternetAddr);
103 Объявляет — FSocket* NewSocket = FUdpSocketBuilder(TEXT("UDPArtNetBroadcastSocket")) .AsReusable() .AsBlocking() .WithBroadcast() .BoundToEndpoint(NewNetworkInterfaceEndpoint);
110 Если (!NewSocket)
112   Вызывает UE_LOGF(LogDMXProtocol, Warning, "Invalid Network Interface IP %ls for DMX Port. Please update your Output Ports in Project Settings -> Plugins -> DMX Plugin", *InNetworkInterfaceIP)
113   Возвращает nullptr
117 Объявляет — TSharedRef<FInternetAddr> NewBroadcastInternetAddr = CreateBroadcastInternetAddr(ARTNET_PORT);
119 Объявляет — TSharedPtr<FDMXProtocolArtNetSender> NewSender = MakeShareable(new FDMXProtocolArtNetSender(ArtNetProtocol, *NewSocket, NewNetworkInterfaceInternetAddr.ToSharedRef(), NewBroadcastInternetAddr));
121 Возвращает NewSender
```

<a id="sym-874178"></a>

## FDMXProtocolArtNetSender::EqualsEndpoint

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNetSender.cpp, строка 124 · function

```
bool FDMXProtocolArtNetSender::EqualsEndpoint(const FString & NetworkInterfaceIP,const FString & DestinationIPAddress) const
```

AST · строки 124–137

```
126 Объявляет — TSharedPtr<FInternetAddr> OtherNetworkInterfaceInternetAddr = FDMXProtocolUtils::CreateInternetAddr(NetworkInterfaceIP, ARTNET_SENDER_PORT);
127 Если (OtherNetworkInterfaceInternetAddr.IsValid() && OtherNetworkInterfaceInternetAddr->CompareEndpoints(*NetworkInterfaceInternetAddr))
129   Объявляет — TSharedPtr<FInternetAddr> OtherDestinationInternetAddr = FDMXProtocolUtils::CreateInternetAddr(DestinationIPAddress, ARTNET_PORT);
130   Если (OtherDestinationInternetAddr.IsValid() && OtherDestinationInternetAddr->CompareEndpoints(*DestinationInternetAddr))
132     Возвращает true
136 Возвращает false
```

<a id="sym-874179"></a>

## FDMXProtocolArtNetSender::AssignOutputPort

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNetSender.cpp, строка 139 · function

```
void FDMXProtocolArtNetSender::AssignOutputPort(const TSharedPtr<FDMXOutputPort,ESPMode::ThreadSafe> & OutputPort)
```

AST · строки 139–143

```
141 Вызывает check(!AssignedOutputPorts.Contains(OutputPort))
142 Вызывает AssignedOutputPorts.Add(OutputPort)
```

<a id="sym-874180"></a>

## FDMXProtocolArtNetSender::UnassignOutputPort

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNetSender.cpp, строка 145 · function

```
void FDMXProtocolArtNetSender::UnassignOutputPort(const TSharedPtr<FDMXOutputPort,ESPMode::ThreadSafe> & OutputPort)
```

AST · строки 145–149

```
147 Вызывает check(AssignedOutputPorts.Contains(OutputPort))
148 Вызывает AssignedOutputPorts.Remove(OutputPort)
```

<a id="sym-874181"></a>

## FDMXProtocolArtNetSender::IsCausingLoopback

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNetSender.cpp, строка 151 · function

```
bool FDMXProtocolArtNetSender::IsCausingLoopback() const
```

Результат определяет оператор == для левого операнда CommunicationType и правого операнда EDMXCommunicationType::Broadcast.

AST · строки 151–154

```
153 Возвращает CommunicationType == EDMXCommunicationType::Broadcast
```

<a id="sym-874182"></a>

## FDMXProtocolArtNetSender::SendDMXSignal

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNetSender.cpp, строка 156 · function

```
void FDMXProtocolArtNetSender::SendDMXSignal(const FDMXSignalSharedRef & DMXSignal)
```

AST · строки 156–203

```
159 Объявляет — const FScopeLock SendDMXLock(&SendDMXCriticalSection);
161 Объявляет — FDMXProtocolArtNetDMXPacket ArtNetDMXPacket;
162 Вызывает FMemory::Memcpy(ArtNetDMXPacket.Data, DMXSignal->ChannelData.GetData(), ARTNET_DMX_LENGTH)
164 Объявляет — uint16 UniverseID = static_cast<uint16>(DMXSignal->ExternUniverseID);
167 Записывает в ArtNetDMXPacket.Physical значение 0
168 Записывает в ArtNetDMXPacket.Universe значение UniverseID
169 Записывает в ArtNetDMXPacket.Sequence значение 0x00
171 Объявляет — TSharedPtr<FBufferArchive> BufferArchive = ArtNetDMXPacket.Pack(ARTNET_DMX_LENGTH);
173 Объявляет — int32 SendDataSize = BufferArchive->Num();
174 Объявляет — int32 BytesSent = -1;
177 Объявляет — static bool bErrorEverLogged = false;
178 Если (Socket->SendTo(BufferArchive->GetData(), BufferArchive->Num(), BytesSent, *DestinationInternetAddr))
180   Вызывает INC_DWORD_STAT(STAT_ArtNetPackagesSent)
182 Иначе
184   Если (!bErrorEverLogged)
186     Объявляет — ISocketSubsystem* SocketSubsystem = ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM);
187     Объявляет — TEnumAsByte<ESocketErrors> RecvFromError = SocketSubsystem->GetLastErrorCode();
189     Вызывает UE_LOGF(LogDMXProtocol, Error, "Socket subsystem failed sending DMX to %ls with Error Code %d", *DestinationInternetAddr->ToString(false), RecvFromError.GetValue())
191     Записывает в bErrorEverLogged значение true
195 Если (BytesSent != SendDataSize)
197   Если (!bErrorEverLogged)
199     Вызывает UE_LOGF(LogDMXProtocol, Warning, "Incomplete DMX Packet sent to %ls", *DestinationInternetAddr->ToString(false))
200     Записывает в bErrorEverLogged значение true
```

<a id="sym-874183"></a>

## FDMXProtocolArtNetSender::CreateBroadcastInternetAddr

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNetSender.cpp, строка 205 · function

```
TSharedRef<FInternetAddr> FDMXProtocolArtNetSender::CreateBroadcastInternetAddr(int32 Port)
```

AST · строки 205–216

```
207 Объявляет — ISocketSubsystem* SocketSubsystem = ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM);
209 Объявляет — TSharedRef<FInternetAddr> InternetAddr = SocketSubsystem->CreateInternetAddr();
210 Вызывает InternetAddr->SetBroadcastAddress()
211 Вызывает InternetAddr->SetPort(Port)
213 Вызывает check(InternetAddr->IsValid())
215 Возвращает InternetAddr
```

<a id="sym-874184"></a>

## FDMXProtocolArtNetSender::FDMXProtocolArtNetSender

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNetSender.h, строка 28 · prototype

```
FDMXProtocolArtNetSender::FDMXProtocolArtNetSender(const TSharedPtr<FDMXProtocolArtNet,ESPMode::ThreadSafe> & InArtNetProtocol,FSocket & InSocket,TSharedRef<FInternetAddr> InNetworkInternetAddr,TSharedRef<FInternetAddr> InDestinationInternetAddr)
```

[Разбор связанной реализации](symbols-0875.md#sym-874174)

Комментарий исходника

```
Constructor. Hidden on purpose, use Create instead.
```

<a id="sym-874185"></a>

## FDMXProtocolArtNetSender::~FDMXProtocolArtNetSender

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNetSender.h, строка 32 · prototype

```
FDMXProtocolArtNetSender::~FDMXProtocolArtNetSender()
```

[Разбор связанной реализации](symbols-0875.md#sym-874175)

Комментарий исходника

```
Destructor
```

<a id="sym-874186"></a>

## FDMXProtocolArtNetSender::TryCreateUnicastSender

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNetSender.h, строка 43 · prototype

```
TSharedPtr<FDMXProtocolArtNetSender> FDMXProtocolArtNetSender::TryCreateUnicastSender(const TSharedPtr<FDMXProtocolArtNet,ESPMode::ThreadSafe> & ArtNetProtocol,const FString & InNetworkInterfaceIP,const FString & InUnicastIP)
```

[Разбор связанной реализации](symbols-0875.md#sym-874176)

Комментарий исходника

```
Creates a new unicast sender for the specified IP address. Returns null if no sender can be created.
Note: Doesn't test if another sender on same IP already exists. Use EqualsEndpoint method to test other instances.
If another sender exists that handles IPAddress, reuse that instead.

@param ArtNetProtocol			The protocol instance that wants to create the sender
@param InNetworkInterfaceIP		The IP address of the network interface that is used to send data
@param InUnicastIP				The IP address to unicast to.
```

<a id="sym-874187"></a>

## FDMXProtocolArtNetSender::TryCreateBroadcastSender

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNetSender.h, строка 53 · prototype

```
TSharedPtr<FDMXProtocolArtNetSender> FDMXProtocolArtNetSender::TryCreateBroadcastSender(const TSharedPtr<FDMXProtocolArtNet,ESPMode::ThreadSafe> & ArtNetProtocol,const FString & InNetworkInterfaceIP)
```

[Разбор связанной реализации](symbols-0875.md#sym-874177)

Комментарий исходника

```
Creates a new broadcast sender for the specified IP address. Returns null if no sender can be created.
Note: Doesn't test if another sender on same IP already exists. Use EqualsEndpoint method to test other instances.
If another sender exists that handles IPAddress, reuse that instead.

@param ArtNetProtocol			The protocol instance that wants to create the sender
@param InNetworkInterfaceIP		The IP address of the network interface that is used to send data
```

<a id="sym-874188"></a>

## FDMXProtocolArtNetSender::SendDMXSignal

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNetSender.h, строка 56 · prototype

```
void FDMXProtocolArtNetSender::SendDMXSignal(const FDMXSignalSharedRef & DMXSignal)
```

[Разбор связанной реализации](symbols-0875.md#sym-874182)

Комментарий исходника

```
~Begin IDMXSender Interface
```

<a id="sym-874189"></a>

## FDMXProtocolArtNetSender::IsCausingLoopback

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNetSender.h, строка 61 · prototype

```
bool FDMXProtocolArtNetSender::IsCausingLoopback() const
```

[Разбор связанной реализации](symbols-0875.md#sym-874181)

Комментарий исходника

```
Returns true if the sender causes loopbacks over the network
```

<a id="sym-874190"></a>

## FDMXProtocolArtNetSender::EqualsEndpoint

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNetSender.h, строка 64 · prototype

```
bool FDMXProtocolArtNetSender::EqualsEndpoint(const FString & NetworkInterfaceIP,const FString & DestinationIPAddress) const
```

[Разбор связанной реализации](symbols-0875.md#sym-874178)

Комментарий исходника

```
Returns true if the sender uses specified endpoint
```

<a id="sym-874191"></a>

## FDMXProtocolArtNetSender::AssignOutputPort

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNetSender.h, строка 67 · prototype

```
void FDMXProtocolArtNetSender::AssignOutputPort(const TSharedPtr<FDMXOutputPort,ESPMode::ThreadSafe> & OutputPort)
```

[Разбор связанной реализации](symbols-0875.md#sym-874179)

Комментарий исходника

```
Assigns an output port to be handled by this sender
```

<a id="sym-874192"></a>

## FDMXProtocolArtNetSender::UnassignOutputPort

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNetSender.h, строка 70 · prototype

```
void FDMXProtocolArtNetSender::UnassignOutputPort(const TSharedPtr<FDMXOutputPort,ESPMode::ThreadSafe> & OutputPort)
```

[Разбор связанной реализации](symbols-0875.md#sym-874180)

Комментарий исходника

```
Unassigns an output port from this sender
```

<a id="sym-874193"></a>

## FDMXProtocolArtNetSender::ContainsOutputPort

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNetSender.h, строка 73 · function

```
bool FDMXProtocolArtNetSender::ContainsOutputPort(const TSharedPtr<FDMXOutputPort,ESPMode::ThreadSafe> & OutputPort) const
```

Возвращает результат AssignedOutputPorts.Contains с аргументами OutputPort. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–73

```
73 Возвращает AssignedOutputPorts.Contains(OutputPort)
```

<a id="sym-874194"></a>

## FDMXProtocolArtNetSender::GetNumAssignedOutputPorts

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNetSender.h, строка 76 · function

```
int32 FDMXProtocolArtNetSender::GetNumAssignedOutputPorts() const
```

Возвращает результат AssignedOutputPorts.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–76

```
76 Возвращает AssignedOutputPorts.Num()
```

<a id="sym-874195"></a>

## FDMXProtocolArtNetSender::GetAssignedOutputPorts

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNetSender.h, строка 79 · function

```
const TSet<TSharedPtr<FDMXOutputPort,ESPMode::ThreadSafe>> & FDMXProtocolArtNetSender::GetAssignedOutputPorts() const
```

Границы Ctags · строки 79–79

```
79 Возвращает AssignedOutputPorts
```

<a id="sym-874196"></a>

## FDMXProtocolArtNetSender::CreateBroadcastInternetAddr

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/DMXProtocolArtNetSender.h, строка 83 · prototype

```
TSharedRef<FInternetAddr> FDMXProtocolArtNetSender::CreateBroadcastInternetAddr(int32 Port)
```

[Разбор связанной реализации](symbols-0875.md#sym-874183)

Комментарий исходника

```
Helper to create a broadcast internet address.
```

<a id="sym-874197"></a>

## REGISTER_DMX_ARCHIVE

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/Packets/DMXProtocolArtNetPackets.cpp, строка 9 · prototype

```
REGISTER_DMX_ARCHIVE(FDMXProtocolArtNetDMXPacket)
```

[Одноимённые определения макроса](macros.md#macro-1719)

<a id="sym-874198"></a>

## REGISTER_DMX_ARCHIVE

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/Packets/DMXProtocolArtNetPackets.cpp, строка 10 · prototype

```
REGISTER_DMX_ARCHIVE(FDMXProtocolArtNetPollPacket)
```

[Одноимённые определения макроса](macros.md#macro-1719)

<a id="sym-874199"></a>

## REGISTER_DMX_ARCHIVE

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/Packets/DMXProtocolArtNetPackets.cpp, строка 11 · prototype

```
REGISTER_DMX_ARCHIVE(FDMXProtocolArtNetPacketReply)
```

[Одноимённые определения макроса](macros.md#macro-1719)

<a id="sym-874200"></a>

## REGISTER_DMX_ARCHIVE

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/Packets/DMXProtocolArtNetPackets.cpp, строка 12 · prototype

```
REGISTER_DMX_ARCHIVE(FDMXProtocolArtNetTodRequest)
```

[Одноимённые определения макроса](macros.md#macro-1719)

<a id="sym-874201"></a>

## REGISTER_DMX_ARCHIVE

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/Packets/DMXProtocolArtNetPackets.cpp, строка 13 · prototype

```
REGISTER_DMX_ARCHIVE(FDMXProtocolArtNetTodData)
```

[Одноимённые определения макроса](macros.md#macro-1719)

<a id="sym-874202"></a>

## REGISTER_DMX_ARCHIVE

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/Packets/DMXProtocolArtNetPackets.cpp, строка 14 · prototype

```
REGISTER_DMX_ARCHIVE(FDMXProtocolArtNetTodControl)
```

[Одноимённые определения макроса](macros.md#macro-1719)

<a id="sym-874203"></a>

## REGISTER_DMX_ARCHIVE

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/Packets/DMXProtocolArtNetPackets.cpp, строка 15 · prototype

```
REGISTER_DMX_ARCHIVE(FDMXProtocolArtNetRDM)
```

[Одноимённые определения макроса](macros.md#macro-1719)

<a id="sym-874204"></a>

## FDMXProtocolArtNetDMXPacket::Pack

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/Packets/DMXProtocolArtNetPackets.cpp, строка 17 · function

```
TSharedPtr<FBufferArchive> FDMXProtocolArtNetDMXPacket::Pack(const uint16 NumProperties)
```

AST · строки 17–23

```
19 Объявляет — TSharedPtr<FBufferArchive> Writer = MakeShared<FBufferArchive>();
20 Операция — *Writer << *this
22 Возвращает Writer
```

<a id="sym-874205"></a>

## FDMXProtocolArtNetDMXPacket::Serialize

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/Packets/DMXProtocolArtNetPackets.cpp, строка 25 · function

```
void FDMXProtocolArtNetDMXPacket::Serialize(FArchive & Ar)
```

AST · строки 25–37

```
27 Вызывает Ar.Serialize((void*)ID, ARTNET_STRING_SIZE)
28 Операция — Ar << OpCode
29 Операция — Ar << VerH
30 Операция — Ar << Ver
31 Операция — Ar << Sequence
32 Операция — Ar << Physical
33 Операция — Ar << Universe
34 Операция — Ar << LengthHi
35 Операция — Ar << Length
36 Вызывает Ar.Serialize((void*)Data, ARTNET_DMX_LENGTH)
```

<a id="sym-874206"></a>

## FDMXProtocolArtNetPollPacket::Pack

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/Packets/DMXProtocolArtNetPackets.cpp, строка 40 · function

```
TSharedPtr<FBufferArchive> FDMXProtocolArtNetPollPacket::Pack(const uint16 NumProperties)
```

AST · строки 40–46

```
42 Объявляет — TSharedPtr<FBufferArchive> Writer = MakeShared<FBufferArchive>();
43 Операция — *Writer << *this
45 Возвращает Writer
```

<a id="sym-874207"></a>

## FDMXProtocolArtNetPollPacket::Serialize

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/Packets/DMXProtocolArtNetPackets.cpp, строка 48 · function

```
void FDMXProtocolArtNetPollPacket::Serialize(FArchive & Ar)
```

AST · строки 48–56

```
50 Вызывает Ar.Serialize((void*)ID, ARTNET_STRING_SIZE)
51 Операция — Ar << OpCode
52 Операция — Ar << VerH
53 Операция — Ar << Ver
54 Операция — Ar << TalkToMe
55 Операция — Ar << Priority
```

<a id="sym-874208"></a>

## FDMXProtocolArtNetPacketReply::Serialize

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/Packets/DMXProtocolArtNetPackets.cpp, строка 58 · function

```
void FDMXProtocolArtNetPacketReply::Serialize(FArchive & Ar)
```

AST · строки 58–92

```
60 Вызывает Ar.Serialize((void*)ID, ARTNET_STRING_SIZE)
61 Операция — Ar << OpCode
62 Вызывает Ar.Serialize((void*)Ip, sizeof(Ip))
63 Операция — Ar << Port
64 Операция — Ar << Version
65 Операция — Ar << NetAddress
66 Операция — Ar << SubnetAddress
67 Операция — Ar << Oem
68 Операция — Ar << Ubea
69 Операция — Ar << Status1
70 Операция — Ar << EstaId
71 Вызывает Ar.Serialize((void*)ShortName, ARTNET_SHORT_NAME_LENGTH)
72 Вызывает Ar.Serialize((void*)LongName, ARTNET_LONG_NAME_LENGTH)
73 Вызывает Ar.Serialize((void*)NodeReport, ARTNET_REPORT_LENGTH)
74 Вызывает Ar.Serialize((void*)NumberPorts, sizeof(NumberPorts))
75 Вызывает Ar.Serialize((void*)PortTypes, ARTNET_MAX_PORTS)
76 Вызывает Ar.Serialize((void*)GoodInput, ARTNET_MAX_PORTS)
77 Вызывает Ar.Serialize((void*)GoodOutput, ARTNET_MAX_PORTS)
78 Вызывает Ar.Serialize((void*)SwIn, ARTNET_MAX_PORTS)
79 Вызывает Ar.Serialize((void*)SwOut, ARTNET_MAX_PORTS)
80 Операция — Ar << SwVideo
81 Операция — Ar << SwMacro
82 Операция — Ar << SwRemote
83 Операция — Ar << Spare1
84 Операция — Ar << Spare2
85 Операция — Ar << Spare3
86 Операция — Ar << Style
87 Вызывает Ar.Serialize((void*)Mac, sizeof(Mac))
88 Вызывает Ar.Serialize((void*)BindIp, sizeof(BindIp))
89 Операция — Ar << BindIndex
90 Операция — Ar << Status2
91 Вызывает Ar.Serialize((void*)Filler, sizeof(Filler))
```

<a id="sym-874209"></a>

## FDMXProtocolArtNetTodRequest::Pack

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/Packets/DMXProtocolArtNetPackets.cpp, строка 94 · function

```
TSharedPtr<FBufferArchive> FDMXProtocolArtNetTodRequest::Pack(const uint16 NumProperties)
```

AST · строки 94–100

```
96 Объявляет — TSharedPtr<FBufferArchive> Writer = MakeShared<FBufferArchive>();
97 Операция — *Writer << *this
99 Возвращает Writer
```

<a id="sym-874210"></a>

## FDMXProtocolArtNetTodRequest::Serialize

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/Packets/DMXProtocolArtNetPackets.cpp, строка 102 · function

```
void FDMXProtocolArtNetTodRequest::Serialize(FArchive & Ar)
```

AST · строки 102–121

```
104 Вызывает Ar.Serialize((void*)ID, ARTNET_STRING_SIZE)
105 Операция — Ar << OpCode
106 Операция — Ar << VerH
107 Операция — Ar << Ver
108 Операция — Ar << Filler1
109 Операция — Ar << Filler2
110 Операция — Ar << Spare1
111 Операция — Ar << Spare2
112 Операция — Ar << Spare3
113 Операция — Ar << Spare4
114 Операция — Ar << Spare5
115 Операция — Ar << Spare6
116 Операция — Ar << Spare7
117 Операция — Ar << Net
118 Операция — Ar << Command
119 Операция — Ar << AdCount
120 Вызывает Ar.Serialize((void*)Address, ARTNET_MAX_RDM_ADCOUNT)
```

<a id="sym-874211"></a>

## FDMXProtocolArtNetTodData::Pack

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/Packets/DMXProtocolArtNetPackets.cpp, строка 123 · function

```
TSharedPtr<FBufferArchive> FDMXProtocolArtNetTodData::Pack(const uint16 NumProperties)
```

AST · строки 123–129

```
125 Объявляет — TSharedPtr<FBufferArchive> Writer = MakeShared<FBufferArchive>();
126 Операция — *Writer << *this
128 Возвращает Writer
```

<a id="sym-874212"></a>

## FDMXProtocolArtNetTodData::Serialize

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/Packets/DMXProtocolArtNetPackets.cpp, строка 131 · function

```
void FDMXProtocolArtNetTodData::Serialize(FArchive & Ar)
```

AST · строки 131–154

```
133 Вызывает Ar.Serialize((void*)ID, ARTNET_STRING_SIZE)
134 Операция — Ar << OpCode
135 Операция — Ar << VerH
136 Операция — Ar << Ver
137 Операция — Ar << RDMVer
138 Операция — Ar << Port
139 Операция — Ar << Spare1
140 Операция — Ar << Spare2
141 Операция — Ar << Spare3
142 Операция — Ar << Spare4
143 Операция — Ar << Spare5
144 Операция — Ar << Spare6
145 Операция — Ar << Spare7
146 Операция — Ar << Net
147 Операция — Ar << CmdRes
148 Операция — Ar << Address
149 Операция — Ar << UidTotalHi
150 Операция — Ar << UidTotal
151 Операция — Ar << BlockCount
152 Операция — Ar << UidCount
153 Вызывает Ar.Serialize((void*)Tod, sizeof(Tod))
```

<a id="sym-874213"></a>

## FDMXProtocolArtNetTodControl::Pack

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/Packets/DMXProtocolArtNetPackets.cpp, строка 156 · function

```
TSharedPtr<FBufferArchive> FDMXProtocolArtNetTodControl::Pack(const uint16 NumProperties)
```

AST · строки 156–162

```
158 Объявляет — TSharedPtr<FBufferArchive> Writer = MakeShared<FBufferArchive>();
159 Операция — *Writer << *this
161 Возвращает Writer
```

<a id="sym-874214"></a>

## FDMXProtocolArtNetTodControl::Serialize

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/Packets/DMXProtocolArtNetPackets.cpp, строка 164 · function

```
void FDMXProtocolArtNetTodControl::Serialize(FArchive & Ar)
```

AST · строки 164–182

```
166 Вызывает Ar.Serialize((void*)ID, ARTNET_STRING_SIZE)
167 Операция — Ar << OpCode
168 Операция — Ar << VerH
169 Операция — Ar << Ver
170 Операция — Ar << Filler1
171 Операция — Ar << Filler2
172 Операция — Ar << Spare1
173 Операция — Ar << Spare2
174 Операция — Ar << Spare3
175 Операция — Ar << Spare4
176 Операция — Ar << Spare5
177 Операция — Ar << Spare6
178 Операция — Ar << Spare7
179 Операция — Ar << Net
180 Операция — Ar << Cmd
181 Операция — Ar << Address
```

<a id="sym-874215"></a>

## FDMXProtocolArtNetRDM::Pack

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/Packets/DMXProtocolArtNetPackets.cpp, строка 184 · function

```
TSharedPtr<FBufferArchive> FDMXProtocolArtNetRDM::Pack(const uint16 NumProperties)
```

AST · строки 184–190

```
186 Объявляет — TSharedPtr<FBufferArchive> Writer = MakeShared<FBufferArchive>();
187 Операция — *Writer << *this
189 Возвращает Writer
```

<a id="sym-874216"></a>

## FDMXProtocolArtNetRDM::Serialize

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/Packets/DMXProtocolArtNetPackets.cpp, строка 192 · function

```
void FDMXProtocolArtNetRDM::Serialize(FArchive & Ar)
```

AST · строки 192–211

```
194 Вызывает Ar.Serialize((void*)ID, ARTNET_STRING_SIZE)
195 Операция — Ar << OpCode
196 Операция — Ar << VerH
197 Операция — Ar << Ver
198 Операция — Ar << RdmVer
199 Операция — Ar << Filler2
200 Операция — Ar << Spare1
201 Операция — Ar << Spare2
202 Операция — Ar << Spare3
203 Операция — Ar << Spare4
204 Операция — Ar << Spare5
205 Операция — Ar << Spare6
206 Операция — Ar << Spare7
207 Операция — Ar << Net
208 Операция — Ar << Cmd
209 Операция — Ar << Address
210 Вызывает Ar.Serialize((void*)Data, ARTNET_MAX_RDM_DATA)
```

<a id="sym-874217"></a>

## FDMXProtocolArtNetDMXPacket::Pack

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/Packets/DMXProtocolArtNetPackets.h, строка 21 · prototype

```
TSharedPtr<FBufferArchive> FDMXProtocolArtNetDMXPacket::Pack(const uint16 NumProperties)
```

[Разбор связанной реализации](symbols-0875.md#sym-874204)

Комментарий исходника

```
~ Begin IDMXProtocolPacket implementation
```

<a id="sym-874218"></a>

## FDMXProtocolArtNetDMXPacket::Serialize

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/Packets/DMXProtocolArtNetPackets.h, строка 24 · prototype

```
void FDMXProtocolArtNetDMXPacket::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0875.md#sym-874205)

<a id="sym-874219"></a>

## FDMXProtocolArtNetPollPacket::Pack

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/Packets/DMXProtocolArtNetPackets.h, строка 45 · prototype

```
TSharedPtr<FBufferArchive> FDMXProtocolArtNetPollPacket::Pack(const uint16 NumProperties)
```

[Разбор связанной реализации](symbols-0875.md#sym-874206)

Комментарий исходника

```
~ Begin IDMXProtocolPacket implementation
```

<a id="sym-874220"></a>

## FDMXProtocolArtNetPollPacket::Serialize

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/Packets/DMXProtocolArtNetPackets.h, строка 48 · prototype

```
void FDMXProtocolArtNetPollPacket::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0875.md#sym-874207)

<a id="sym-874221"></a>

## FDMXProtocolArtNetPacketReply::Serialize

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/Packets/DMXProtocolArtNetPackets.h, строка 63 · prototype

```
void FDMXProtocolArtNetPacketReply::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0875.md#sym-874208)

<a id="sym-874222"></a>

## FDMXProtocolArtNetTodRequest::Pack

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/Packets/DMXProtocolArtNetPackets.h, строка 106 · prototype

```
TSharedPtr<FBufferArchive> FDMXProtocolArtNetTodRequest::Pack(uint16)
```

[Разбор связанной реализации](symbols-0875.md#sym-874209)

Комментарий исходника

```
~ Begin IDMXProtocolPacket implementation
```

<a id="sym-874223"></a>

## FDMXProtocolArtNetTodRequest::Serialize

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/Packets/DMXProtocolArtNetPackets.h, строка 109 · prototype

```
void FDMXProtocolArtNetTodRequest::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0875.md#sym-874210)

<a id="sym-874224"></a>

## FDMXProtocolArtNetTodData::Pack

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/Packets/DMXProtocolArtNetPackets.h, строка 137 · prototype

```
TSharedPtr<FBufferArchive> FDMXProtocolArtNetTodData::Pack(const uint16 NumProperties)
```

[Разбор связанной реализации](symbols-0875.md#sym-874211)

Комментарий исходника

```
~ Begin IDMXProtocolPacket implementation
```

<a id="sym-874225"></a>

## FDMXProtocolArtNetTodData::Serialize

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/Packets/DMXProtocolArtNetPackets.h, строка 140 · prototype

```
void FDMXProtocolArtNetTodData::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0875.md#sym-874212)

<a id="sym-874226"></a>

## FDMXProtocolArtNetTodControl::Pack

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/Packets/DMXProtocolArtNetPackets.h, строка 176 · prototype

```
TSharedPtr<FBufferArchive> FDMXProtocolArtNetTodControl::Pack(const uint16 NumProperties)
```

[Разбор связанной реализации](symbols-0875.md#sym-874213)

Комментарий исходника

```
~ Begin IDMXProtocolPacket implementation
```

<a id="sym-874227"></a>

## FDMXProtocolArtNetTodControl::Serialize

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/Packets/DMXProtocolArtNetPackets.h, строка 179 · prototype

```
void FDMXProtocolArtNetTodControl::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0875.md#sym-874214)

<a id="sym-874228"></a>

## FDMXProtocolArtNetRDM::Pack

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/Packets/DMXProtocolArtNetPackets.h, строка 206 · prototype

```
TSharedPtr<FBufferArchive> FDMXProtocolArtNetRDM::Pack(const uint16 NumProperties)
```

[Разбор связанной реализации](symbols-0875.md#sym-874215)

Комментарий исходника

```
~ Begin IDMXProtocolPacket implementation
```

<a id="sym-874229"></a>

## FDMXProtocolArtNetRDM::Serialize

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Private/Packets/DMXProtocolArtNetPackets.h, строка 209 · prototype

```
void FDMXProtocolArtNetRDM::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0875.md#sym-874216)

<a id="sym-874230"></a>

## FDMXProtocolFactoryArtNet::CreateProtocol

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Public/DMXProtocolArtNetModule.h, строка 19 · prototype

```
IDMXProtocolPtr FDMXProtocolFactoryArtNet::CreateProtocol(const FName & ProtocolName)
```

[Разбор связанной реализации](symbols-0875.md#sym-874120)

<a id="sym-874231"></a>

## FDMXProtocolArtNetModule::StartupModule

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Public/DMXProtocolArtNetModule.h, строка 39 · prototype

```
void FDMXProtocolArtNetModule::StartupModule()
```

[Разбор связанной реализации](symbols-0875.md#sym-874121)

Комментарий исходника

```
~ Begin IModuleInterface implementation
```

<a id="sym-874232"></a>

## FDMXProtocolArtNetModule::ShutdownModule

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Public/DMXProtocolArtNetModule.h, строка 40 · prototype

```
void FDMXProtocolArtNetModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0875.md#sym-874122)

<a id="sym-874233"></a>

## FDMXProtocolArtNetModule::Get

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Public/DMXProtocolArtNetModule.h, строка 44 · prototype

```
FDMXProtocolArtNetModule & FDMXProtocolArtNetModule::Get()
```

[Разбор связанной реализации](symbols-0875.md#sym-874123)

Комментарий исходника

```
Get the instance of this module.
```

<a id="sym-874234"></a>

## FDMXProtocolArtNetModule::RegisterWithProtocolModule

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Public/DMXProtocolArtNetModule.h, строка 48 · prototype

```
void FDMXProtocolArtNetModule::RegisterWithProtocolModule(TArray<FDMXProtocolRegistrationParams> & InOutProtocolRegistrationParamsArray)
```

[Разбор связанной реализации](symbols-0875.md#sym-874124)

Комментарий исходника

```
Registers the Art-Net implementation here with the Protocol Module
```

<a id="sym-874235"></a>

## FDMXProtocolArtNetModule::SendDMXCommandHandler

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Public/DMXProtocolArtNetModule.h, строка 60 · prototype

```
void FDMXProtocolArtNetModule::SendDMXCommandHandler(const TArray<FString> & Args)
```

[Разбор связанной реализации](symbols-0875.md#sym-874125)

Комментарий исходника

```
Sending DMX through console command
Command structure is DMX.ArtNet.SendDMX [UniverseID] Channel:Value Channel:Value Channel:Value ...
Example:
DMX.ArtNet.SendDMX 17 10:6 11:7 12:8 13:9
It will send the DMX to Universe 17. It could be any value from 0 to 32767
And it update the channels values for channel 10, 11, 12, 13 with values 6, 7, 8, 9
Channel could be any value from 0 to 511
Value could be any value from 0 to 255
```

<a id="sym-874236"></a>

## FDMXProtocolArtNetModule::ResetDMXSendUniverseHandler

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolArtNet/Public/DMXProtocolArtNetModule.h, строка 68 · prototype

```
void FDMXProtocolArtNetModule::ResetDMXSendUniverseHandler(const TArray<FString> & Args)
```

[Разбор связанной реализации](symbols-0875.md#sym-874126)

Комментарий исходника

```
Reset DMX through console command
Command structure is DMX.ArtNet.ResetDMXSend [UniverseID]
Example:
DMX.ArtNet.ResetDMXSend 7
```

<a id="sym-874237"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolBlueprintGraph/Private/DMXProtocolBlueprintGraphLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDMXProtocolBlueprintGraph,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-874238"></a>

## FDMXProtocolBlueprintGraphModule::StartupModule

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolBlueprintGraph/Private/DMXProtocolBlueprintGraphModule.cpp, строка 17 · function

```
void FDMXProtocolBlueprintGraphModule::StartupModule()
```

AST · строки 17–22

```
19 Записывает в DMXProtocolGraphPanelPinFactory значение MakeShared<FDMXProtocolGraphPanelPinFactory>()
21 Вызывает FEdGraphUtilities::RegisterVisualPinFactory(DMXProtocolGraphPanelPinFactory)
```

<a id="sym-874239"></a>

## FDMXProtocolBlueprintGraphModule::ShutdownModule

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolBlueprintGraph/Private/DMXProtocolBlueprintGraphModule.cpp, строка 24 · function

```
void FDMXProtocolBlueprintGraphModule::ShutdownModule()
```

AST · строки 24–40

```
26 Вызывает FEdGraphUtilities::UnregisterVisualPinFactory(DMXProtocolGraphPanelPinFactory)
28 Если (FModuleManager::Get().IsModuleLoaded("PropertyEditor"))
30   Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
33   Перебор — for (const FName& ClassName : RegisteredClassNames)
35     Вызывает PropertyModule.UnregisterCustomClassLayout(ClassName)
38   Вызывает PropertyModule.NotifyCustomizationModuleChanged()
```

<a id="sym-874240"></a>

## FDMXProtocolBlueprintGraphModule::RegisterCustomClassLayout

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolBlueprintGraph/Private/DMXProtocolBlueprintGraphModule.cpp, строка 42 · function

```
void FDMXProtocolBlueprintGraphModule::RegisterCustomClassLayout(FName ClassName,FOnGetDetailCustomizationInstance DetailLayoutDelegate)
```

AST · строки 42–51

```
44 Вызывает check(ClassName != NAME_None)
46 Вызывает RegisteredClassNames.Add(ClassName)
48 Объявляет — static FName PropertyEditor("PropertyEditor");
49 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>(PropertyEditor);
50 Вызывает PropertyModule.RegisterCustomClassLayout(ClassName, DetailLayoutDelegate)
```

<a id="sym-874241"></a>

## FDMXProtocolGraphPanelPinFactory::CreatePin

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolBlueprintGraph/Private/DMXProtocolGraphPanelPinFactory.cpp, строка 13 · function

```
TSharedPtr<class SGraphPin> FDMXProtocolGraphPanelPinFactory::CreatePin(class UEdGraphPin * InPin) const
```

AST · строки 13–31

```
15 Если (InPin->PinType.PinCategory == UEdGraphSchema_K2::PC_Struct)
17   Если (UScriptStruct* PinStructType = Cast<UScriptStruct>(InPin->PinType.PinSubCategoryObject.Get()))
19     Если (PinStructType->IsChildOf(FDMXInputPortReference::StaticStruct()))
21       Возвращает SNew(SDMXInputPortReferenceGraphPin, InPin)
23     Иначе
23       Если (PinStructType->IsChildOf(FDMXOutputPortReference::StaticStruct()))
25         Возвращает SNew(SDMXOutputPortReferenceGraphPin, InPin)
30 Возвращает FGraphPanelPinFactory::CreatePin(InPin)
```

<a id="sym-874242"></a>

## SDMXInputPortReferenceGraphPin::Construct

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolBlueprintGraph/Private/Widgets/SDMXInputPortReferenceGraphPin.cpp, строка 15 · function

```
void SDMXInputPortReferenceGraphPin::Construct(const FArguments & InArgs,UEdGraphPin * InGraphPinObj)
```

AST · строки 15–18

```
17 Вызывает SGraphPin::Construct(SGraphPin::FArguments(), InGraphPinObj)
```

<a id="sym-874243"></a>

## SDMXInputPortReferenceGraphPin::GetDefaultValueWidget

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolBlueprintGraph/Private/Widgets/SDMXInputPortReferenceGraphPin.cpp, строка 20 · function

```
TSharedRef<SWidget> SDMXInputPortReferenceGraphPin::GetDefaultValueWidget()
```

AST · строки 20–31

```
22 Объявляет — FDMXInputPortReference InitiallySelectedPortReference = GetPinValue();
24 Записывает в PortSelector значение SNew(SDMXPortSelector) .Mode(EDMXPortSelectorMode::SelectFromAvailableInputs) .InitialSelection(InitiallySelectedPortReference.GetPortGuid()) .OnPortSelected(this, &SDMXInputPortReferenceGraphPin::OnPortSelected) .Visibility(this, &SGraphPin::GetDefaultValueVisibility)
30 Возвращает PortSelector.ToSharedRef()
```

<a id="sym-874244"></a>

## SDMXInputPortReferenceGraphPin::GetPinValue

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolBlueprintGraph/Private/Widgets/SDMXInputPortReferenceGraphPin.cpp, строка 33 · function

```
FDMXInputPortReference SDMXInputPortReferenceGraphPin::GetPinValue() const
```

AST · строки 33–44

```
35 Объявляет — FDMXInputPortReference PortReference;
37 Объявляет — const FString EntityRefStr = GraphPinObj->GetDefaultAsString();
38 Если (!EntityRefStr.IsEmpty())
40   Вызывает FDMXInputPortReference::StaticStruct()->ImportText(*EntityRefStr, &PortReference, nullptr, EPropertyPortFlags::PPF_None, GLog, FDMXInputPortReference::StaticStruct()->GetName())
43 Возвращает PortReference
```

<a id="sym-874245"></a>

## SDMXInputPortReferenceGraphPin::SetPinValue

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolBlueprintGraph/Private/Widgets/SDMXInputPortReferenceGraphPin.cpp, строка 46 · function

```
void SDMXInputPortReferenceGraphPin::SetPinValue(const FDMXInputPortReference & InputPortReference,bool bMarkAsModified) const
```

AST · строки 46–57

```
48 Если (GraphPinObj->IsPendingKill())
50   Завершает вызов без значения
53 Объявляет — FString ValueString;
54 Вызывает FDMXInputPortReference::StaticStruct()->ExportText(ValueString, &InputPortReference, nullptr, nullptr, EPropertyPortFlags::PPF_None, nullptr)
56 Вызывает GraphPinObj->GetSchema()->TrySetDefaultValue(*GraphPinObj, ValueString, bMarkAsModified)
```

<a id="sym-874246"></a>

## SDMXInputPortReferenceGraphPin::OnPortSelected

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolBlueprintGraph/Private/Widgets/SDMXInputPortReferenceGraphPin.cpp, строка 59 · function

```
void SDMXInputPortReferenceGraphPin::OnPortSelected() const
```

AST · строки 59–85

```
61 Если (PortSelector.IsValid())
63   Объявляет — const FScopedTransaction Transaction(LOCTEXT("ChangeObjectPinValue", "Select DMX Port"));
64   Вызывает GraphPinObj->Modify()
66   Объявляет — const FGuid& PortGuid = [this]() { if (FDMXInputPortSharedPtr SelectedInputPort = PortSelector->GetSelectedInputPort()) { return SelectedInputPort->GetPortGuid(); } else if (FDMXOutputPortSharedPtr SelectedOutputPort = PortSelector->GetSelectedOutputPort()) { return SelectedOutputPort->GetPortGuid(); } return FGuid::NewGuid(); }();
80   Объявляет — FDMXInputPortReference PortReference(PortGuid, true);
82   Объявляет — constexpr bool bMarkAsModified = true;
83   Вызывает SetPinValue(PortReference, bMarkAsModified)
```

<a id="sym-874247"></a>

## SDMXInputPortReferenceGraphPin::OnPortSelected::__anon95d935c00102

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolBlueprintGraph/Private/Widgets/SDMXInputPortReferenceGraphPin.cpp, строка 66 · function

```
SDMXInputPortReferenceGraphPin::OnPortSelected::__anon95d935c00102()
```

Лямбда AST · строки 66–77

```
66 Захват лямбды — [this]
67 Если (FDMXInputPortSharedPtr SelectedInputPort = PortSelector->GetSelectedInputPort())
69   Возвращает SelectedInputPort->GetPortGuid()
71 Иначе
71   Если (FDMXOutputPortSharedPtr SelectedOutputPort = PortSelector->GetSelectedOutputPort())
73     Возвращает SelectedOutputPort->GetPortGuid()
76 Возвращает FGuid::NewGuid()
```

<a id="sym-874248"></a>

## SDMXInputPortReferenceGraphPin::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolBlueprintGraph/Private/Widgets/SDMXInputPortReferenceGraphPin.h, строка 17 · function

```
SDMXInputPortReferenceGraphPin::SLATE_BEGIN_ARGS(SDMXInputPortReferenceGraphPin)
```

AST · строки 17–18

```
18 Пустое тело функции.
```

<a id="sym-874249"></a>

## SDMXInputPortReferenceGraphPin::SLATE_END_ARGS

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolBlueprintGraph/Private/Widgets/SDMXInputPortReferenceGraphPin.h, строка 20 · prototype

```
SDMXInputPortReferenceGraphPin::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-874250"></a>

## SDMXInputPortReferenceGraphPin::GetDefaultValueWidget

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolBlueprintGraph/Private/Widgets/SDMXInputPortReferenceGraphPin.h, строка 26 · prototype

```
TSharedRef<SWidget> SDMXInputPortReferenceGraphPin::GetDefaultValueWidget()
```

[Разбор связанной реализации](symbols-0875.md#sym-874243)

Комментарий исходника

```
~ Begin SGraphPin Interface
```

<a id="sym-874251"></a>

## SDMXInputPortReferenceGraphPin::OnPortSelected

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolBlueprintGraph/Private/Widgets/SDMXInputPortReferenceGraphPin.h, строка 30 · prototype

```
void SDMXInputPortReferenceGraphPin::OnPortSelected() const
```

[Разбор связанной реализации](symbols-0875.md#sym-874246)

<a id="sym-874252"></a>

## SDMXInputPortReferenceGraphPin::GetPinValue

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolBlueprintGraph/Private/Widgets/SDMXInputPortReferenceGraphPin.h, строка 32 · prototype

```
FDMXInputPortReference SDMXInputPortReferenceGraphPin::GetPinValue() const
```

[Разбор связанной реализации](symbols-0875.md#sym-874244)

<a id="sym-874253"></a>

## SDMXInputPortReferenceGraphPin::SetPinValue

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolBlueprintGraph/Private/Widgets/SDMXInputPortReferenceGraphPin.h, строка 34 · prototype

```
void SDMXInputPortReferenceGraphPin::SetPinValue(const FDMXInputPortReference & InputPortReference,bool bMarkAsModified) const
```

[Разбор связанной реализации](symbols-0875.md#sym-874245)

<a id="sym-874254"></a>

## SDMXOutputPortReferenceGraphPin::Construct

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolBlueprintGraph/Private/Widgets/SDMXOutputPortReferenceGraphPin.cpp, строка 15 · function

```
void SDMXOutputPortReferenceGraphPin::Construct(const FArguments & InArgs,UEdGraphPin * InGraphPinObj)
```

AST · строки 15–18

```
17 Вызывает SGraphPin::Construct(SGraphPin::FArguments(), InGraphPinObj)
```

<a id="sym-874255"></a>

## SDMXOutputPortReferenceGraphPin::GetDefaultValueWidget

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolBlueprintGraph/Private/Widgets/SDMXOutputPortReferenceGraphPin.cpp, строка 20 · function

```
TSharedRef<SWidget> SDMXOutputPortReferenceGraphPin::GetDefaultValueWidget()
```

AST · строки 20–31

```
22 Объявляет — FDMXOutputPortReference InitiallySelectedPortReference = GetPinValue();
24 Записывает в PortSelector значение SNew(SDMXPortSelector) .Mode(EDMXPortSelectorMode::SelectFromAvailableOutputs) .InitialSelection(InitiallySelectedPortReference.GetPortGuid()) .OnPortSelected(this, &SDMXOutputPortReferenceGraphPin::OnPortSelected) .Visibility(this, &SGraphPin::GetDefaultValueVisibility)
30 Возвращает PortSelector.ToSharedRef()
```

<a id="sym-874256"></a>

## SDMXOutputPortReferenceGraphPin::GetPinValue

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolBlueprintGraph/Private/Widgets/SDMXOutputPortReferenceGraphPin.cpp, строка 33 · function

```
FDMXOutputPortReference SDMXOutputPortReferenceGraphPin::GetPinValue() const
```

AST · строки 33–44

```
35 Объявляет — FDMXOutputPortReference PortReference;
37 Объявляет — const FString EntityRefStr = GraphPinObj->GetDefaultAsString();
38 Если (!EntityRefStr.IsEmpty())
40   Вызывает FDMXOutputPortReference::StaticStruct()->ImportText(*EntityRefStr, &PortReference, nullptr, EPropertyPortFlags::PPF_None, GLog, FDMXOutputPortReference::StaticStruct()->GetName())
43 Возвращает PortReference
```

<a id="sym-874257"></a>

## SDMXOutputPortReferenceGraphPin::SetPinValue

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolBlueprintGraph/Private/Widgets/SDMXOutputPortReferenceGraphPin.cpp, строка 46 · function

```
void SDMXOutputPortReferenceGraphPin::SetPinValue(const FDMXOutputPortReference & OutputPortReference,bool bMarkAsModified) const
```

AST · строки 46–57

```
48 Если (GraphPinObj->IsPendingKill())
50   Завершает вызов без значения
53 Объявляет — FString ValueString;
54 Вызывает FDMXOutputPortReference::StaticStruct()->ExportText(ValueString, &OutputPortReference, nullptr, nullptr, EPropertyPortFlags::PPF_None, nullptr)
56 Вызывает GraphPinObj->GetSchema()->TrySetDefaultValue(*GraphPinObj, ValueString, bMarkAsModified)
```

<a id="sym-874258"></a>

## SDMXOutputPortReferenceGraphPin::OnPortSelected

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolBlueprintGraph/Private/Widgets/SDMXOutputPortReferenceGraphPin.cpp, строка 59 · function

```
void SDMXOutputPortReferenceGraphPin::OnPortSelected() const
```

AST · строки 59–75

```
61 Объявляет — const FScopedTransaction Transaction(LOCTEXT("ChangeObjectPinValue", "Select DMX Port"));
62 Вызывает GraphPinObj->Modify()
64 Объявляет — const FGuid& PortGuid = [this]() { if (FDMXOutputPortSharedPtr SelectedOutputPort = PortSelector->GetSelectedOutputPort()) { return SelectedOutputPort->GetPortGuid(); } return FGuid::NewGuid(); }();
73 Объявляет — const FDMXOutputPortReference PortReference(PortGuid, true);
74 Вызывает SetPinValue(PortReference)
```

<a id="sym-874259"></a>

## SDMXOutputPortReferenceGraphPin::OnPortSelected::__anon86df61410102

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolBlueprintGraph/Private/Widgets/SDMXOutputPortReferenceGraphPin.cpp, строка 64 · function

```
SDMXOutputPortReferenceGraphPin::OnPortSelected::__anon86df61410102()
```

Лямбда AST · строки 64–71

```
64 Захват лямбды — [this]
65 Если (FDMXOutputPortSharedPtr SelectedOutputPort = PortSelector->GetSelectedOutputPort())
67   Возвращает SelectedOutputPort->GetPortGuid()
70 Возвращает FGuid::NewGuid()
```

<a id="sym-874260"></a>

## SDMXOutputPortReferenceGraphPin::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolBlueprintGraph/Private/Widgets/SDMXOutputPortReferenceGraphPin.h, строка 17 · function

```
SDMXOutputPortReferenceGraphPin::SLATE_BEGIN_ARGS(SDMXOutputPortReferenceGraphPin)
```

AST · строки 17–18

```
18 Пустое тело функции.
```

<a id="sym-874261"></a>

## SDMXOutputPortReferenceGraphPin::SLATE_END_ARGS

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolBlueprintGraph/Private/Widgets/SDMXOutputPortReferenceGraphPin.h, строка 20 · prototype

```
SDMXOutputPortReferenceGraphPin::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-874262"></a>

## SDMXOutputPortReferenceGraphPin::GetDefaultValueWidget

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolBlueprintGraph/Private/Widgets/SDMXOutputPortReferenceGraphPin.h, строка 26 · prototype

```
TSharedRef<SWidget> SDMXOutputPortReferenceGraphPin::GetDefaultValueWidget()
```

[Разбор связанной реализации](symbols-0875.md#sym-874255)

Комментарий исходника

```
~ Begin SGraphPin Interface
```

<a id="sym-874263"></a>

## SDMXOutputPortReferenceGraphPin::OnPortSelected

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolBlueprintGraph/Private/Widgets/SDMXOutputPortReferenceGraphPin.h, строка 30 · prototype

```
void SDMXOutputPortReferenceGraphPin::OnPortSelected() const
```

[Разбор связанной реализации](symbols-0875.md#sym-874258)

<a id="sym-874264"></a>

## SDMXOutputPortReferenceGraphPin::GetPinValue

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolBlueprintGraph/Private/Widgets/SDMXOutputPortReferenceGraphPin.h, строка 32 · prototype

```
FDMXOutputPortReference SDMXOutputPortReferenceGraphPin::GetPinValue() const
```

[Разбор связанной реализации](symbols-0875.md#sym-874256)

<a id="sym-874265"></a>

## SDMXOutputPortReferenceGraphPin::SetPinValue

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolBlueprintGraph/Private/Widgets/SDMXOutputPortReferenceGraphPin.h, строка 34 · prototype

```
void SDMXOutputPortReferenceGraphPin::SetPinValue(const FDMXOutputPortReference & OutputPortReference,bool bMarkAsModified=true) const
```

[Разбор связанной реализации](symbols-0875.md#sym-874257)

<a id="sym-874266"></a>

## FDMXProtocolBlueprintGraphModule::StartupModule

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolBlueprintGraph/Public/DMXProtocolBlueprintGraphModule.h, строка 19 · prototype

```
void FDMXProtocolBlueprintGraphModule::StartupModule()
```

[Разбор связанной реализации](symbols-0875.md#sym-874238)

Комментарий исходника

```
~ Begin IModuleInterface implementation
```

<a id="sym-874267"></a>

## FDMXProtocolBlueprintGraphModule::ShutdownModule

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolBlueprintGraph/Public/DMXProtocolBlueprintGraphModule.h, строка 21 · prototype

```
void FDMXProtocolBlueprintGraphModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0875.md#sym-874239)

<a id="sym-874268"></a>

## FDMXProtocolBlueprintGraphModule::Get

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolBlueprintGraph/Public/DMXProtocolBlueprintGraphModule.h, строка 25 · function

```
FDMXProtocolBlueprintGraphModule & FDMXProtocolBlueprintGraphModule::Get()
```

Границы Ctags · строки 25–28

```
27 Возвращает FModuleManager::LoadModuleChecked< FDMXProtocolBlueprintGraphModule >("DMXProtocolBlueprintGraphModule")
```

<a id="sym-874269"></a>

## FDMXProtocolBlueprintGraphModule::IsAvailable

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolBlueprintGraph/Public/DMXProtocolBlueprintGraphModule.h, строка 30 · function

```
bool FDMXProtocolBlueprintGraphModule::IsAvailable()
```

AST · строки 30–33

```
32 Возвращает FModuleManager::Get().IsModuleLoaded( "IDMXProtocolBlueprintGraphModule" )
```

<a id="sym-874270"></a>

## FDMXProtocolBlueprintGraphModule::RegisterCustomClassLayout

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolBlueprintGraph/Public/DMXProtocolBlueprintGraphModule.h, строка 42 · prototype

```
void FDMXProtocolBlueprintGraphModule::RegisterCustomClassLayout(FName ClassName,FOnGetDetailCustomizationInstance DetailLayoutDelegate)
```

[Разбор связанной реализации](symbols-0875.md#sym-874240)

Комментарий исходника

```
Registers a custom class

@param ClassName				The class name to register for property customization
@param DetailLayoutDelegate	The delegate to call to get the custom detail layout instance
```

<a id="sym-874271"></a>

## FDMXProtocolGraphPanelPinFactory::CreatePin

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolBlueprintGraph/Public/DMXProtocolGraphPanelPinFactory.h, строка 12 · prototype

```
TSharedPtr<class SGraphPin> FDMXProtocolGraphPanelPinFactory::CreatePin(class UEdGraphPin * InPin) const
```

[Разбор связанной реализации](symbols-0875.md#sym-874241)

Комментарий исходника

```
~ Begin FGraphPanelPinFactory implementation
```

<a id="sym-874272"></a>

## FDMXProtocolEditorModule::StartupModule

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DMXProtocolEditorModule.cpp, строка 22 · function

```
void FDMXProtocolEditorModule::StartupModule()
```

AST · строки 22–25

```
24 Вызывает FCoreDelegates::GetOnPostEngineInit().AddRaw(this, &FDMXProtocolEditorModule::RegisterDetailsCustomizations)
```

<a id="sym-874273"></a>

## FDMXProtocolEditorModule::ShutdownModule

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DMXProtocolEditorModule.cpp, строка 27 · function

```
void FDMXProtocolEditorModule::ShutdownModule()
```

AST · строки 27–32

```
29 Вызывает FCoreDelegates::GetOnPostEngineInit().RemoveAll(this)
31 Вызывает UnregisterDetailsCustomizations()
```

<a id="sym-874274"></a>

## FDMXProtocolEditorModule::Get

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DMXProtocolEditorModule.cpp, строка 34 · function

```
FDMXProtocolEditorModule & FDMXProtocolEditorModule::Get()
```

Границы Ctags · строки 34–37

```
36 Возвращает FModuleManager::GetModuleChecked<FDMXProtocolEditorModule>("DMXProtocolEditor")
```

<a id="sym-874275"></a>

## FDMXProtocolEditorModule::RegisterDetailsCustomizations

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DMXProtocolEditorModule.cpp, строка 39 · function

```
void FDMXProtocolEditorModule::RegisterDetailsCustomizations()
```

AST · строки 39–52

```
41 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
43 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout(FDMXInputPortConfig::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FDMXInputPortConfigCustomization::MakeInstance))
44 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout(FDMXOutputPortConfig::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FDMXOutputPortConfigCustomization::MakeInstance))
46 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout(FDMXOutputPortDestinationAddress::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FDMXOutputPortDestinationAddressCustomization::MakeInstance))
48 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout(FDMXInputPortReference::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FDMXInputPortReferenceCustomization::MakeInstance))
49 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout(FDMXOutputPortReference::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FDMXOutputPortReferenceCustomization::MakeInstance))
51 Вызывает PropertyModule.NotifyCustomizationModuleChanged()
```

<a id="sym-874276"></a>

## FDMXProtocolEditorModule::UnregisterDetailsCustomizations

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DMXProtocolEditorModule.cpp, строка 54 · function

```
void FDMXProtocolEditorModule::UnregisterDetailsCustomizations()
```

AST · строки 54–68

```
56 Если (UObjectInitialized() && FModuleManager::Get().IsModuleLoaded(TEXT("PropertyEditor")))
58   Объявляет — FPropertyEditorModule* PropertyModule = FModuleManager::GetModulePtr<FPropertyEditorModule>("PropertyEditor");
60   Вызывает PropertyModule->UnregisterCustomPropertyTypeLayout(FDMXInputPortConfig::StaticStruct()->GetFName())
61   Вызывает PropertyModule->UnregisterCustomPropertyTypeLayout(FDMXOutputPortConfig::StaticStruct()->GetFName())
63   Вызывает PropertyModule->UnregisterCustomPropertyTypeLayout(FDMXOutputPortDestinationAddress::StaticStruct()->GetFName())
65   Вызывает PropertyModule->UnregisterCustomPropertyTypeLayout(FDMXInputPortReference::StaticStruct()->GetFName())
66   Вызывает PropertyModule->UnregisterCustomPropertyTypeLayout(FDMXOutputPortReference::StaticStruct()->GetFName())
```

<a id="sym-874277"></a>

## IMPLEMENT_MODULE

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DMXProtocolEditorModule.cpp, строка 70 · prototype

```
IMPLEMENT_MODULE(FDMXProtocolEditorModule,DMXProtocolEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-874278"></a>

## FDMXInputPortConfigCustomization::MakeInstance

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXInputPortConfigCustomization.cpp, строка 30 · function

```
TSharedRef<IPropertyTypeCustomization> FDMXInputPortConfigCustomization::MakeInstance()
```

AST · строки 30–33

```
32 Возвращает MakeShared<FDMXInputPortConfigCustomization>()
```

<a id="sym-874279"></a>

## FDMXInputPortConfigCustomization::CustomizeHeader

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXInputPortConfigCustomization.cpp, строка 35 · function

```
void FDMXInputPortConfigCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 35–44

```
37 Записывает в PropertyUtilities значение StructCustomizationUtils.GetPropertyUtilities()
39 Операция — HeaderRow .NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ]
```

<a id="sym-874280"></a>

## FDMXInputPortConfigCustomization::CustomizeChildren

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXInputPortConfigCustomization.cpp, строка 46 · function

```
void FDMXInputPortConfigCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 46–156

```
48 Если (!StructPropertyHandle->IsExpanded())
50   Вызывает StructPropertyHandle->SetExpanded(true)
54 Объявляет — uint32 NumChildren;
55 Вызывает StructPropertyHandle->GetNumChildren(NumChildren)
56 Объявляет — TMap<FName, TSharedPtr< IPropertyHandle>> PropertyHandles;
57 Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex)
59   Объявляет — TSharedRef<IPropertyHandle> ChildHandle = StructPropertyHandle->GetChildHandle(ChildIndex).ToSharedRef();
60   Объявляет — const FName PropertyName = ChildHandle->GetProperty()->GetFName();
62   Вызывает PropertyHandles.Add(PropertyName, ChildHandle)
66 Записывает в ProtocolNameHandle значение PropertyHandles.FindChecked(FDMXInputPortConfig::GetProtocolNamePropertyNameChecked())
67 Записывает в CommunicationTypeHandle значение PropertyHandles.FindChecked(FDMXInputPortConfig::GetCommunicationTypePropertyNameChecked())
68 Записывает в AutoCompleteDeviceAddressEnabledHandle значение PropertyHandles.FindChecked(FDMXInputPortConfig::GetAutoCompleteDeviceAddressEnabledPropertyNameChecked())
69 Записывает в AutoCompleteDeviceAddressHandle значение PropertyHandles.FindChecked(FDMXInputPortConfig::GetAutoCompleteDeviceAddressPropertyNameChecked())
70 Записывает в DeviceAddressHandle значение PropertyHandles.FindChecked(FDMXInputPortConfig::GetDeviceAddressPropertyNameChecked())
71 Записывает в LocalUniverseStartHandle значение PropertyHandles.FindChecked(FDMXInputPortConfig::GetLocalUniverseStartPropertyNameChecked())
72 Записывает в ExternUniverseStartHandle значение PropertyHandles.FindChecked(FDMXInputPortConfig::GetExternUniverseStartPropertyNameChecked())
73 Записывает в IsExternUniverseStartEditableHandle значение PropertyHandles.FindChecked(FDMXInputPortConfig::GetIsExternUnivereStartEditablePropertyNameChecked())
74 Записывает в PortGuidHandle значение PropertyHandles.FindChecked(FDMXInputPortConfig::GetPortGuidPropertyNameChecked())
77 Вызывает AutoCompleteDeviceAddressHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FDMXInputPortConfigCustomization::UpdateAutoCompleteDeviceAddressTextBox))
78 Вызывает LocalUniverseStartHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FDMXInputPortConfigCustomization::OnLocalUniverseStartChanged))
79 Вызывает IsExternUniverseStartEditableHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FDMXInputPortConfigCustomization::OnIsExternUniverseStartEditableChanged))
82 Если (!GetPortGuid().IsValid())
84   Операция — ChildBuilder.AddCustomRow(LOCTEXT("InvalidPortConfigSearchString", "Invalid")) .WholeRowContent() [ SNew(STextBlock) .Text(LOCTEXT("InvalidPortConfigText", "Invalid Port Guid. Cannot utilize this port.")) ]
91   Завершает вызов без значения
95 Цикл — for (auto Iter(PropertyHandles.CreateConstIterator()); Iter; ++Iter)
98   Если (Iter.Value() == PortGuidHandle)
100     Переходит к следующей итерации — continue;
105   Если (Iter.Value() == AutoCompleteDeviceAddressEnabledHandle || Iter.Value() == IsExternUniverseStartEditableHandle)
108     Переходит к следующей итерации — continue;
112   Объявляет — IDetailPropertyRow& PropertyRow = ChildBuilder.AddProperty(Iter.Value().ToSharedRef());
114   Если (Iter.Value() == ProtocolNameHandle)
116     Вызывает GenerateProtocolNameRow(PropertyRow)
118   Иначе
118     Если (Iter.Value() == CommunicationTypeHandle)
120       Вызывает GenerateCommunicationTypeRow(PropertyRow)
122     Иначе
122       Если (Iter.Value() == AutoCompleteDeviceAddressHandle)
124         Вызывает GenerateAutoCompleteDeviceAddressRow(PropertyRow)
126       Иначе
126         Если (Iter.Value() == DeviceAddressHandle)
128           Вызывает GenerateDeviceAddressRow(PropertyRow)
130         Иначе
130           Если (Iter.Value() == ExternUniverseStartHandle)
132             Вызывает GenerateExternUniverseStartRow(PropertyRow)
134           Иначе
134             Если (Iter.Key() == FDMXInputPortConfig::GetPriorityStrategyPropertyNameChecked())
137               Вызывает PropertyRow.Visibility(TAttribute<EVisibility>::CreateLambda([this] { const bool bPriorityStrategyIsVisible = GetProtocol().IsValid() && GetProtocol()->SupportsPrioritySettings(); return bPriorityStrategyIsVisible ? EVisibility::Visible : EVisibility::Collapsed; }))
145             Иначе
145               Если (Iter.Key() == FDMXInputPortConfig::GetPriorityPropertyNameChecked())
147                 Вызывает PropertyRow.Visibility(TAttribute<EVisibility>::CreateLambda([this] { const bool bPriorityIsVisible = GetProtocol().IsValid() && GetProtocol()->SupportsPrioritySettings(); return bPriorityIsVisible ? EVisibility::Visible : EVisibility::Collapsed; }))
```

<a id="sym-874281"></a>

## FDMXInputPortConfigCustomization::CustomizeChildren::__anon1a21ff6f0102

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXInputPortConfigCustomization.cpp, строка 138 · function

```
FDMXInputPortConfigCustomization::CustomizeChildren::__anon1a21ff6f0102
```

Лямбда AST · строки 138–143

```
137 Захват лямбды — [this]
139 Объявляет — const bool bPriorityStrategyIsVisible = GetProtocol().IsValid() && GetProtocol()->SupportsPrioritySettings();
140 Возвращает bPriorityStrategyIsVisible ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-874282"></a>

## FDMXInputPortConfigCustomization::CustomizeChildren::__anon1a21ff6f0202

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXInputPortConfigCustomization.cpp, строка 148 · function

```
FDMXInputPortConfigCustomization::CustomizeChildren::__anon1a21ff6f0202
```

Лямбда AST · строки 148–153

```
147 Захват лямбды — [this]
149 Объявляет — const bool bPriorityIsVisible = GetProtocol().IsValid() && GetProtocol()->SupportsPrioritySettings();
150 Возвращает bPriorityIsVisible ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-874283"></a>

## FDMXInputPortConfigCustomization::GenerateProtocolNameRow

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXInputPortConfigCustomization.cpp, строка 158 · function

```
void FDMXInputPortConfigCustomization::GenerateProtocolNameRow(IDetailPropertyRow & PropertyRow)
```

AST · строки 158–188

```
161 Объявляет — TSharedPtr<SWidget> NameWidget;
162 Объявляет — TSharedPtr<SWidget> ValueWidget;
163 Объявляет — FDetailWidgetRow Row;
164 Вызывает PropertyRow.GetDefaultWidgets(NameWidget, ValueWidget, Row)
166 Объявляет — const FName InitialSelection = [this]() -> FName { if (const IDMXProtocolPtr& Protocol = GetProtocol()) { return Protocol->GetProtocolName(); } return NAME_None; }();
176 Операция — PropertyRow.CustomWidget() .NameContent() [ NameWidget.ToSharedRef() ] .ValueContent() [ SAssignNew(ProtocolNameComboBox, SDMXProtocolNameComboBox) .InitiallySelectedProtocolName(InitialSelection) .OnProtocolNameSelected(this, &FDMXInputPortConfigCustomization::OnProtocolNameSelected) ]
```

<a id="sym-874284"></a>

## FDMXInputPortConfigCustomization::GenerateProtocolNameRow::__anon1a21ff6f0302

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXInputPortConfigCustomization.cpp, строка 167 · function

```
FName FDMXInputPortConfigCustomization::GenerateProtocolNameRow::__anon1a21ff6f0302()
```

Лямбда AST · строки 167–174

```
166 Захват лямбды — [this]
168 Если (const IDMXProtocolPtr& Protocol = GetProtocol())
170   Возвращает Protocol->GetProtocolName()
173 Возвращает NAME_None
```

<a id="sym-874285"></a>

## FDMXInputPortConfigCustomization::GenerateCommunicationTypeRow

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXInputPortConfigCustomization.cpp, строка 190 · function

```
void FDMXInputPortConfigCustomization::GenerateCommunicationTypeRow(IDetailPropertyRow & PropertyRow)
```

AST · строки 190–220

```
193 Объявляет — const TAttribute<EVisibility> CommunicationTypeVisibilityAttribute = TAttribute<EVisibility>::CreateLambda([this] { if (CommunicationTypeComboBox.IsValid() && GetProtocol().IsValid()) { return CommunicationTypeComboBox->GetVisibility(); } return EVisibility::Collapsed; });
202 Объявляет — TSharedPtr<SWidget> NameWidget;
203 Объявляет — TSharedPtr<SWidget> ValueWidget;
204 Объявляет — FDetailWidgetRow Row;
205 Вызывает PropertyRow.GetDefaultWidgets(NameWidget, ValueWidget, Row)
207 Операция — PropertyRow.CustomWidget() .Visibility(CommunicationTypeVisibilityAttribute) .NameContent() [ NameWidget.ToSharedRef() ] .ValueContent() [ SAssignNew(CommunicationTypeComboBox, SDMXCommunicationTypeComboBox) .CommunicationTypes(GetSupportedCommunicationTypes()) .InitialCommunicationType(GetCommunicationType()) .OnCommunicationTypeSelected(this, &FDMXInputPortConfigCustomization::OnCommunicationTypeSelected) ]
```

<a id="sym-874286"></a>

## FDMXInputPortConfigCustomization::GenerateCommunicationTypeRow::__anon1a21ff6f0402

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXInputPortConfigCustomization.cpp, строка 194 · function

```
FDMXInputPortConfigCustomization::GenerateCommunicationTypeRow::__anon1a21ff6f0402
```

Лямбда AST · строки 194–200

```
193 Захват лямбды — [this]
195 Если (CommunicationTypeComboBox.IsValid() && GetProtocol().IsValid())
197   Возвращает CommunicationTypeComboBox->GetVisibility()
199 Возвращает EVisibility::Collapsed
```

<a id="sym-874287"></a>

## FDMXInputPortConfigCustomization::GenerateDeviceAddressRow

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXInputPortConfigCustomization.cpp, строка 222 · function

```
void FDMXInputPortConfigCustomization::GenerateDeviceAddressRow(IDetailPropertyRow & PropertyRow)
```

AST · строки 222–283

```
225 Объявляет — const FString InitialValue = GetIPAddress();
227 Объявляет — TSharedPtr<SWidget> NameWidget;
228 Объявляет — TSharedPtr<SWidget> ValueWidget;
229 Объявляет — FDetailWidgetRow Row;
230 Вызывает PropertyRow.GetDefaultWidgets(NameWidget, ValueWidget, Row)
235 Записывает в ValueWidget значение SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SAssignNew(IPAddressEditWidget, SDMXIPAddressEditWidget) .Visibility_Lambda([this]() { return IsAutoCompleteDeviceAddressEnabled() ? EVisibility::Collapsed : EVisibility::Visible; }) .InitialValue(InitialValue) .bShowLocalNICComboBox(true) .OnIPAddressSelected(this, &FDMXInputPortConfigCustomization::OnDeviceAddressSelected) ] + SHorizontalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SAssignNew(AutoCompletedDeviceAddressTextBlock, STextBlock) .Visibility_Lambda([this]() { return IsAutoCompleteDeviceAddressEnabled() ? EVisibility::Visible : EVisibility::Collapsed; }) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) ]
267 Вызывает UpdateAutoCompleteDeviceAddressTextBox()
269 Вызывает PropertyRow.IsEnabled(TAttribute<bool>::CreateLambda([this] { return !IsAutoCompleteDeviceAddressEnabled(); }))
274 Операция — PropertyRow.CustomWidget() .NameContent() [ NameWidget.ToSharedRef() ] .ValueContent() [ ValueWidget.ToSharedRef() ]
```

<a id="sym-874288"></a>

## FDMXInputPortConfigCustomization::GenerateDeviceAddressRow::__anon1a21ff6f0502

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXInputPortConfigCustomization.cpp, строка 244 · function

```
FDMXInputPortConfigCustomization::GenerateDeviceAddressRow::__anon1a21ff6f0502()
```

Лямбда AST · строки 244–248

```
243 Захват лямбды — [this]
245 Возвращает IsAutoCompleteDeviceAddressEnabled() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-874289"></a>

## FDMXInputPortConfigCustomization::GenerateDeviceAddressRow::__anon1a21ff6f0602

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXInputPortConfigCustomization.cpp, строка 260 · function

```
FDMXInputPortConfigCustomization::GenerateDeviceAddressRow::__anon1a21ff6f0602()
```

Лямбда AST · строки 260–264

```
259 Захват лямбды — [this]
261 Возвращает IsAutoCompleteDeviceAddressEnabled() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-874290"></a>

## FDMXInputPortConfigCustomization::GenerateDeviceAddressRow::__anon1a21ff6f0702

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXInputPortConfigCustomization.cpp, строка 270 · function

```
FDMXInputPortConfigCustomization::GenerateDeviceAddressRow::__anon1a21ff6f0702
```

Лямбда AST · строки 270–272

```
269 Захват лямбды — [this]
271 Возвращает !IsAutoCompleteDeviceAddressEnabled()
```

<a id="sym-874291"></a>

## FDMXInputPortConfigCustomization::GenerateAutoCompleteDeviceAddressRow

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXInputPortConfigCustomization.cpp, строка 285 · function

```
void FDMXInputPortConfigCustomization::GenerateAutoCompleteDeviceAddressRow(IDetailPropertyRow & PropertyRow)
```

AST · строки 285–332

```
289 Объявляет — const TSharedRef<SWidget> AutoCompleteDeviceAddressEnableldPropertyValueWidget = AutoCompleteDeviceAddressEnabledHandle->CreatePropertyValueWidget();
291 Объявляет — const TSharedRef<SWidget> AutoCompleteDeviceAddressPropertyNameWidget = AutoCompleteDeviceAddressHandle->CreatePropertyNameWidget();
292 Объявляет — const TSharedRef<SWidget> AutoCompleteDeviceAddressPropertyValueWidget = AutoCompleteDeviceAddressHandle->CreatePropertyValueWidget();
294 Вызывает AutoCompleteDeviceAddressPropertyNameWidget->SetEnabled(TAttribute<bool>::CreateLambda([this]() { return IsAutoCompleteDeviceAddressEnabled(); }))
298 Вызывает AutoCompleteDeviceAddressPropertyValueWidget->SetEnabled(TAttribute<bool>::CreateLambda([this]() { return IsAutoCompleteDeviceAddressEnabled(); }))
303 Операция — PropertyRow.CustomWidget() .NameContent() [ SNew(SHorizontalBox) // Edit Condition Toggle Checkbox + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Fill) .AutoWidth() [ AutoCompleteDeviceAddressEnableldPropertyValueWidget ] // Property Name + SHorizontalBox::Slot() .Padding(8.f, 0.f, 0.f, 0.f) .HAlign(HAlign_Left) .VAlign(VAlign_Fill) .AutoWidth() [ AutoCompleteDeviceAddressPropertyNameWidget ] ] .ValueContent() [ // Property Value AutoCompleteDeviceAddressPropertyValueWidget ]
```

<a id="sym-874292"></a>

## FDMXInputPortConfigCustomization::GenerateAutoCompleteDeviceAddressRow::__anon1a21ff6f0802

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXInputPortConfigCustomization.cpp, строка 295 · function

```
FDMXInputPortConfigCustomization::GenerateAutoCompleteDeviceAddressRow::__anon1a21ff6f0802()
```

Лямбда AST · строки 295–297

```
294 Захват лямбды — [this]
296 Возвращает IsAutoCompleteDeviceAddressEnabled()
```

<a id="sym-874293"></a>

## FDMXInputPortConfigCustomization::GenerateAutoCompleteDeviceAddressRow::__anon1a21ff6f0902

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXInputPortConfigCustomization.cpp, строка 299 · function

```
FDMXInputPortConfigCustomization::GenerateAutoCompleteDeviceAddressRow::__anon1a21ff6f0902()
```

Лямбда AST · строки 299–301

```
298 Захват лямбды — [this]
300 Возвращает IsAutoCompleteDeviceAddressEnabled()
```

<a id="sym-874294"></a>

## FDMXInputPortConfigCustomization::UpdateAutoCompleteDeviceAddressTextBox

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXInputPortConfigCustomization.cpp, строка 334 · function

```
void FDMXInputPortConfigCustomization::UpdateAutoCompleteDeviceAddressTextBox()
```

AST · строки 334–358

```
337 Если (AutoCompletedDeviceAddressTextBlock.IsValid())
339   Объявляет — FString AutoCompleteDeviceAddress;
340   Если (AutoCompleteDeviceAddressHandle->GetValue(AutoCompleteDeviceAddress) == FPropertyAccess::Success)
342     Объявляет — FString NetworkInterfaceCardIPAddress;
343     Если (FDMXProtocolUtils::FindLocalNetworkInterfaceCardIPAddress(AutoCompleteDeviceAddress, NetworkInterfaceCardIPAddress))
345       Объявляет — const FText IPAddressText = FText::FromString(*NetworkInterfaceCardIPAddress);
346       Вызывает AutoCompletedDeviceAddressTextBlock->SetText(FText::Format(LOCTEXT("AutoCompletedIPAddressText", "{0} (auto-completed)"), IPAddressText))
348     Иначе
351       Объявляет — FString DeviceAddress;
352       Вызывает DeviceAddressHandle->GetValue(DeviceAddress)
353       Объявляет — const FText NoMatchForIPAddressText = FText::Format(LOCTEXT("NoRegexMatchForDeviceAddress", "No match. Using '{0}'"), FText::FromString(DeviceAddress));
354       Вызывает AutoCompletedDeviceAddressTextBlock->SetText(NoMatchForIPAddressText)
```

<a id="sym-874295"></a>

## FDMXInputPortConfigCustomization::GenerateExternUniverseStartRow

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXInputPortConfigCustomization.cpp, строка 360 · function

```
void FDMXInputPortConfigCustomization::GenerateExternUniverseStartRow(IDetailPropertyRow & PropertyRow)
```

AST · строки 360–435

```
362 Объявляет — const TAttribute<bool> CanEditExternUniverseAttribute = TAttribute<bool>::CreateLambda([this]() { bool bIsExternUniverseStartEditable; if (IsExternUniverseStartEditableHandle->GetValue(bIsExternUniverseStartEditable) == FPropertyAccess::Success) { return bIsExternUniverseStartEditable ? true : false; } return false; });
372 Объявляет — TSharedPtr<SWidget> ExternUniverseStartNameWidget;
373 Объявляет — TSharedPtr<SWidget> ExternUniverseStartValueWidget;
374 Объявляет — FDetailWidgetRow ExternUniverseStartRow;
375 Вызывает PropertyRow.GetDefaultWidgets(ExternUniverseStartNameWidget, ExternUniverseStartValueWidget, ExternUniverseStartRow)
377 Объявляет — const FText IsExternUniverseEnabledTooltip = LOCTEXT("IsExternUniverseEnabledWarningTooltip", "Remaps the range of local Universes (Num Universes from Local Universe Start) to a different set of Universes at the Protocol level.\nFor example, for Art-Net this allows to map local Universe 1 to extern Universe 0.");
379 Операция — PropertyRow.CustomWidget() .NameContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.f, 0.f, 4.f, 0.f) [ SNew(SCheckBox) .ToolTipText(IsExternUniverseEnabledTooltip) .IsChecked_Lambda([CanEditExternUniverseAttribute]() { return CanEditExternUniverseAttribute.Get() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this](ECheckBoxState NewState) { const bool bIsExternUniverseStartEditable = NewState == ECheckBoxState::Checked; IsExternUniverseStartEditableHandle->SetValue(bIsExternUniverseStartEditable); }) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .IsEnabled(CanEditExternUniverseAttribute) [ ExternUniverseStartNameWidget.ToSharedRef() ] ] ] .ValueContent() [ SNew(SHorizontalBox) .IsEnabled(CanEditExternUniverseAttribute) + SHorizontalBox::Slot() .Padding(0.f, 0.f, 4.f, 0.f) [ ExternUniverseStartValueWidget.ToSharedRef() ] + SHorizontalBox::Slot() .AutoWidth() .Padding(4.f) [ SNew(SImage) .Visibility_Lambda([CanEditExternUniverseAttribute]() { return CanEditExternUniverseAttribute.Get() ? EVisibility::Visible : EVisibility::Collapsed; }) .Image(FCoreStyle::Get().GetBrush("Icons.Warning")) .ToolTipText(IsExternUniverseEnabledTooltip) ] ]
```

<a id="sym-874296"></a>

## FDMXInputPortConfigCustomization::GenerateExternUniverseStartRow::__anon1a21ff6f0a02

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXInputPortConfigCustomization.cpp, строка 363 · function

```
FDMXInputPortConfigCustomization::GenerateExternUniverseStartRow::__anon1a21ff6f0a02()
```

Лямбда AST · строки 363–370

```
362 Захват лямбды — [this]
364 Объявляет — bool bIsExternUniverseStartEditable;
365 Если (IsExternUniverseStartEditableHandle->GetValue(bIsExternUniverseStartEditable) == FPropertyAccess::Success)
367   Возвращает bIsExternUniverseStartEditable ? true : false
369 Возвращает false
```

<a id="sym-874297"></a>

## FDMXInputPortConfigCustomization::GenerateExternUniverseStartRow::__anon1a21ff6f0b02

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXInputPortConfigCustomization.cpp, строка 391 · function

```
FDMXInputPortConfigCustomization::GenerateExternUniverseStartRow::__anon1a21ff6f0b02()
```

Лямбда AST · строки 391–393

```
390 Захват лямбды — [CanEditExternUniverseAttribute]
392 Возвращает CanEditExternUniverseAttribute.Get() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-874298"></a>

## FDMXInputPortConfigCustomization::GenerateExternUniverseStartRow::__anon1a21ff6f0c02

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXInputPortConfigCustomization.cpp, строка 395 · function

```
FDMXInputPortConfigCustomization::GenerateExternUniverseStartRow::__anon1a21ff6f0c02(ECheckBoxState NewState)
```

Лямбда AST · строки 395–398

```
394 Захват лямбды — [this]
396 Объявляет — const bool bIsExternUniverseStartEditable = NewState == ECheckBoxState::Checked;
397 Вызывает IsExternUniverseStartEditableHandle->SetValue(bIsExternUniverseStartEditable)
```

<a id="sym-874299"></a>

## FDMXInputPortConfigCustomization::GenerateExternUniverseStartRow::__anon1a21ff6f0d02

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXInputPortConfigCustomization.cpp, строка 428 · function

```
FDMXInputPortConfigCustomization::GenerateExternUniverseStartRow::__anon1a21ff6f0d02()
```

Лямбда AST · строки 428–430

```
427 Захват лямбды — [CanEditExternUniverseAttribute]
429 Возвращает CanEditExternUniverseAttribute.Get() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-874300"></a>

## FDMXInputPortConfigCustomization::OnLocalUniverseStartChanged

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXInputPortConfigCustomization.cpp, строка 437 · function

```
void FDMXInputPortConfigCustomization::OnLocalUniverseStartChanged()
```

AST · строки 437–450

```
439 Объявляет — bool bCanEditExternUniverse;
440 Объявляет — int32 LocalUniverse;
441 Если (IsExternUniverseStartEditableHandle->GetValue(bCanEditExternUniverse) == FPropertyAccess::Success && !bCanEditExternUniverse && LocalUniverseStartHandle->GetValue(LocalUniverse) == FPropertyAccess::Success)
445   Вызывает ExternUniverseStartHandle->NotifyPreChange()
447   Вызывает ExternUniverseStartHandle->SetValue(LocalUniverse, EPropertyValueSetFlags::InteractiveChange)
448   Вызывает ExternUniverseStartHandle->NotifyPostChange(EPropertyChangeType::Interactive)
```

<a id="sym-874301"></a>

## FDMXInputPortConfigCustomization::OnIsExternUniverseStartEditableChanged

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXInputPortConfigCustomization.cpp, строка 452 · function

```
void FDMXInputPortConfigCustomization::OnIsExternUniverseStartEditableChanged()
```

AST · строки 452–464

```
454 Объявляет — bool bCanEditExternUniverse;
455 Объявляет — int32 LocalUniverse;
456 Если (IsExternUniverseStartEditableHandle->GetValue(bCanEditExternUniverse) == FPropertyAccess::Success && !bCanEditExternUniverse && LocalUniverseStartHandle->GetValue(LocalUniverse) == FPropertyAccess::Success)
460   Вызывает ExternUniverseStartHandle->NotifyPreChange()
461   Вызывает ExternUniverseStartHandle->SetValue(LocalUniverse)
462   Вызывает ExternUniverseStartHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
```

<a id="sym-874302"></a>

## FDMXInputPortConfigCustomization::OnProtocolNameSelected

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXInputPortConfigCustomization.cpp, строка 466 · function

```
void FDMXInputPortConfigCustomization::OnProtocolNameSelected()
```

AST · строки 466–477

```
468 Объявляет — FName ProtocolName = ProtocolNameComboBox->GetSelectedProtocolName();
470 Объявляет — const FScopedTransaction Transaction(LOCTEXT("ProtocolSelected", "DMX: Selected Protocol"));
472 Вызывает ProtocolNameHandle->NotifyPreChange()
473 Вызывает ProtocolNameHandle->SetValue(ProtocolName)
474 Вызывает ProtocolNameHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
476 Вызывает PropertyUtilities->ForceRefresh()
```

<a id="sym-874303"></a>

## FDMXInputPortConfigCustomization::OnCommunicationTypeSelected

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXInputPortConfigCustomization.cpp, строка 479 · function

```
void FDMXInputPortConfigCustomization::OnCommunicationTypeSelected()
```

AST · строки 479–490

```
481 Объявляет — EDMXCommunicationType SelectedCommunicationType = CommunicationTypeComboBox->GetSelectedCommunicationType();
483 Объявляет — const FScopedTransaction Transaction(LOCTEXT("CommunicationTypeSelected", "DMX: Selected Communication Type"));
485 Вызывает CommunicationTypeHandle->NotifyPreChange()
486 Вызывает CommunicationTypeHandle->SetValue(static_cast<uint8>(SelectedCommunicationType))
487 Вызывает CommunicationTypeHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
489 Вызывает PropertyUtilities->ForceRefresh()
```

<a id="sym-874304"></a>

## FDMXInputPortConfigCustomization::OnDeviceAddressSelected

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXInputPortConfigCustomization.cpp, строка 492 · function

```
void FDMXInputPortConfigCustomization::OnDeviceAddressSelected()
```

AST · строки 492–501

```
494 Объявляет — FString SelectedIP = IPAddressEditWidget->GetSelectedIPAddress();
496 Объявляет — const FScopedTransaction Transaction(LOCTEXT("IPAddressSelected", "DMX: Selected IP Address"));
498 Вызывает DeviceAddressHandle->NotifyPreChange()
499 Вызывает ensure(DeviceAddressHandle->SetValue(SelectedIP) == FPropertyAccess::Success)
500 Вызывает DeviceAddressHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
```

<a id="sym-874305"></a>

## FDMXInputPortConfigCustomization::GetProtocol

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXInputPortConfigCustomization.cpp, строка 503 · function

```
IDMXProtocolPtr FDMXInputPortConfigCustomization::GetProtocol() const
```

AST · строки 503–511

```
505 Объявляет — FName ProtocolName;
506 Вызывает ProtocolNameHandle->GetValue(ProtocolName)
508 Объявляет — IDMXProtocolPtr Protocol = IDMXProtocol::Get(ProtocolName);
510 Возвращает Protocol
```

<a id="sym-874306"></a>

## FDMXInputPortConfigCustomization::GetPortGuid

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXInputPortConfigCustomization.cpp, строка 513 · function

```
FGuid FDMXInputPortConfigCustomization::GetPortGuid() const
```

AST · строки 513–529

```
515 Объявляет — TArray<void*> RawData;
516 Вызывает PortGuidHandle->AccessRawData(RawData)
519 Если (ensureMsgf(RawData.Num() == 1, TEXT("Using port config in ways that would enable multiediting is not supported.")))
521   Объявляет — const FGuid* PortGuidPtr = reinterpret_cast<FGuid*>(RawData[0]);
522   Если (PortGuidPtr && PortGuidPtr->IsValid())
524     Возвращает *PortGuidPtr
528 Возвращает FGuid()
```

<a id="sym-874307"></a>

## FDMXInputPortConfigCustomization::GetSupportedCommunicationTypes

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXInputPortConfigCustomization.cpp, строка 531 · function

```
const TArray<EDMXCommunicationType> FDMXInputPortConfigCustomization::GetSupportedCommunicationTypes() const
```

AST · строки 531–539

```
533 Если (IDMXProtocolPtr Protocol = GetProtocol())
535   Возвращает Protocol->GetInputPortCommunicationTypes()
538 Возвращает TArray<EDMXCommunicationType>()
```

<a id="sym-874308"></a>

## FDMXInputPortConfigCustomization::GetCommunicationType

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXInputPortConfigCustomization.cpp, строка 541 · function

```
EDMXCommunicationType FDMXInputPortConfigCustomization::GetCommunicationType() const
```

AST · строки 541–547

```
543 Объявляет — uint8 CommunicationType;
544 Вызывает ensure(CommunicationTypeHandle->GetValue(CommunicationType) == FPropertyAccess::Success)
546 Возвращает static_cast<EDMXCommunicationType>(CommunicationType)
```

<a id="sym-874309"></a>

## FDMXInputPortConfigCustomization::IsAutoCompleteDeviceAddressEnabled

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXInputPortConfigCustomization.cpp, строка 549 · function

```
bool FDMXInputPortConfigCustomization::IsAutoCompleteDeviceAddressEnabled() const
```

AST · строки 549–555

```
551 Объявляет — bool bAutoCompleteDeviceAddressEnabled;
552 Вызывает AutoCompleteDeviceAddressEnabledHandle->GetValue(bAutoCompleteDeviceAddressEnabled)
554 Возвращает bAutoCompleteDeviceAddressEnabled
```

<a id="sym-874310"></a>

## FDMXInputPortConfigCustomization::GetIPAddress

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXInputPortConfigCustomization.cpp, строка 557 · function

```
FString FDMXInputPortConfigCustomization::GetIPAddress() const
```

AST · строки 557–563

```
559 Объявляет — FString IPAddress;
560 Вызывает ensure(DeviceAddressHandle->GetValue(IPAddress) == FPropertyAccess::Success)
562 Возвращает IPAddress
```

<a id="sym-874311"></a>

## FDMXInputPortConfigCustomization::MakeInstance

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXInputPortConfigCustomization.h, строка 27 · prototype

```
TSharedRef<IPropertyTypeCustomization> FDMXInputPortConfigCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0875.md#sym-874278)

<a id="sym-874312"></a>

## FDMXInputPortConfigCustomization::CustomizeHeader

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXInputPortConfigCustomization.h, строка 31 · prototype

```
void FDMXInputPortConfigCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0875.md#sym-874279)

Комментарий исходника

```
~Begin IPropertyTypecustomization Interface
```

<a id="sym-874313"></a>

## FDMXInputPortConfigCustomization::CustomizeChildren

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXInputPortConfigCustomization.h, строка 32 · prototype

```
void FDMXInputPortConfigCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0875.md#sym-874280)

<a id="sym-874314"></a>

## FDMXInputPortConfigCustomization::GenerateProtocolNameRow

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXInputPortConfigCustomization.h, строка 37 · prototype

```
void FDMXInputPortConfigCustomization::GenerateProtocolNameRow(IDetailPropertyRow & PropertyRow)
```

[Разбор связанной реализации](symbols-0875.md#sym-874283)

Комментарий исходника

```
Generates the customized Protocol Name row
```

<a id="sym-874315"></a>

## FDMXInputPortConfigCustomization::GenerateCommunicationTypeRow

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXInputPortConfigCustomization.h, строка 40 · prototype

```
void FDMXInputPortConfigCustomization::GenerateCommunicationTypeRow(IDetailPropertyRow & PropertyRow)
```

[Разбор связанной реализации](symbols-0875.md#sym-874285)

Комментарий исходника

```
Generates the customized Communication Type row
```

<a id="sym-874316"></a>

## FDMXInputPortConfigCustomization::GenerateDeviceAddressRow

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXInputPortConfigCustomization.h, строка 43 · prototype

```
void FDMXInputPortConfigCustomization::GenerateDeviceAddressRow(IDetailPropertyRow & PropertyRow)
```

[Разбор связанной реализации](symbols-0875.md#sym-874287)

Комментарий исходника

```
Generates the customized Device Address row
```

<a id="sym-874317"></a>

## FDMXInputPortConfigCustomization::GenerateAutoCompleteDeviceAddressRow

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXInputPortConfigCustomization.h, строка 46 · prototype

```
void FDMXInputPortConfigCustomization::GenerateAutoCompleteDeviceAddressRow(IDetailPropertyRow & PropertyRow)
```

[Разбор связанной реализации](symbols-0875.md#sym-874291)

Комментарий исходника

```
Generates the customized Auto Complete Device Address row
```

<a id="sym-874318"></a>

## FDMXInputPortConfigCustomization::UpdateAutoCompleteDeviceAddressTextBox

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXInputPortConfigCustomization.h, строка 49 · prototype

```
void FDMXInputPortConfigCustomization::UpdateAutoCompleteDeviceAddressTextBox()
```

[Разбор связанной реализации](symbols-0875.md#sym-874294)

Комментарий исходника

```
Updates the Auto Complete Device Address Text Box
```

<a id="sym-874319"></a>

## FDMXInputPortConfigCustomization::GenerateExternUniverseStartRow

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXInputPortConfigCustomization.h, строка 52 · prototype

```
void FDMXInputPortConfigCustomization::GenerateExternUniverseStartRow(IDetailPropertyRow & PropertyRow)
```

[Разбор связанной реализации](symbols-0875.md#sym-874295)

Комментарий исходника

```
Generates the customized Extern Universe Start row
```

<a id="sym-874320"></a>

## FDMXInputPortConfigCustomization::OnLocalUniverseStartChanged

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXInputPortConfigCustomization.h, строка 55 · prototype

```
void FDMXInputPortConfigCustomization::OnLocalUniverseStartChanged()
```

[Разбор связанной реализации](symbols-0875.md#sym-874300)

Комментарий исходника

```
Called when the LocalUniverseStart property changed
```

<a id="sym-874321"></a>

## FDMXInputPortConfigCustomization::OnIsExternUniverseStartEditableChanged

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXInputPortConfigCustomization.h, строка 58 · prototype

```
void FDMXInputPortConfigCustomization::OnIsExternUniverseStartEditableChanged()
```

[Разбор связанной реализации](symbols-0875.md#sym-874301)

Комментарий исходника

```
Called when the bIsExternUniverseStartEditable property changed
```

<a id="sym-874322"></a>

## FDMXInputPortConfigCustomization::OnProtocolNameSelected

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXInputPortConfigCustomization.h, строка 61 · prototype

```
void FDMXInputPortConfigCustomization::OnProtocolNameSelected()
```

[Разбор связанной реализации](symbols-0875.md#sym-874302)

Комментарий исходника

```
Called when a Protocol Name was selected
```

<a id="sym-874323"></a>

## FDMXInputPortConfigCustomization::OnCommunicationTypeSelected

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXInputPortConfigCustomization.h, строка 64 · prototype

```
void FDMXInputPortConfigCustomization::OnCommunicationTypeSelected()
```

[Разбор связанной реализации](symbols-0875.md#sym-874303)

Комментарий исходника

```
Called when a Communication Type was selected
```

<a id="sym-874324"></a>

## FDMXInputPortConfigCustomization::OnDeviceAddressSelected

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXInputPortConfigCustomization.h, строка 67 · prototype

```
void FDMXInputPortConfigCustomization::OnDeviceAddressSelected()
```

[Разбор связанной реализации](symbols-0875.md#sym-874304)

Комментарий исходника

```
Called when a local IP Address was selected
```

<a id="sym-874325"></a>

## FDMXInputPortConfigCustomization::GetProtocol

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXInputPortConfigCustomization.h, строка 70 · prototype

```
IDMXProtocolPtr FDMXInputPortConfigCustomization::GetProtocol() const
```

[Разбор связанной реализации](symbols-0875.md#sym-874305)

Комментарий исходника

```
Gets the protocol, checks if it is valid
```

<a id="sym-874326"></a>

## FDMXInputPortConfigCustomization::GetPortGuid

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXInputPortConfigCustomization.h, строка 73 · prototype

```
FGuid FDMXInputPortConfigCustomization::GetPortGuid() const
```

[Разбор связанной реализации](symbols-0875.md#sym-874306)

Комментарий исходника

```
Helper function that gets the Guid of the edited port
```

<a id="sym-874327"></a>

## FDMXInputPortConfigCustomization::GetSupportedCommunicationTypes

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXInputPortConfigCustomization.h, строка 76 · prototype

```
const TArray<EDMXCommunicationType> FDMXInputPortConfigCustomization::GetSupportedCommunicationTypes() const
```

[Разбор связанной реализации](symbols-0875.md#sym-874307)

Комментарий исходника

```
Returns an array of supported communication types
```

<a id="sym-874328"></a>

## FDMXInputPortConfigCustomization::GetCommunicationType

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXInputPortConfigCustomization.h, строка 79 · prototype

```
EDMXCommunicationType FDMXInputPortConfigCustomization::GetCommunicationType() const
```

[Разбор связанной реализации](symbols-0875.md#sym-874308)

Комментарий исходника

```
Gets the communication type
```

<a id="sym-874329"></a>

## FDMXInputPortConfigCustomization::IsAutoCompleteDeviceAddressEnabled

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXInputPortConfigCustomization.h, строка 82 · prototype

```
bool FDMXInputPortConfigCustomization::IsAutoCompleteDeviceAddressEnabled() const
```

[Разбор связанной реализации](symbols-0875.md#sym-874309)

Комментарий исходника

```
Returns the value of the AutoCompleteDeviceAddressEnabled property
```

<a id="sym-874330"></a>

## FDMXInputPortConfigCustomization::GetIPAddress

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXInputPortConfigCustomization.h, строка 85 · prototype

```
FString FDMXInputPortConfigCustomization::GetIPAddress() const
```

[Разбор связанной реализации](symbols-0875.md#sym-874310)

Комментарий исходника

```
Gets the IP Address
```

<a id="sym-874331"></a>

## FDMXInputPortReferenceCustomization::MakeInstance

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXInputPortReferenceCustomization.cpp, строка 10 · function

```
TSharedRef<IPropertyTypeCustomization> FDMXInputPortReferenceCustomization::MakeInstance()
```

AST · строки 10–13

```
12 Возвращает MakeShared<FDMXInputPortReferenceCustomization>()
```

<a id="sym-874332"></a>

## FDMXInputPortReferenceCustomization::CustomizeHeader

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXInputPortReferenceCustomization.cpp, строка 15 · function

```
void FDMXInputPortReferenceCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

Передаёт управление FDMXPortReferenceCustomizationBase::CustomizeHeader с аргументами StructPropertyHandle, HeaderRow, StructCustomizationUtils. Сам вызов записан как отдельная инструкция.

AST · строки 15–17

```
17 Вызывает FDMXPortReferenceCustomizationBase::CustomizeHeader(StructPropertyHandle, HeaderRow, StructCustomizationUtils)
```

<a id="sym-874333"></a>

## FDMXInputPortReferenceCustomization::CustomizeChildren

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXInputPortReferenceCustomization.cpp, строка 19 · function

```
void FDMXInputPortReferenceCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 19–25

```
21 Записывает в PortGuidHandle значение StructPropertyHandle->GetChildHandle(FDMXInputPortReference::GetPortGuidPropertyName())
22 Вызывает check(PortGuidHandle.IsValid())
24 Вызывает FDMXPortReferenceCustomizationBase::CustomizeChildren(StructPropertyHandle, ChildBuilder, StructCustomizationUtils)
```

<a id="sym-874334"></a>

## FDMXInputPortReferenceCustomization::GetPortGuidHandle

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXInputPortReferenceCustomization.cpp, строка 27 · function

```
const TSharedPtr<IPropertyHandle> & FDMXInputPortReferenceCustomization::GetPortGuidHandle() const
```

Границы Ctags · строки 27–30

```
29 Возвращает PortGuidHandle
```

<a id="sym-874335"></a>

## FDMXInputPortReferenceCustomization::MakeInstance

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXInputPortReferenceCustomization.h, строка 23 · prototype

```
TSharedRef<IPropertyTypeCustomization> FDMXInputPortReferenceCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0875.md#sym-874331)

<a id="sym-874336"></a>

## FDMXInputPortReferenceCustomization::CustomizeHeader

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXInputPortReferenceCustomization.h, строка 27 · prototype

```
void FDMXInputPortReferenceCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0875.md#sym-874332)

Комментарий исходника

```
~Begin IPropertyTypecustomization Interface
```

<a id="sym-874337"></a>

## FDMXInputPortReferenceCustomization::CustomizeChildren

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXInputPortReferenceCustomization.h, строка 28 · prototype

```
void FDMXInputPortReferenceCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0875.md#sym-874333)

<a id="sym-874338"></a>

## FDMXInputPortReferenceCustomization::IsInputPort

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXInputPortReferenceCustomization.h, строка 32 · function

```
bool FDMXInputPortReferenceCustomization::IsInputPort() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 32–32

```
32 Возвращает true
```

<a id="sym-874339"></a>

## FDMXInputPortReferenceCustomization::GetPortGuidHandle

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXInputPortReferenceCustomization.h, строка 33 · prototype

```
const TSharedPtr<IPropertyHandle> & FDMXInputPortReferenceCustomization::GetPortGuidHandle() const
```

[Разбор связанной реализации](symbols-0875.md#sym-874334)

<a id="sym-874340"></a>

## FDMXOutputPortConfigCustomization::MakeInstance

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXOutputPortConfigCustomization.cpp, строка 30 · function

```
TSharedRef<IPropertyTypeCustomization> FDMXOutputPortConfigCustomization::MakeInstance()
```

AST · строки 30–33

```
32 Возвращает MakeShared<FDMXOutputPortConfigCustomization>()
```

<a id="sym-874341"></a>

## FDMXOutputPortConfigCustomization::CustomizeHeader

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXOutputPortConfigCustomization.cpp, строка 35 · function

```
void FDMXOutputPortConfigCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 35–44

```
37 Записывает в PropertyUtilities значение StructCustomizationUtils.GetPropertyUtilities()
39 Операция — HeaderRow .NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ]
```

<a id="sym-874342"></a>

## FDMXOutputPortConfigCustomization::CustomizeChildren

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXOutputPortConfigCustomization.cpp, строка 46 · function

```
void FDMXOutputPortConfigCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 46–163

```
48 Если (!StructPropertyHandle->IsExpanded())
50   Вызывает StructPropertyHandle->SetExpanded(true)
54 Объявляет — uint32 NumChildren;
55 Вызывает StructPropertyHandle->GetNumChildren(NumChildren)
56 Объявляет — TMap<FName, TSharedPtr< IPropertyHandle>> PropertyHandles;
57 Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex)
59   Объявляет — TSharedRef<IPropertyHandle> ChildHandle = StructPropertyHandle->GetChildHandle(ChildIndex).ToSharedRef();
60   Объявляет — const FName PropertyName = ChildHandle->GetProperty()->GetFName();
62   Вызывает PropertyHandles.Add(PropertyName, ChildHandle)
66 Записывает в ProtocolNameHandle значение PropertyHandles.FindChecked(FDMXOutputPortConfig::GetProtocolNamePropertyNameChecked())
67 Записывает в CommunicationTypeHandle значение PropertyHandles.FindChecked(FDMXOutputPortConfig::GetCommunicationTypePropertyNameChecked())
68 Записывает в AutoCompleteDeviceAddressEnabledHandle значение PropertyHandles.FindChecked(FDMXOutputPortConfig::GetAutoCompleteDeviceAddressEnabledPropertyNameChecked())
69 Записывает в AutoCompleteDeviceAddressHandle значение PropertyHandles.FindChecked(FDMXOutputPortConfig::GetAutoCompleteDeviceAddressPropertyNameChecked())
70 Записывает в DeviceAddressHandle значение PropertyHandles.FindChecked(FDMXOutputPortConfig::GetDeviceAddressPropertyNameChecked())
71 Записывает в DelayHandle значение PropertyHandles.FindChecked(FDMXOutputPortConfig::GetDelayPropertyNameChecked())
72 Записывает в DelayFrameRateHandle значение PropertyHandles.FindChecked(FDMXOutputPortConfig::GetDelayFrameRatePropertyNameChecked())
73 Записывает в LocalUniverseStartHandle значение PropertyHandles.FindChecked(FDMXInputPortConfig::GetLocalUniverseStartPropertyNameChecked())
74 Записывает в ExternUniverseStartHandle значение PropertyHandles.FindChecked(FDMXInputPortConfig::GetExternUniverseStartPropertyNameChecked())
75 Записывает в IsExternUniverseStartEditableHandle значение PropertyHandles.FindChecked(FDMXInputPortConfig::GetIsExternUnivereStartEditablePropertyNameChecked())
76 Записывает в PortGuidHandle значение PropertyHandles.FindChecked(FDMXOutputPortConfig::GetPortGuidPropertyNameChecked())
79 Вызывает AutoCompleteDeviceAddressHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FDMXOutputPortConfigCustomization::UpdateAutoCompleteDeviceAddressTextBox))
80 Вызывает LocalUniverseStartHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FDMXOutputPortConfigCustomization::OnLocalUniverseStartChanged))
81 Вызывает IsExternUniverseStartEditableHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FDMXOutputPortConfigCustomization::OnIsExternUniverseStartEditableChanged))
84 Если (!GetPortGuid().IsValid())
86   Операция — ChildBuilder.AddCustomRow(LOCTEXT("InvalidPortConfigSearchString", "Invalid")) .WholeRowContent() [ SNew(STextBlock) .Text(LOCTEXT("InvalidPortConfigText", "Invalid Port Guid. Cannot utilize this port.")) ]
93   Завершает вызов без значения
97 Цикл — for (auto Iter(PropertyHandles.CreateConstIterator()); Iter; ++Iter)
100   Если (Iter.Value() == PortGuidHandle || Iter.Value() == DelayFrameRateHandle)
103     Переходит к следующей итерации — continue;
108   Если (Iter.Value() == AutoCompleteDeviceAddressEnabledHandle || Iter.Value() == IsExternUniverseStartEditableHandle)
111     Переходит к следующей итерации — continue;
115   Объявляет — IDetailPropertyRow& PropertyRow = ChildBuilder.AddProperty(Iter.Value().ToSharedRef());
117   Если (Iter.Value() == ProtocolNameHandle)
119     Вызывает GenerateProtocolNameRow(PropertyRow)
121   Иначе
121     Если (Iter.Value() == CommunicationTypeHandle)
123       Вызывает GenerateCommunicationTypeRow(PropertyRow)
125     Иначе
125       Если (Iter.Value() == AutoCompleteDeviceAddressHandle)
127         Вызывает GenerateAutoCompleteDeviceAddressRow(PropertyRow)
129       Иначе
129         Если (Iter.Value() == DeviceAddressHandle)
131           Вызывает GenerateDeviceAddressRow(PropertyRow)
133         Иначе
133           Если (Iter.Value() == ExternUniverseStartHandle)
135             Вызывает GenerateExternUniverseStartRow(PropertyRow)
137           Иначе
137             Если (Iter.Key() == FDMXOutputPortConfig::GetDestinationAddressesPropertyNameChecked())
139               Вызывает UpdateDestinationAddressesVisibility()
141               Объявляет — TAttribute<EVisibility> DestinationAddressesVisibilityAttribute = TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateLambda([this]() { return DestinationAddressesVisibility; }));
146               Вызывает PropertyRow.Visibility(DestinationAddressesVisibilityAttribute)
148             Иначе
148               Если (Iter.Key() == FDMXOutputPortConfig::GetPriorityPropertyNameChecked())
150                 Объявляет — TAttribute<EVisibility> PriorityVisibilityAttribute = TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateLambda([this]() { const bool bPriorityIsVisible = GetProtocol().IsValid() && GetProtocol()->SupportsPrioritySettings(); return bPriorityIsVisible ? EVisibility::Visible : EVisibility::Collapsed; }));
156                 Вызывает PropertyRow.Visibility(PriorityVisibilityAttribute)
158               Иначе
158                 Если (Iter.Key() == FDMXOutputPortConfig::GetDelayPropertyNameChecked())
160                   Вызывает GenerateDelayRow(PropertyRow)
```

<a id="sym-874343"></a>

## FDMXOutputPortConfigCustomization::CustomizeChildren::__anonebc838300102

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXOutputPortConfigCustomization.cpp, строка 142 · function

```
FDMXOutputPortConfigCustomization::CustomizeChildren::__anonebc838300102()
```

Лямбда AST · строки 142–144

```
141 Захват лямбды — [this]
143 Возвращает DestinationAddressesVisibility
```

<a id="sym-874344"></a>

## FDMXOutputPortConfigCustomization::CustomizeChildren::__anonebc838300202

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXOutputPortConfigCustomization.cpp, строка 151 · function

```
FDMXOutputPortConfigCustomization::CustomizeChildren::__anonebc838300202()
```

Лямбда AST · строки 151–154

```
150 Захват лямбды — [this]
152 Объявляет — const bool bPriorityIsVisible = GetProtocol().IsValid() && GetProtocol()->SupportsPrioritySettings();
153 Возвращает bPriorityIsVisible ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-874345"></a>

## FDMXOutputPortConfigCustomization::GenerateProtocolNameRow

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXOutputPortConfigCustomization.cpp, строка 165 · function

```
void FDMXOutputPortConfigCustomization::GenerateProtocolNameRow(IDetailPropertyRow & PropertyRow)
```

AST · строки 165–196

```
169 Объявляет — TSharedPtr<SWidget> NameWidget;
170 Объявляет — TSharedPtr<SWidget> ValueWidget;
171 Объявляет — FDetailWidgetRow Row;
172 Вызывает PropertyRow.GetDefaultWidgets(NameWidget, ValueWidget, Row)
174 Объявляет — const FName InitialSelection = [this]() -> FName { if (const IDMXProtocolPtr& Protocol = GetProtocol()) { return Protocol->GetProtocolName(); } return NAME_None; }();
184 Операция — PropertyRow.CustomWidget() .NameContent() [ NameWidget.ToSharedRef() ] .ValueContent() [ SAssignNew(ProtocolNameComboBox, SDMXProtocolNameComboBox) .InitiallySelectedProtocolName(InitialSelection) .OnProtocolNameSelected(this, &FDMXOutputPortConfigCustomization::OnProtocolNameSelected) ]
```

<a id="sym-874346"></a>

## FDMXOutputPortConfigCustomization::GenerateProtocolNameRow::__anonebc838300302

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXOutputPortConfigCustomization.cpp, строка 175 · function

```
FName FDMXOutputPortConfigCustomization::GenerateProtocolNameRow::__anonebc838300302()
```

Лямбда AST · строки 175–182

```
174 Захват лямбды — [this]
176 Если (const IDMXProtocolPtr& Protocol = GetProtocol())
178   Возвращает Protocol->GetProtocolName()
181 Возвращает NAME_None
```

<a id="sym-874347"></a>

## FDMXOutputPortConfigCustomization::GenerateCommunicationTypeRow

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXOutputPortConfigCustomization.cpp, строка 198 · function

```
void FDMXOutputPortConfigCustomization::GenerateCommunicationTypeRow(IDetailPropertyRow & PropertyRow)
```

AST · строки 198–226

```
201 Объявляет — TSharedPtr<SWidget> NameWidget;
202 Объявляет — TSharedPtr<SWidget> ValueWidget;
203 Объявляет — FDetailWidgetRow Row;
204 Вызывает PropertyRow.GetDefaultWidgets(NameWidget, ValueWidget, Row)
206 Операция — PropertyRow.CustomWidget() .Visibility(TAttribute<EVisibility>::CreateLambda([this]() { if (CommunicationTypeComboBox.IsValid() && GetProtocol().IsValid()) { return CommunicationTypeComboBox->GetVisibility(); } return EVisibility::Collapsed; })) .NameContent() [ NameWidget.ToSharedRef() ] .ValueContent() [ SAssignNew(CommunicationTypeComboBox, SDMXCommunicationTypeComboBox) .CommunicationTypes(GetSupportedCommunicationTypes()) .InitialCommunicationType(GetCommunicationType()) .OnCommunicationTypeSelected(this, &FDMXOutputPortConfigCustomization::OnCommunicationTypeSelected) ]
```

<a id="sym-874348"></a>

## FDMXOutputPortConfigCustomization::GenerateCommunicationTypeRow::__anonebc838300402

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXOutputPortConfigCustomization.cpp, строка 208 · function

```
FDMXOutputPortConfigCustomization::GenerateCommunicationTypeRow::__anonebc838300402()
```

Лямбда AST · строки 208–214

```
207 Захват лямбды — [this]
209 Если (CommunicationTypeComboBox.IsValid() && GetProtocol().IsValid())
211   Возвращает CommunicationTypeComboBox->GetVisibility()
213 Возвращает EVisibility::Collapsed
```

<a id="sym-874349"></a>

## FDMXOutputPortConfigCustomization::GenerateDeviceAddressRow

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXOutputPortConfigCustomization.cpp, строка 228 · function

```
void FDMXOutputPortConfigCustomization::GenerateDeviceAddressRow(IDetailPropertyRow & PropertyRow)
```

AST · строки 228–289

```
231 Объявляет — FString InitialValue = GetIPAddress();
233 Объявляет — TSharedPtr<SWidget> NameWidget;
234 Объявляет — TSharedPtr<SWidget> ValueWidget;
235 Объявляет — FDetailWidgetRow Row;
236 Вызывает PropertyRow.GetDefaultWidgets(NameWidget, ValueWidget, Row)
241 Записывает в ValueWidget значение SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SAssignNew(IPAddressEditWidget, SDMXIPAddressEditWidget) .Visibility_Lambda([this]() { return IsAutoCompleteDeviceAddressEnabled() ? EVisibility::Collapsed : EVisibility::Visible; }) .InitialValue(InitialValue) .bShowLocalNICComboBox(true) .OnIPAddressSelected(this, &FDMXOutputPortConfigCustomization::OnDeviceAddressSelected) ] + SHorizontalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SAssignNew(AutoCompletedDeviceAddressTextBlock, STextBlock) .Visibility_Lambda([this]() { return IsAutoCompleteDeviceAddressEnabled() ? EVisibility::Visible : EVisibility::Collapsed; }) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) ]
273 Вызывает UpdateAutoCompleteDeviceAddressTextBox()
275 Вызывает PropertyRow.IsEnabled(TAttribute<bool>::CreateLambda([this] { return !IsAutoCompleteDeviceAddressEnabled(); }))
280 Операция — PropertyRow.CustomWidget() .NameContent() [ NameWidget.ToSharedRef() ] .ValueContent() [ ValueWidget.ToSharedRef() ]
```

<a id="sym-874350"></a>

## FDMXOutputPortConfigCustomization::GenerateDeviceAddressRow::__anonebc838300502

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXOutputPortConfigCustomization.cpp, строка 250 · function

```
FDMXOutputPortConfigCustomization::GenerateDeviceAddressRow::__anonebc838300502()
```

Лямбда AST · строки 250–254

```
249 Захват лямбды — [this]
251 Возвращает IsAutoCompleteDeviceAddressEnabled() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-874351"></a>

## FDMXOutputPortConfigCustomization::GenerateDeviceAddressRow::__anonebc838300602

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXOutputPortConfigCustomization.cpp, строка 266 · function

```
FDMXOutputPortConfigCustomization::GenerateDeviceAddressRow::__anonebc838300602()
```

Лямбда AST · строки 266–270

```
265 Захват лямбды — [this]
267 Возвращает IsAutoCompleteDeviceAddressEnabled() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-874352"></a>

## FDMXOutputPortConfigCustomization::GenerateDeviceAddressRow::__anonebc838300702

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXOutputPortConfigCustomization.cpp, строка 276 · function

```
FDMXOutputPortConfigCustomization::GenerateDeviceAddressRow::__anonebc838300702
```

Лямбда AST · строки 276–278

```
275 Захват лямбды — [this]
277 Возвращает !IsAutoCompleteDeviceAddressEnabled()
```

<a id="sym-874353"></a>

## FDMXOutputPortConfigCustomization::GenerateAutoCompleteDeviceAddressRow

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXOutputPortConfigCustomization.cpp, строка 291 · function

```
void FDMXOutputPortConfigCustomization::GenerateAutoCompleteDeviceAddressRow(IDetailPropertyRow & PropertyRow)
```

AST · строки 291–338

```
295 Объявляет — const TSharedRef<SWidget> AutoCompleteDeviceAddressEnableldPropertyValueWidget = AutoCompleteDeviceAddressEnabledHandle->CreatePropertyValueWidget();
297 Объявляет — const TSharedRef<SWidget> AutoCompleteDeviceAddressPropertyNameWidget = AutoCompleteDeviceAddressHandle->CreatePropertyNameWidget();
298 Объявляет — const TSharedRef<SWidget> AutoCompleteDeviceAddressPropertyValueWidget = AutoCompleteDeviceAddressHandle->CreatePropertyValueWidget();
300 Вызывает AutoCompleteDeviceAddressPropertyNameWidget->SetEnabled(TAttribute<bool>::CreateLambda([this]() { return IsAutoCompleteDeviceAddressEnabled(); }))
304 Вызывает AutoCompleteDeviceAddressPropertyValueWidget->SetEnabled(TAttribute<bool>::CreateLambda([this]() { return IsAutoCompleteDeviceAddressEnabled(); }))
309 Операция — PropertyRow.CustomWidget() .NameContent() [ SNew(SHorizontalBox) // Edit Condition Toggle Checkbox + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Fill) .AutoWidth() [ AutoCompleteDeviceAddressEnableldPropertyValueWidget ] // Property Name + SHorizontalBox::Slot() .Padding(8.f, 0.f, 0.f, 0.f) .HAlign(HAlign_Left) .VAlign(VAlign_Fill) .AutoWidth() [ AutoCompleteDeviceAddressPropertyNameWidget ] ] .ValueContent() [ // Property Value AutoCompleteDeviceAddressPropertyValueWidget ]
```

<a id="sym-874354"></a>

## FDMXOutputPortConfigCustomization::GenerateAutoCompleteDeviceAddressRow::__anonebc838300802

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXOutputPortConfigCustomization.cpp, строка 301 · function

```
FDMXOutputPortConfigCustomization::GenerateAutoCompleteDeviceAddressRow::__anonebc838300802()
```

Лямбда AST · строки 301–303

```
300 Захват лямбды — [this]
302 Возвращает IsAutoCompleteDeviceAddressEnabled()
```

<a id="sym-874355"></a>

## FDMXOutputPortConfigCustomization::GenerateAutoCompleteDeviceAddressRow::__anonebc838300902

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXOutputPortConfigCustomization.cpp, строка 305 · function

```
FDMXOutputPortConfigCustomization::GenerateAutoCompleteDeviceAddressRow::__anonebc838300902()
```

Лямбда AST · строки 305–307

```
304 Захват лямбды — [this]
306 Возвращает IsAutoCompleteDeviceAddressEnabled()
```

<a id="sym-874356"></a>

## FDMXOutputPortConfigCustomization::UpdateAutoCompleteDeviceAddressTextBox

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXOutputPortConfigCustomization.cpp, строка 340 · function

```
void FDMXOutputPortConfigCustomization::UpdateAutoCompleteDeviceAddressTextBox()
```

AST · строки 340–364

```
343 Если (AutoCompletedDeviceAddressTextBlock.IsValid())
345   Объявляет — FString AutoCompleteDeviceAddress;
346   Если (AutoCompleteDeviceAddressHandle->GetValue(AutoCompleteDeviceAddress) == FPropertyAccess::Success)
348     Объявляет — FString NetworkInterfaceCardIPAddress;
349     Если (FDMXProtocolUtils::FindLocalNetworkInterfaceCardIPAddress(AutoCompleteDeviceAddress, NetworkInterfaceCardIPAddress))
351       Объявляет — const FText IPAddressText = FText::FromString(*NetworkInterfaceCardIPAddress);
352       Вызывает AutoCompletedDeviceAddressTextBlock->SetText(FText::Format(LOCTEXT("AutoCompletedIPAddressText", "{0} (auto-completed)"), IPAddressText))
354     Иначе
357       Объявляет — FString DeviceAddress;
358       Вызывает DeviceAddressHandle->GetValue(DeviceAddress)
359       Объявляет — const FText NoMatchForIPAddressText = FText::Format(LOCTEXT("NoRegexMatchForDeviceAddress", "No match. Using '{0}'"), FText::FromString(DeviceAddress));
360       Вызывает AutoCompletedDeviceAddressTextBlock->SetText(NoMatchForIPAddressText)
```

<a id="sym-874357"></a>

## FDMXOutputPortConfigCustomization::GenerateExternUniverseStartRow

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXOutputPortConfigCustomization.cpp, строка 366 · function

```
void FDMXOutputPortConfigCustomization::GenerateExternUniverseStartRow(IDetailPropertyRow & PropertyRow)
```

AST · строки 366–441

```
368 Объявляет — const TAttribute<bool> CanEditExternUniverseAttribute = TAttribute<bool>::CreateLambda([this]() { bool bIsExternUniverseStartEditable; if (IsExternUniverseStartEditableHandle->GetValue(bIsExternUniverseStartEditable) == FPropertyAccess::Success) { return bIsExternUniverseStartEditable ? true : false; } return false; });
378 Объявляет — TSharedPtr<SWidget> ExternUniverseStartNameWidget;
379 Объявляет — TSharedPtr<SWidget> ExternUniverseStartValueWidget;
380 Объявляет — FDetailWidgetRow ExternUniverseStartRow;
381 Вызывает PropertyRow.GetDefaultWidgets(ExternUniverseStartNameWidget, ExternUniverseStartValueWidget, ExternUniverseStartRow)
383 Объявляет — const FText IsExternUniverseEnabledTooltip = LOCTEXT("IsExternUniverseEnabledWarningTooltip", "Remaps the range of local Universes (Num Universes from Local Universe Start) to a different set of Universes at the Protocol level.\nFor example, for Art-Net this allows to map local Universe 1 to extern Universe 0.");
385 Операция — PropertyRow.CustomWidget() .NameContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.f, 0.f, 4.f, 0.f) [ SNew(SCheckBox) .ToolTipText(IsExternUniverseEnabledTooltip) .IsChecked_Lambda([CanEditExternUniverseAttribute]() { return CanEditExternUniverseAttribute.Get() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this](ECheckBoxState NewState) { const bool bIsExternUniverseStartEditable = NewState == ECheckBoxState::Checked; IsExternUniverseStartEditableHandle->SetValue(bIsExternUniverseStartEditable); }) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .IsEnabled(CanEditExternUniverseAttribute) [ ExternUniverseStartNameWidget.ToSharedRef() ] ] ] .ValueContent() [ SNew(SHorizontalBox) .IsEnabled(CanEditExternUniverseAttribute) + SHorizontalBox::Slot() .Padding(0.f, 0.f, 4.f, 0.f) [ ExternUniverseStartValueWidget.ToSharedRef() ] + SHorizontalBox::Slot() .AutoWidth() .Padding(4.f) [ SNew(SImage) .Visibility_Lambda([CanEditExternUniverseAttribute]() { return CanEditExternUniverseAttribute.Get() ? EVisibility::Visible : EVisibility::Collapsed; }) .Image(FCoreStyle::Get().GetBrush("Icons.Warning")) .ToolTipText(IsExternUniverseEnabledTooltip) ] ]
```

<a id="sym-874358"></a>

## FDMXOutputPortConfigCustomization::GenerateExternUniverseStartRow::__anonebc838300a02

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXOutputPortConfigCustomization.cpp, строка 369 · function

```
FDMXOutputPortConfigCustomization::GenerateExternUniverseStartRow::__anonebc838300a02()
```

Лямбда AST · строки 369–376

```
368 Захват лямбды — [this]
370 Объявляет — bool bIsExternUniverseStartEditable;
371 Если (IsExternUniverseStartEditableHandle->GetValue(bIsExternUniverseStartEditable) == FPropertyAccess::Success)
373   Возвращает bIsExternUniverseStartEditable ? true : false
375 Возвращает false
```

<a id="sym-874359"></a>

## FDMXOutputPortConfigCustomization::GenerateExternUniverseStartRow::__anonebc838300b02

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXOutputPortConfigCustomization.cpp, строка 397 · function

```
FDMXOutputPortConfigCustomization::GenerateExternUniverseStartRow::__anonebc838300b02()
```

Лямбда AST · строки 397–399

```
396 Захват лямбды — [CanEditExternUniverseAttribute]
398 Возвращает CanEditExternUniverseAttribute.Get() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-874360"></a>

## FDMXOutputPortConfigCustomization::GenerateExternUniverseStartRow::__anonebc838300c02

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXOutputPortConfigCustomization.cpp, строка 401 · function

```
FDMXOutputPortConfigCustomization::GenerateExternUniverseStartRow::__anonebc838300c02(ECheckBoxState NewState)
```

Лямбда AST · строки 401–404

```
400 Захват лямбды — [this]
402 Объявляет — const bool bIsExternUniverseStartEditable = NewState == ECheckBoxState::Checked;
403 Вызывает IsExternUniverseStartEditableHandle->SetValue(bIsExternUniverseStartEditable)
```

<a id="sym-874361"></a>

## FDMXOutputPortConfigCustomization::GenerateExternUniverseStartRow::__anonebc838300d02

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXOutputPortConfigCustomization.cpp, строка 434 · function

```
FDMXOutputPortConfigCustomization::GenerateExternUniverseStartRow::__anonebc838300d02()
```

Лямбда AST · строки 434–436

```
433 Захват лямбды — [CanEditExternUniverseAttribute]
435 Возвращает CanEditExternUniverseAttribute.Get() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-874362"></a>

## FDMXOutputPortConfigCustomization::OnLocalUniverseStartChanged

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXOutputPortConfigCustomization.cpp, строка 443 · function

```
void FDMXOutputPortConfigCustomization::OnLocalUniverseStartChanged()
```

AST · строки 443–456

```
445 Объявляет — bool bCanEditExternUniverse;
446 Объявляет — int32 LocalUniverse;
447 Если (IsExternUniverseStartEditableHandle->GetValue(bCanEditExternUniverse) == FPropertyAccess::Success && !bCanEditExternUniverse && LocalUniverseStartHandle->GetValue(LocalUniverse) == FPropertyAccess::Success)
451   Вызывает ExternUniverseStartHandle->NotifyPreChange()
453   Вызывает ExternUniverseStartHandle->SetValue(LocalUniverse, EPropertyValueSetFlags::InteractiveChange)
454   Вызывает ExternUniverseStartHandle->NotifyPostChange(EPropertyChangeType::Interactive)
```

<a id="sym-874363"></a>

## FDMXOutputPortConfigCustomization::OnIsExternUniverseStartEditableChanged

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXOutputPortConfigCustomization.cpp, строка 458 · function

```
void FDMXOutputPortConfigCustomization::OnIsExternUniverseStartEditableChanged()
```

AST · строки 458–470

```
460 Объявляет — bool bCanEditExternUniverse;
461 Объявляет — int32 LocalUniverse;
462 Если (IsExternUniverseStartEditableHandle->GetValue(bCanEditExternUniverse) == FPropertyAccess::Success && !bCanEditExternUniverse && LocalUniverseStartHandle->GetValue(LocalUniverse) == FPropertyAccess::Success)
466   Вызывает ExternUniverseStartHandle->NotifyPreChange()
467   Вызывает ExternUniverseStartHandle->SetValue(LocalUniverse)
468   Вызывает ExternUniverseStartHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
```

<a id="sym-874364"></a>

## FDMXOutputPortConfigCustomization::GenerateDelayRow

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXOutputPortConfigCustomization.cpp, строка 472 · function

```
void FDMXOutputPortConfigCustomization::GenerateDelayRow(IDetailPropertyRow & PropertyRow)
```

AST · строки 472–502

```
475 Объявляет — const double InitialDelay = GetDelay();
476 Объявляет — const TArray<FFrameRate> InitialDelayFrameRates = GetDelayFrameRates();
478 Объявляет — FFrameRate InitialDelayFrameRate;
479 Если (ensureMsgf(InitialDelayFrameRates.Num() == 1, TEXT("Multi editing Output Port Configs is not supported.")))
481   Записывает в InitialDelayFrameRate значение InitialDelayFrameRates[0]
484 Объявляет — TSharedPtr<SWidget> NameWidget;
485 Объявляет — TSharedPtr<SWidget> ValueWidget;
486 Объявляет — FDetailWidgetRow Row;
487 Вызывает PropertyRow.GetDefaultWidgets(NameWidget, ValueWidget, Row)
489 Операция — PropertyRow.CustomWidget() .NameContent() [ NameWidget.ToSharedRef() ] .ValueContent() [ SAssignNew(DelayEditWidget, SDMXDelayEditWidget) .InitialDelay(InitialDelay) .InitialDelayFrameRate(InitialDelayFrameRate) .OnDelayChanged(this, &FDMXOutputPortConfigCustomization::OnDelayChanged) .OnDelayFrameRateChanged(this, &FDMXOutputPortConfigCustomization::OnDelayFrameRateChanged) ]
```

<a id="sym-874365"></a>

## FDMXOutputPortConfigCustomization::OnProtocolNameSelected

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXOutputPortConfigCustomization.cpp, строка 504 · function

```
void FDMXOutputPortConfigCustomization::OnProtocolNameSelected()
```

AST · строки 504–515

```
506 Объявляет — FName ProtocolName = ProtocolNameComboBox->GetSelectedProtocolName();
508 Объявляет — const FScopedTransaction Transaction(LOCTEXT("ProtocolSelected", "Select DMX Output Port Protocol"));
510 Вызывает ProtocolNameHandle->NotifyPreChange()
511 Вызывает ProtocolNameHandle->SetValue(ProtocolName)
512 Вызывает ProtocolNameHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
514 Вызывает PropertyUtilities->ForceRefresh()
```

<a id="sym-874366"></a>

## FDMXOutputPortConfigCustomization::OnCommunicationTypeSelected

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXOutputPortConfigCustomization.cpp, строка 517 · function

```
void FDMXOutputPortConfigCustomization::OnCommunicationTypeSelected()
```

AST · строки 517–528

```
519 Объявляет — EDMXCommunicationType SelectedCommunicationType = CommunicationTypeComboBox->GetSelectedCommunicationType();
521 Объявляет — const FScopedTransaction Transaction(LOCTEXT("CommunicationTypeSelected", "Select DMX Output Port Communication Type"));
523 Вызывает CommunicationTypeHandle->NotifyPreChange()
524 Вызывает CommunicationTypeHandle->SetValue(static_cast<uint8>(SelectedCommunicationType))
525 Вызывает CommunicationTypeHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
527 Вызывает PropertyUtilities->ForceRefresh()
```

<a id="sym-874367"></a>

## FDMXOutputPortConfigCustomization::OnDeviceAddressSelected

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXOutputPortConfigCustomization.cpp, строка 530 · function

```
void FDMXOutputPortConfigCustomization::OnDeviceAddressSelected()
```

AST · строки 530–539

```
532 Объявляет — FString SelectedIP = IPAddressEditWidget->GetSelectedIPAddress();
534 Объявляет — const FScopedTransaction Transaction(LOCTEXT("IPAddressSelected", "Selected DMX Output Port IP Address"));
536 Вызывает DeviceAddressHandle->NotifyPreChange()
537 Вызывает ensure(DeviceAddressHandle->SetValue(SelectedIP) == FPropertyAccess::Success)
538 Вызывает DeviceAddressHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
```

<a id="sym-874368"></a>

## FDMXOutputPortConfigCustomization::UpdateDestinationAddressesVisibility

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXOutputPortConfigCustomization.cpp, строка 541 · function

```
void FDMXOutputPortConfigCustomization::UpdateDestinationAddressesVisibility()
```

AST · строки 541–552

```
543 Объявляет — EDMXCommunicationType CommunicationType = GetCommunicationType();
544 Если (CommunicationType == EDMXCommunicationType::Unicast)
546   Записывает в DestinationAddressesVisibility значение EVisibility::Visible
548 Иначе
550   Записывает в DestinationAddressesVisibility значение EVisibility::Collapsed
```

<a id="sym-874369"></a>

## FDMXOutputPortConfigCustomization::OnDelayChanged

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXOutputPortConfigCustomization.cpp, строка 554 · function

```
void FDMXOutputPortConfigCustomization::OnDelayChanged()
```

AST · строки 554–570

```
557 Объявляет — static const double MaxDelaySeconds = 60.f;
559 Объявляет — const double DesiredDelaySeconds = DelayEditWidget->GetDelay() / DelayEditWidget->GetDelayFrameRate().AsDecimal();
560 Объявляет — const double NewDelay = DesiredDelaySeconds > MaxDelaySeconds ? MaxDelaySeconds * DelayEditWidget->GetDelayFrameRate().AsDecimal() : DelayEditWidget->GetDelay();
562 Объявляет — const FScopedTransaction Transaction(LOCTEXT("DelalySecondsChange", "Set DMX Output Port Delay"));
564 Вызывает DelayHandle->NotifyPreChange()
565 Если (DelayHandle->SetValue(NewDelay) == FPropertyAccess::Success)
567   Вызывает DelayHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
568   Вызывает PropertyUtilities->ForceRefresh()
```

<a id="sym-874370"></a>

## FDMXOutputPortConfigCustomization::OnDelayFrameRateChanged

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXOutputPortConfigCustomization.cpp, строка 572 · function

```
void FDMXOutputPortConfigCustomization::OnDelayFrameRateChanged()
```

AST · строки 572–602

```
574 Объявляет — const FFrameRate DelayFrameRate = DelayEditWidget->GetDelayFrameRate();
576 Объявляет — const FScopedTransaction Transaction(LOCTEXT("DelayFrameRateChanged", "Set DMX Output Port Delay Type"));
578 Вызывает DeviceAddressHandle->NotifyPreChange()
580 Объявляет — TArray<void*> RawDatas;
581 Вызывает DelayFrameRateHandle->AccessRawData(RawDatas)
583 Перебор — for (void* RawData : RawDatas)
585   Объявляет — FFrameRate* FrameRatePtr = (FFrameRate*)RawData;
586   Записывает в *FrameRatePtr значение DelayFrameRate
588 Вызывает DeviceAddressHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
591 Объявляет — static const double MaxDelaySeconds = 60.f;
593 Объявляет — const double DesiredDelaySeconds = DelayEditWidget->GetDelay() / DelayFrameRate.AsDecimal();
594 Объявляет — const double NewDelay = DesiredDelaySeconds > MaxDelaySeconds ? MaxDelaySeconds * DelayFrameRate.AsDecimal() : DelayEditWidget->GetDelay();
596 Вызывает DelayHandle->NotifyPreChange()
597 Если (DelayHandle->SetValue(NewDelay) == FPropertyAccess::Success)
599   Вызывает DelayHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
600   Вызывает PropertyUtilities->ForceRefresh()
```

<a id="sym-874371"></a>

## FDMXOutputPortConfigCustomization::GetDelay

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXOutputPortConfigCustomization.cpp, строка 604 · function

```
double FDMXOutputPortConfigCustomization::GetDelay() const
```

AST · строки 604–613

```
606 Объявляет — double Delay;
607 Если (DelayHandle->GetValue(Delay) == FPropertyAccess::Success)
609   Возвращает Delay
612 Возвращает 0.0
```

<a id="sym-874372"></a>

## FDMXOutputPortConfigCustomization::GetDelayFrameRates

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXOutputPortConfigCustomization.cpp, строка 615 · function

```
TArray<FFrameRate> FDMXOutputPortConfigCustomization::GetDelayFrameRates() const
```

AST · строки 615–632

```
617 Объявляет — TArray<FFrameRate> FrameRates;
619 Объявляет — TArray<void*> RawDatas;
620 Вызывает DelayFrameRateHandle->AccessRawData(RawDatas)
622 Перебор — for (void* RawData : RawDatas)
624   Объявляет — const FFrameRate* FrameRatePtr = (FFrameRate*)RawData;
625   Если (FrameRatePtr)
627     Вызывает FrameRates.Add(*FrameRatePtr)
631 Возвращает FrameRates
```

<a id="sym-874373"></a>

## FDMXOutputPortConfigCustomization::GetProtocol

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXOutputPortConfigCustomization.cpp, строка 634 · function

```
IDMXProtocolPtr FDMXOutputPortConfigCustomization::GetProtocol() const
```

AST · строки 634–642

```
636 Объявляет — FName ProtocolName;
637 Вызывает ProtocolNameHandle->GetValue(ProtocolName)
639 Объявляет — IDMXProtocolPtr Protocol = IDMXProtocol::Get(ProtocolName);
641 Возвращает Protocol
```

<a id="sym-874374"></a>

## FDMXOutputPortConfigCustomization::GetPortGuid

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXOutputPortConfigCustomization.cpp, строка 644 · function

```
FGuid FDMXOutputPortConfigCustomization::GetPortGuid() const
```

AST · строки 644–660

```
646 Объявляет — TArray<void*> RawData;
647 Вызывает PortGuidHandle->AccessRawData(RawData)
650 Если (ensureMsgf(RawData.Num() == 1, TEXT("Using port config in ways that would enable multiediting is not supported.")))
652   Объявляет — const FGuid* PortGuidPtr = reinterpret_cast<FGuid*>(RawData[0]);
653   Если (PortGuidPtr && PortGuidPtr->IsValid())
655     Возвращает *PortGuidPtr
659 Возвращает FGuid()
```

<a id="sym-874375"></a>

## FDMXOutputPortConfigCustomization::GetSupportedCommunicationTypes

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXOutputPortConfigCustomization.cpp, строка 662 · function

```
const TArray<EDMXCommunicationType> FDMXOutputPortConfigCustomization::GetSupportedCommunicationTypes() const
```

AST · строки 662–670

```
664 Если (IDMXProtocolPtr Protocol = GetProtocol())
666   Возвращает Protocol->GetOutputPortCommunicationTypes()
669 Возвращает TArray<EDMXCommunicationType>()
```

<a id="sym-874376"></a>

## FDMXOutputPortConfigCustomization::GetCommunicationType

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXOutputPortConfigCustomization.cpp, строка 672 · function

```
EDMXCommunicationType FDMXOutputPortConfigCustomization::GetCommunicationType() const
```

AST · строки 672–678

```
674 Объявляет — uint8 CommunicationType;
675 Вызывает ensure(CommunicationTypeHandle->GetValue(CommunicationType) == FPropertyAccess::Success)
677 Возвращает static_cast<EDMXCommunicationType>(CommunicationType)
```

<a id="sym-874377"></a>

## FDMXOutputPortConfigCustomization::IsAutoCompleteDeviceAddressEnabled

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXOutputPortConfigCustomization.cpp, строка 680 · function

```
bool FDMXOutputPortConfigCustomization::IsAutoCompleteDeviceAddressEnabled() const
```

AST · строки 680–686

```
682 Объявляет — bool bAutoCompleteDeviceAddressEnabled;
683 Вызывает AutoCompleteDeviceAddressEnabledHandle->GetValue(bAutoCompleteDeviceAddressEnabled)
685 Возвращает bAutoCompleteDeviceAddressEnabled
```

<a id="sym-874378"></a>

## FDMXOutputPortConfigCustomization::GetIPAddress

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXOutputPortConfigCustomization.cpp, строка 688 · function

```
FString FDMXOutputPortConfigCustomization::GetIPAddress() const
```

AST · строки 688–719

```
690 Объявляет — FGuid PortGuid = GetPortGuid();
691 Если (PortGuid.IsValid())
693   Объявляет — const UDMXProtocolSettings* ProtocolSettings = GetDefault<UDMXProtocolSettings>();
694   Вызывает checkf(ProtocolSettings, TEXT("Unexpected protocol settings not available when its details are customized"))
696   Объявляет — const FDMXInputPortConfig* InputPortConfigPtr = ProtocolSettings->InputPortConfigs.FindByPredicate([&PortGuid](const FDMXInputPortConfig& InputPortConfig) { return InputPortConfig.GetPortGuid() == PortGuid; });
700   Если (InputPortConfigPtr)
702     Возвращает InputPortConfigPtr->GetDeviceAddress()
705   Объявляет — const FDMXOutputPortConfig* OutputPortConfigPtr = ProtocolSettings->OutputPortConfigs.FindByPredicate([&PortGuid](const FDMXOutputPortConfig& OutputPortConfig) { return OutputPortConfig.GetPortGuid() == PortGuid; });
709   Если (OutputPortConfigPtr)
711     Возвращает OutputPortConfigPtr->GetDeviceAddress()
715 Объявляет — FString IPAddress;
716 Вызывает ensure(DeviceAddressHandle->GetValue(IPAddress) == FPropertyAccess::Success)
718 Возвращает IPAddress
```

<a id="sym-874379"></a>

## FDMXOutputPortConfigCustomization::GetIPAddress::__anonebc838300e02

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXOutputPortConfigCustomization.cpp, строка 697 · function

```
FDMXOutputPortConfigCustomization::GetIPAddress::__anonebc838300e02(const FDMXInputPortConfig& InputPortConfig)
```

Лямбда AST · строки 697–699

```
696 Захват лямбды — [&PortGuid]
698 Возвращает InputPortConfig.GetPortGuid() == PortGuid
```

<a id="sym-874380"></a>

## FDMXOutputPortConfigCustomization::GetIPAddress::__anonebc838300f02

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXOutputPortConfigCustomization.cpp, строка 706 · function

```
FDMXOutputPortConfigCustomization::GetIPAddress::__anonebc838300f02(const FDMXOutputPortConfig& OutputPortConfig)
```

Лямбда AST · строки 706–708

```
705 Захват лямбды — [&PortGuid]
707 Возвращает OutputPortConfig.GetPortGuid() == PortGuid
```

<a id="sym-874381"></a>

## FDMXOutputPortConfigCustomization::MakeInstance

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXOutputPortConfigCustomization.h, строка 29 · prototype

```
TSharedRef<IPropertyTypeCustomization> FDMXOutputPortConfigCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0875.md#sym-874340)

<a id="sym-874382"></a>

## FDMXOutputPortConfigCustomization::CustomizeHeader

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXOutputPortConfigCustomization.h, строка 33 · prototype

```
void FDMXOutputPortConfigCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0875.md#sym-874341)

Комментарий исходника

```
~Begin IPropertyTypecustomization Interface
```

<a id="sym-874383"></a>

## FDMXOutputPortConfigCustomization::CustomizeChildren

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXOutputPortConfigCustomization.h, строка 34 · prototype

```
void FDMXOutputPortConfigCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0875.md#sym-874342)

<a id="sym-874384"></a>

## FDMXOutputPortConfigCustomization::GenerateProtocolNameRow

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXOutputPortConfigCustomization.h, строка 39 · prototype

```
void FDMXOutputPortConfigCustomization::GenerateProtocolNameRow(IDetailPropertyRow & PropertyRow)
```

[Разбор связанной реализации](symbols-0875.md#sym-874345)

Комментарий исходника

```
Generates the customized Protocol Name row
```

<a id="sym-874385"></a>

## FDMXOutputPortConfigCustomization::GenerateCommunicationTypeRow

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXOutputPortConfigCustomization.h, строка 42 · prototype

```
void FDMXOutputPortConfigCustomization::GenerateCommunicationTypeRow(IDetailPropertyRow & PropertyRow)
```

[Разбор связанной реализации](symbols-0875.md#sym-874347)

Комментарий исходника

```
Generates the customized Communication Type row
```

<a id="sym-874386"></a>

## FDMXOutputPortConfigCustomization::GenerateDeviceAddressRow

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXOutputPortConfigCustomization.h, строка 45 · prototype

```
void FDMXOutputPortConfigCustomization::GenerateDeviceAddressRow(IDetailPropertyRow & PropertyRow)
```

[Разбор связанной реализации](symbols-0875.md#sym-874349)

Комментарий исходника

```
Generates the customized IP Address row
```

<a id="sym-874387"></a>

## FDMXOutputPortConfigCustomization::GenerateAutoCompleteDeviceAddressRow

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXOutputPortConfigCustomization.h, строка 48 · prototype

```
void FDMXOutputPortConfigCustomization::GenerateAutoCompleteDeviceAddressRow(IDetailPropertyRow & PropertyRow)
```

[Разбор связанной реализации](symbols-0875.md#sym-874353)

Комментарий исходника

```
Generates the customized Auto Complete Device Address row
```

<a id="sym-874388"></a>

## FDMXOutputPortConfigCustomization::UpdateAutoCompleteDeviceAddressTextBox

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXOutputPortConfigCustomization.h, строка 51 · prototype

```
void FDMXOutputPortConfigCustomization::UpdateAutoCompleteDeviceAddressTextBox()
```

[Разбор связанной реализации](symbols-0875.md#sym-874356)

Комментарий исходника

```
Updates the Auto Complete Device Address Text Box
```

<a id="sym-874389"></a>

## FDMXOutputPortConfigCustomization::GenerateExternUniverseStartRow

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXOutputPortConfigCustomization.h, строка 54 · prototype

```
void FDMXOutputPortConfigCustomization::GenerateExternUniverseStartRow(IDetailPropertyRow & PropertyRow)
```

[Разбор связанной реализации](symbols-0875.md#sym-874357)

Комментарий исходника

```
Generates the customized Extern Universe Start row
```

<a id="sym-874390"></a>

## FDMXOutputPortConfigCustomization::OnLocalUniverseStartChanged

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXOutputPortConfigCustomization.h, строка 57 · prototype

```
void FDMXOutputPortConfigCustomization::OnLocalUniverseStartChanged()
```

[Разбор связанной реализации](symbols-0875.md#sym-874362)

Комментарий исходника

```
Called when the LocalUniverseStart property changed
```

<a id="sym-874391"></a>

## FDMXOutputPortConfigCustomization::OnIsExternUniverseStartEditableChanged

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXOutputPortConfigCustomization.h, строка 60 · prototype

```
void FDMXOutputPortConfigCustomization::OnIsExternUniverseStartEditableChanged()
```

[Разбор связанной реализации](symbols-0875.md#sym-874363)

Комментарий исходника

```
Called when the bIsExternUniverseStartEditable property changed
```

<a id="sym-874392"></a>

## FDMXOutputPortConfigCustomization::GenerateDelayRow

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXOutputPortConfigCustomization.h, строка 63 · prototype

```
void FDMXOutputPortConfigCustomization::GenerateDelayRow(IDetailPropertyRow & PropertyRow)
```

[Разбор связанной реализации](symbols-0875.md#sym-874364)

Комментарий исходника

```
Generates the customized Delay Seconds row
```

<a id="sym-874393"></a>

## FDMXOutputPortConfigCustomization::OnProtocolNameSelected

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXOutputPortConfigCustomization.h, строка 66 · prototype

```
void FDMXOutputPortConfigCustomization::OnProtocolNameSelected()
```

[Разбор связанной реализации](symbols-0875.md#sym-874365)

Комментарий исходника

```
Called when a Protocol Name was selected
```

<a id="sym-874394"></a>

## FDMXOutputPortConfigCustomization::OnCommunicationTypeSelected

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXOutputPortConfigCustomization.h, строка 69 · prototype

```
void FDMXOutputPortConfigCustomization::OnCommunicationTypeSelected()
```

[Разбор связанной реализации](symbols-0875.md#sym-874366)

Комментарий исходника

```
Called when a Communication Type was selected
```

<a id="sym-874395"></a>

## FDMXOutputPortConfigCustomization::OnDeviceAddressSelected

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXOutputPortConfigCustomization.h, строка 72 · prototype

```
void FDMXOutputPortConfigCustomization::OnDeviceAddressSelected()
```

[Разбор связанной реализации](symbols-0875.md#sym-874367)

Комментарий исходника

```
Called when a Device Address was selected
```

<a id="sym-874396"></a>

## FDMXOutputPortConfigCustomization::UpdateDestinationAddressesVisibility

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXOutputPortConfigCustomization.h, строка 75 · prototype

```
void FDMXOutputPortConfigCustomization::UpdateDestinationAddressesVisibility()
```

[Разбор связанной реализации](symbols-0875.md#sym-874368)

Комментарий исходника

```
Called when the Destination Addresses Array visibility needs to be updated
```

<a id="sym-874397"></a>

## FDMXOutputPortConfigCustomization::OnDelayChanged

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXOutputPortConfigCustomization.h, строка 78 · prototype

```
void FDMXOutputPortConfigCustomization::OnDelayChanged()
```

[Разбор связанной реализации](symbols-0875.md#sym-874369)

Комментарий исходника

```
Called when the Delay Seconds changed in the Delay Edit Widget
```

<a id="sym-874398"></a>

## FDMXOutputPortConfigCustomization::OnDelayFrameRateChanged

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXOutputPortConfigCustomization.h, строка 81 · prototype

```
void FDMXOutputPortConfigCustomization::OnDelayFrameRateChanged()
```

[Разбор связанной реализации](symbols-0875.md#sym-874370)

Комментарий исходника

```
Called when the Delay Frame Rate changed in the Delay Edit Widget
```

<a id="sym-874399"></a>

## FDMXOutputPortConfigCustomization::GetDelay

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXOutputPortConfigCustomization.h, строка 84 · prototype

```
double FDMXOutputPortConfigCustomization::GetDelay() const
```

[Разбор связанной реализации](symbols-0875.md#sym-874371)

Комментарий исходника

```
Returns the delay of the port
```

<a id="sym-874400"></a>

## FDMXOutputPortConfigCustomization::GetDelayFrameRates

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXOutputPortConfigCustomization.h, строка 87 · prototype

```
TArray<FFrameRate> FDMXOutputPortConfigCustomization::GetDelayFrameRates() const
```

[Разбор связанной реализации](symbols-0875.md#sym-874372)

Комментарий исходника

```
Returns the delay frame rate of the port
```

<a id="sym-874401"></a>

## FDMXOutputPortConfigCustomization::GetProtocol

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXOutputPortConfigCustomization.h, строка 90 · prototype

```
IDMXProtocolPtr FDMXOutputPortConfigCustomization::GetProtocol() const
```

[Разбор связанной реализации](symbols-0875.md#sym-874373)

Комментарий исходника

```
Gets the protocol, checks if it is valid
```

<a id="sym-874402"></a>

## FDMXOutputPortConfigCustomization::GetPortGuid

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXOutputPortConfigCustomization.h, строка 93 · prototype

```
FGuid FDMXOutputPortConfigCustomization::GetPortGuid() const
```

[Разбор связанной реализации](symbols-0875.md#sym-874374)

Комментарий исходника

```
Helper function that gets the Guid of the edited port
```

<a id="sym-874403"></a>

## FDMXOutputPortConfigCustomization::GetSupportedCommunicationTypes

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXOutputPortConfigCustomization.h, строка 96 · prototype

```
const TArray<EDMXCommunicationType> FDMXOutputPortConfigCustomization::GetSupportedCommunicationTypes() const
```

[Разбор связанной реализации](symbols-0875.md#sym-874375)

Комментарий исходника

```
Returns an array of supported communication types
```

<a id="sym-874404"></a>

## FDMXOutputPortConfigCustomization::GetCommunicationType

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXOutputPortConfigCustomization.h, строка 99 · prototype

```
EDMXCommunicationType FDMXOutputPortConfigCustomization::GetCommunicationType() const
```

[Разбор связанной реализации](symbols-0875.md#sym-874376)

Комментарий исходника

```
Gets the communication type
```

<a id="sym-874405"></a>

## FDMXOutputPortConfigCustomization::IsAutoCompleteDeviceAddressEnabled

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXOutputPortConfigCustomization.h, строка 102 · prototype

```
bool FDMXOutputPortConfigCustomization::IsAutoCompleteDeviceAddressEnabled() const
```

[Разбор связанной реализации](symbols-0875.md#sym-874377)

Комментарий исходника

```
Returns the value of the AutoCompleteDeviceAddressEnabled property
```

<a id="sym-874406"></a>

## FDMXOutputPortConfigCustomization::GetIPAddress

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXOutputPortConfigCustomization.h, строка 105 · prototype

```
FString FDMXOutputPortConfigCustomization::GetIPAddress() const
```

[Разбор связанной реализации](symbols-0875.md#sym-874378)

Комментарий исходника

```
Gets the IP Address
```

<a id="sym-874407"></a>

## FDMXOutputPortDestinationAddressCustomization::MakeInstance

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXOutputPortDestinationAddressCustomization.cpp, строка 18 · function

```
TSharedRef<IPropertyTypeCustomization> FDMXOutputPortDestinationAddressCustomization::MakeInstance()
```

AST · строки 18–21

```
20 Возвращает MakeShared<FDMXOutputPortDestinationAddressCustomization>()
```

<a id="sym-874408"></a>

## FDMXOutputPortDestinationAddressCustomization::CustomizeHeader

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXOutputPortDestinationAddressCustomization.cpp, строка 23 · function

```
void FDMXOutputPortDestinationAddressCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 23–26

```
24 Пустое тело функции.
```

<a id="sym-874409"></a>

## FDMXOutputPortDestinationAddressCustomization::CustomizeChildren

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXOutputPortDestinationAddressCustomization.cpp, строка 28 · function

```
void FDMXOutputPortDestinationAddressCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 28–96

```
30 Записывает в DestinationAddressStringHandle значение StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDMXOutputPortDestinationAddress, DestinationAddressString))
33 Объявляет — TSharedRef<SHorizontalBox> ContentBox = SNew(SHorizontalBox);
35 Операция — ContentBox->AddSlot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ SNew(SBox) .MinDesiredWidth(124.f) [ SAssignNew(IPAddressEditWidget, SDMXIPAddressEditWidget) .InitialValue(GetIPAddress()) .bShowLocalNICComboBox(false) .OnIPAddressSelected(this, &FDMXOutputPortDestinationAddressCustomization::OnDestinationAddressSelected) ] ]
50 Объявляет — const bool bIsArrayMember = [this]() { if (const TSharedPtr<IPropertyHandle> DestinationAddressStructHandle = DestinationAddressStringHandle->GetParentHandle()) { if (TSharedPtr<IPropertyHandle> DestinationAddressesHandle = DestinationAddressStructHandle->GetParentHandle()) { if (TSharedPtr<IPropertyHandleArray> DestinationAddressesHandleArray = DestinationAddressesHandle->AsArray()) { return true; } } } return false; }();
66 Если (bIsArrayMember)
68   Операция — ContentBox->AddSlot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() .Padding(FMargin(4.f, 0.f, 0.f, 0.f)) [ SNew(SButton) .ContentPadding(2.0f) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .OnClicked(this, &FDMXOutputPortDestinationAddressCustomization::OnDeleteDestinationAddressClicked) .ToolTipText(LOCTEXT("RemoveCellAttributeTooltip", "Removes the Destination Address")) .ForegroundColor(FSlateColor::UseForeground()) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Content() [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.Delete")) .ColorAndOpacity(FLinearColor(0.6f, 0.6f, 0.6f)) ] ]
91 Операция — ChildBuilder.AddCustomRow(LOCTEXT("InvalidPortConfigSearchString", "Invalid")) .ValueContent() [ ContentBox ]
```

<a id="sym-874410"></a>

## FDMXOutputPortDestinationAddressCustomization::CustomizeChildren::__anon67728e420102

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXOutputPortDestinationAddressCustomization.cpp, строка 51 · function

```
FDMXOutputPortDestinationAddressCustomization::CustomizeChildren::__anon67728e420102()
```

Лямбда AST · строки 51–64

```
50 Захват лямбды — [this]
52 Если (const TSharedPtr<IPropertyHandle> DestinationAddressStructHandle = DestinationAddressStringHandle->GetParentHandle())
54   Если (TSharedPtr<IPropertyHandle> DestinationAddressesHandle = DestinationAddressStructHandle->GetParentHandle())
56     Если (TSharedPtr<IPropertyHandleArray> DestinationAddressesHandleArray = DestinationAddressesHandle->AsArray())
58       Возвращает true
63 Возвращает false
```

<a id="sym-874411"></a>

## FDMXOutputPortDestinationAddressCustomization::GetIPAddress

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXOutputPortDestinationAddressCustomization.cpp, строка 98 · function

```
FString FDMXOutputPortDestinationAddressCustomization::GetIPAddress() const
```

AST · строки 98–107

```
100 Объявляет — FString IPAddress;
101 Если (DestinationAddressStringHandle->GetValue(IPAddress) == FPropertyAccess::Success)
103   Возвращает IPAddress
106 Возвращает TEXT("")
```

<a id="sym-874412"></a>

## FDMXOutputPortDestinationAddressCustomization::SetIPAddress

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXOutputPortDestinationAddressCustomization.cpp, строка 109 · function

```
void FDMXOutputPortDestinationAddressCustomization::SetIPAddress(const FString & NewIPAddress)
```

AST · строки 109–114

```
111 Вызывает DestinationAddressStringHandle->NotifyPreChange()
112 Вызывает DestinationAddressStringHandle->SetValue(NewIPAddress)
113 Вызывает DestinationAddressStringHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
```

<a id="sym-874413"></a>

## FDMXOutputPortDestinationAddressCustomization::OnDestinationAddressSelected

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXOutputPortDestinationAddressCustomization.cpp, строка 116 · function

```
void FDMXOutputPortDestinationAddressCustomization::OnDestinationAddressSelected()
```

AST · строки 116–134

```
118 Объявляет — TArray<UObject*> OuterObjects;
119 Вызывает DestinationAddressStringHandle->GetOuterObjects(OuterObjects)
122 Перебор — for (UObject* Object : OuterObjects)
124   Вызывает Object->PreEditChange(FDMXOutputPortDestinationAddress::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FDMXOutputPortDestinationAddress, DestinationAddressString)))
127 Объявляет — const FString IPAddress = IPAddressEditWidget->GetSelectedIPAddress();
128 Вызывает SetIPAddress(IPAddress)
130 Перебор — for (UObject* Object : OuterObjects)
132   Вызывает Object->PostEditChange()
```

<a id="sym-874414"></a>

## FDMXOutputPortDestinationAddressCustomization::OnDeleteDestinationAddressClicked

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXOutputPortDestinationAddressCustomization.cpp, строка 136 · function

```
FReply FDMXOutputPortDestinationAddressCustomization::OnDeleteDestinationAddressClicked()
```

AST · строки 136–183

```
138 Если (const TSharedPtr<IPropertyHandle> DestinationAddressStructHandle = DestinationAddressStringHandle->GetParentHandle())
140   Если (TSharedPtr<IPropertyHandle> DestinationAddressesHandle = DestinationAddressStructHandle->GetParentHandle())
142     Если (TSharedPtr<IPropertyHandleArray> DestinationAddressesHandleArray = DestinationAddressesHandle->AsArray())
145       Объявляет — const uint32 MyIndexInArray = [&DestinationAddressStructHandle, &DestinationAddressesHandleArray, this]() -> uint32 { uint32 NumElements; DestinationAddressesHandleArray->GetNumElements(NumElements); for (uint32 Index = 0; Index < NumElements; Index++) { if (DestinationAddressStructHandle->GetIndexInArray() == Index) { return Index; } } return INDEX_NONE; }();
160       Если (MyIndexInArray != INDEX_NONE)
162         Объявляет — TArray<UObject*> OuterObjects;
163         Вызывает DestinationAddressStringHandle->GetOuterObjects(OuterObjects)
166         Перебор — for (UObject* Object : OuterObjects)
168           Вызывает Object->PreEditChange(FDMXOutputPortDestinationAddress::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FDMXOutputPortDestinationAddress, DestinationAddressString)))
171         Вызывает DestinationAddressesHandleArray->DeleteItem(MyIndexInArray)
173         Перебор — for (UObject* Object : OuterObjects)
175           Вызывает Object->PostEditChange()
182 Возвращает FReply::Handled()
```

<a id="sym-874415"></a>

## FDMXOutputPortDestinationAddressCustomization::OnDeleteDestinationAddressClicked::__anon67728e420202

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXOutputPortDestinationAddressCustomization.cpp, строка 146 · function

```
uint32 FDMXOutputPortDestinationAddressCustomization::OnDeleteDestinationAddressClicked::__anon67728e420202()
```

Лямбда AST · строки 146–158

```
145 Захват лямбды — [&DestinationAddressStructHandle, &DestinationAddressesHandleArray, this]
147 Объявляет — uint32 NumElements;
148 Вызывает DestinationAddressesHandleArray->GetNumElements(NumElements)
149 Цикл — for (uint32 Index = 0; Index < NumElements; Index++)
151   Если (DestinationAddressStructHandle->GetIndexInArray() == Index)
153     Возвращает Index
157 Возвращает INDEX_NONE
```

<a id="sym-874416"></a>

## FDMXOutputPortDestinationAddressCustomization::MakeInstance

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXOutputPortDestinationAddressCustomization.h, строка 18 · prototype

```
TSharedRef<IPropertyTypeCustomization> FDMXOutputPortDestinationAddressCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0875.md#sym-874407)

<a id="sym-874417"></a>

## FDMXOutputPortDestinationAddressCustomization::CustomizeHeader

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXOutputPortDestinationAddressCustomization.h, строка 22 · prototype

```
void FDMXOutputPortDestinationAddressCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0875.md#sym-874408)

Комментарий исходника

```
~Begin IPropertyTypecustomization Interface
```

<a id="sym-874418"></a>

## FDMXOutputPortDestinationAddressCustomization::CustomizeChildren

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXOutputPortDestinationAddressCustomization.h, строка 23 · prototype

```
void FDMXOutputPortDestinationAddressCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0875.md#sym-874409)

<a id="sym-874419"></a>

## FDMXOutputPortDestinationAddressCustomization::GetIPAddress

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXOutputPortDestinationAddressCustomization.h, строка 28 · prototype

```
FString FDMXOutputPortDestinationAddressCustomization::GetIPAddress() const
```

[Разбор связанной реализации](symbols-0875.md#sym-874411)

Комментарий исходника

```
Gets the IP Address currently set
```

<a id="sym-874420"></a>

## FDMXOutputPortDestinationAddressCustomization::SetIPAddress

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXOutputPortDestinationAddressCustomization.h, строка 31 · prototype

```
void FDMXOutputPortDestinationAddressCustomization::SetIPAddress(const FString & NewIPAddress)
```

[Разбор связанной реализации](symbols-0875.md#sym-874412)

Комментарий исходника

```
Sets the IP Adderss
```

<a id="sym-874421"></a>

## FDMXOutputPortDestinationAddressCustomization::OnDestinationAddressSelected

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXOutputPortDestinationAddressCustomization.h, строка 34 · prototype

```
void FDMXOutputPortDestinationAddressCustomization::OnDestinationAddressSelected()
```

[Разбор связанной реализации](symbols-0875.md#sym-874413)

Комментарий исходника

```
Called when a destination Address was selected
```

<a id="sym-874422"></a>

## FDMXOutputPortDestinationAddressCustomization::OnDeleteDestinationAddressClicked

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXOutputPortDestinationAddressCustomization.h, строка 37 · prototype

```
FReply FDMXOutputPortDestinationAddressCustomization::OnDeleteDestinationAddressClicked()
```

[Разбор связанной реализации](symbols-0875.md#sym-874414)

Комментарий исходника

```
Called when a destination address wants to be deleted
```

<a id="sym-874423"></a>

## FDMXOutputPortReferenceCustomization::MakeInstance

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXOutputPortReferenceCustomization.cpp, строка 10 · function

```
TSharedRef<IPropertyTypeCustomization> FDMXOutputPortReferenceCustomization::MakeInstance()
```

AST · строки 10–13

```
12 Возвращает MakeShared<FDMXOutputPortReferenceCustomization>()
```

<a id="sym-874424"></a>

## FDMXOutputPortReferenceCustomization::CustomizeHeader

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXOutputPortReferenceCustomization.cpp, строка 15 · function

```
void FDMXOutputPortReferenceCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

Передаёт управление FDMXPortReferenceCustomizationBase::CustomizeHeader с аргументами StructPropertyHandle, HeaderRow, StructCustomizationUtils. Сам вызов записан как отдельная инструкция.

AST · строки 15–18

```
17 Вызывает FDMXPortReferenceCustomizationBase::CustomizeHeader(StructPropertyHandle, HeaderRow, StructCustomizationUtils)
```

<a id="sym-874425"></a>

## FDMXOutputPortReferenceCustomization::CustomizeChildren

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXOutputPortReferenceCustomization.cpp, строка 20 · function

```
void FDMXOutputPortReferenceCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 20–26

```
22 Записывает в PortGuidHandle значение StructPropertyHandle->GetChildHandle(FDMXOutputPortReference::GetPortGuidPropertyName())
23 Вызывает check(PortGuidHandle.IsValid())
25 Вызывает FDMXPortReferenceCustomizationBase::CustomizeChildren(StructPropertyHandle, ChildBuilder, StructCustomizationUtils)
```

<a id="sym-874426"></a>

## FDMXOutputPortReferenceCustomization::GetPortGuidHandle

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXOutputPortReferenceCustomization.cpp, строка 28 · function

```
const TSharedPtr<IPropertyHandle> & FDMXOutputPortReferenceCustomization::GetPortGuidHandle() const
```

Границы Ctags · строки 28–31

```
30 Возвращает PortGuidHandle
```

<a id="sym-874427"></a>

## FDMXOutputPortReferenceCustomization::MakeInstance

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXOutputPortReferenceCustomization.h, строка 24 · prototype

```
TSharedRef<IPropertyTypeCustomization> FDMXOutputPortReferenceCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0875.md#sym-874423)

<a id="sym-874428"></a>

## FDMXOutputPortReferenceCustomization::CustomizeHeader

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXOutputPortReferenceCustomization.h, строка 28 · prototype

```
void FDMXOutputPortReferenceCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0875.md#sym-874424)

Комментарий исходника

```
~Begin IPropertyTypecustomization Interface
```

<a id="sym-874429"></a>

## FDMXOutputPortReferenceCustomization::CustomizeChildren

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXOutputPortReferenceCustomization.h, строка 29 · prototype

```
void FDMXOutputPortReferenceCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0875.md#sym-874425)

<a id="sym-874430"></a>

## FDMXOutputPortReferenceCustomization::IsInputPort

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXOutputPortReferenceCustomization.h, строка 33 · function

```
bool FDMXOutputPortReferenceCustomization::IsInputPort() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 33–33

```
33 Возвращает false
```

<a id="sym-874431"></a>

## FDMXOutputPortReferenceCustomization::GetPortGuidHandle

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXOutputPortReferenceCustomization.h, строка 34 · prototype

```
const TSharedPtr<IPropertyHandle> & FDMXOutputPortReferenceCustomization::GetPortGuidHandle() const
```

[Разбор связанной реализации](symbols-0875.md#sym-874426)

<a id="sym-874432"></a>

## FDMXPortReferenceCustomizationBase::FDMXPortReferenceCustomizationBase

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXPortReferenceCustomizationBase.cpp, строка 25 · function

```
FDMXPortReferenceCustomizationBase::FDMXPortReferenceCustomizationBase()
```

AST · строки 25–26

```
26 Пустое тело функции.
```

<a id="sym-874433"></a>

## FDMXPortReferenceCustomizationBase::CustomizeHeader

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXPortReferenceCustomizationBase.cpp, строка 28 · function

```
void FDMXPortReferenceCustomizationBase::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 28–44

```
30 Объявляет — constexpr TCHAR ShowOnlyInnerPropertiesMetaDataSpecifier[] = TEXT("ShowOnlyInnerProperties");
31 Объявляет — bool bShowHeader = !StructPropertyHandle->HasMetaData(ShowOnlyInnerPropertiesMetaDataSpecifier);
32 Если (bShowHeader)
34   Операция — HeaderRow .NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ StructPropertyHandle->CreatePropertyValueWidget() ]
```

<a id="sym-874434"></a>

## FDMXPortReferenceCustomizationBase::CustomizeChildren

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXPortReferenceCustomizationBase.cpp, строка 46 · function

```
void FDMXPortReferenceCustomizationBase::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 46–109

```
48 Записывает в PropertyUtilities значение StructCustomizationUtils.GetPropertyUtilities()
51 Вызывает StructPropertyHandle->MarkResetToDefaultCustomized()
54 Объявляет — EDMXPortSelectorMode PortSelectorMode = IsInputPort() ? EDMXPortSelectorMode::SelectFromAvailableInputs : EDMXPortSelectorMode::SelectFromAvailableOutputs;
56 Операция — ChildBuilder .AddCustomRow(LOCTEXT("PortSelectorSearchString", "Port")) .NameContent() [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle("PropertyWindow.NormalFont")) .Text(LOCTEXT("PortLabel", "Port")) ] .ValueContent() [ SAssignNew(PortSelector, SDMXPortSelector) .Mode(PortSelectorMode) .OnPortSelected(this, &FDMXPortReferenceCustomizationBase::OnPortSelected) ]
77 Объявляет — const TArray<FDMXPortSharedPtr> Ports = FindPortItems();
78 Если (Ports.Num() == 1 && Ports[0].IsValid())
81   Объявляет — const FGuid PortGuid = Ports[0]->GetPortGuid();
82   Вызывает PortSelector->SelectPort(PortGuid)
84 Иначе
86   Объявляет — const TArray<FGuid> PortGuids = GetPortGuids();
87   Если (PortGuids.Num() == 1 && PortGuids[0].IsValid())
92     Вызывает UE_LOGF(LogDMXProtocol, Error, "The referenced Port was deleted from project settings.")
94   Иначе
94     Если (PortGuids.Num() == 0 && PortSelector->HasSelection())
99       Вызывает ApplySelectedPortGuid()
101     Иначе
104       Вызывает PortSelector->SetHasMultipleValues()
108 Вызывает FDMXPortManager::Get().OnPortsChanged.AddSP(this, &FDMXPortReferenceCustomizationBase::OnPortsChanged)
```

<a id="sym-874435"></a>

## FDMXPortReferenceCustomizationBase::OnPortSelected

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXPortReferenceCustomizationBase.cpp, строка 111 · function

```
void FDMXPortReferenceCustomizationBase::OnPortSelected()
```

Передаёт управление ApplySelectedPortGuid без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 111–114

```
113 Вызывает ApplySelectedPortGuid()
```

<a id="sym-874436"></a>

## FDMXPortReferenceCustomizationBase::OnPortsChanged

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXPortReferenceCustomizationBase.cpp, строка 116 · function

```
void FDMXPortReferenceCustomizationBase::OnPortsChanged()
```

AST · строки 116–122

```
118 Если (PropertyUtilities.IsValid())
120   Вызывает PropertyUtilities->ForceRefresh()
```

<a id="sym-874437"></a>

## FDMXPortReferenceCustomizationBase::FindPortItems

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXPortReferenceCustomizationBase.cpp, строка 124 · function

```
TArray<FDMXPortSharedPtr> FDMXPortReferenceCustomizationBase::FindPortItems() const
```

AST · строки 124–154

```
126 Объявляет — const TArray<FGuid> PortGuids = GetPortGuids();
128 Объявляет — TArray<FDMXPortSharedPtr> Result;
129 Перебор — for (const FGuid& PortGuid : PortGuids)
131   Если (PortGuid.IsValid())
133     Объявляет — const FDMXInputPortSharedRef* InputPortPtr = FDMXPortManager::Get().GetInputPorts().FindByPredicate([&PortGuid](const FDMXInputPortSharedRef& InputPort) { return InputPort->GetPortGuid() == PortGuid; });
137     Если (InputPortPtr)
139       Вызывает Result.Add(*InputPortPtr)
142     Объявляет — const FDMXOutputPortSharedRef* OutputPortPtr = FDMXPortManager::Get().GetOutputPorts().FindByPredicate([&PortGuid](const FDMXOutputPortSharedRef& OutputPort) { return OutputPort->GetPortGuid() == PortGuid; });
146     Если (OutputPortPtr)
148       Вызывает Result.Add(*OutputPortPtr)
153 Возвращает Result
```

<a id="sym-874438"></a>

## FDMXPortReferenceCustomizationBase::FindPortItems::__anond16c06130102

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXPortReferenceCustomizationBase.cpp, строка 133 · function

```
FDMXPortReferenceCustomizationBase::FindPortItems::__anond16c06130102(const FDMXInputPortSharedRef& InputPort)
```

Лямбда AST · строки 133–135

```
133 Захват лямбды — [&PortGuid]
134 Возвращает InputPort->GetPortGuid() == PortGuid
```

<a id="sym-874439"></a>

## FDMXPortReferenceCustomizationBase::FindPortItems::__anond16c06130202

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXPortReferenceCustomizationBase.cpp, строка 142 · function

```
FDMXPortReferenceCustomizationBase::FindPortItems::__anond16c06130202(const FDMXOutputPortSharedRef& OutputPort)
```

Лямбда AST · строки 142–144

```
142 Захват лямбды — [&PortGuid]
143 Возвращает OutputPort->GetPortGuid() == PortGuid
```

<a id="sym-874440"></a>

## FDMXPortReferenceCustomizationBase::ApplySelectedPortGuid

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXPortReferenceCustomizationBase.cpp, строка 156 · function

```
void FDMXPortReferenceCustomizationBase::ApplySelectedPortGuid()
```

AST · строки 156–197

```
158 Объявляет — const FGuid SelectedGuid = [this]() { if (IsInputPort()) { if (const FDMXInputPortSharedPtr& InputPort = PortSelector->GetSelectedInputPort()) { return InputPort->GetPortGuid(); } } if (const FDMXOutputPortSharedPtr& OutputPort = PortSelector->GetSelectedOutputPort()) { return OutputPort->GetPortGuid(); } return FGuid(); }();
176 Если (!GetPortGuids().Contains(SelectedGuid))
178   Объявляет — const TSharedPtr<IPropertyHandle>& PortGuidHandle = GetPortGuidHandle();
179   Если (!PortGuidHandle.IsValid() || !PortGuidHandle->IsValidHandle())
182     Завершает вызов без значения
185   Вызывает PortGuidHandle->NotifyPreChange()
187   Объявляет — TArray<void*> RawDataArray;
188   Вызывает PortGuidHandle->AccessRawData(RawDataArray)
190   Перебор — for (void* RawData : RawDataArray)
192     Вызывает FMemory::Memcpy(RawData, &SelectedGuid, sizeof(FGuid))
195   Вызывает PortGuidHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
```

<a id="sym-874441"></a>

## FDMXPortReferenceCustomizationBase::ApplySelectedPortGuid::__anond16c06130302

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXPortReferenceCustomizationBase.cpp, строка 159 · function

```
FDMXPortReferenceCustomizationBase::ApplySelectedPortGuid::__anond16c06130302()
```

Лямбда AST · строки 159–174

```
158 Захват лямбды — [this]
160 Если (IsInputPort())
162   Если (const FDMXInputPortSharedPtr& InputPort = PortSelector->GetSelectedInputPort())
164     Возвращает InputPort->GetPortGuid()
168 Если (const FDMXOutputPortSharedPtr& OutputPort = PortSelector->GetSelectedOutputPort())
170   Возвращает OutputPort->GetPortGuid()
173 Возвращает FGuid()
```

<a id="sym-874442"></a>

## FDMXPortReferenceCustomizationBase::GetPortGuids

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXPortReferenceCustomizationBase.cpp, строка 199 · function

```
TArray<FGuid> FDMXPortReferenceCustomizationBase::GetPortGuids() const
```

AST · строки 199–222

```
201 Объявляет — const TSharedPtr<IPropertyHandle>& PortGuidHandle = GetPortGuidHandle();
202 Если (!PortGuidHandle.IsValid() || !PortGuidHandle->IsValidHandle())
205   Возвращает TArray<FGuid>()
208 Объявляет — TArray<void*> RawDataArray;
209 Вызывает PortGuidHandle->AccessRawData(RawDataArray)
211 Объявляет — TArray<FGuid> Result;
212 Перебор — for (const void* RawData : RawDataArray)
214   Объявляет — const FGuid* PortGuidPtr = reinterpret_cast<const FGuid*>(RawData);
215   Если (PortGuidPtr && PortGuidPtr->IsValid())
217     Вызывает Result.Add(*PortGuidPtr)
221 Возвращает Result
```

<a id="sym-874443"></a>

## FDMXPortReferenceCustomizationBase::FDMXPortReferenceCustomizationBase

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXPortReferenceCustomizationBase.h, строка 24 · prototype

```
FDMXPortReferenceCustomizationBase::FDMXPortReferenceCustomizationBase()
```

[Разбор связанной реализации](symbols-0875.md#sym-874432)

<a id="sym-874444"></a>

## FDMXPortReferenceCustomizationBase::~FDMXPortReferenceCustomizationBase

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXPortReferenceCustomizationBase.h, строка 26 · function

```
FDMXPortReferenceCustomizationBase::~FDMXPortReferenceCustomizationBase()
```

AST · строки 26–27

```
27 Пустое тело функции.
```

<a id="sym-874445"></a>

## FDMXPortReferenceCustomizationBase::CustomizeHeader

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXPortReferenceCustomizationBase.h, строка 30 · prototype

```
void FDMXPortReferenceCustomizationBase::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0875.md#sym-874433)

Комментарий исходника

```
~Begin IPropertyTypecustomization Interface
```

<a id="sym-874446"></a>

## FDMXPortReferenceCustomizationBase::CustomizeChildren

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXPortReferenceCustomizationBase.h, строка 31 · prototype

```
void FDMXPortReferenceCustomizationBase::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0875.md#sym-874434)

<a id="sym-874447"></a>

## FDMXPortReferenceCustomizationBase::IsInputPort

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXPortReferenceCustomizationBase.h, строка 35 · prototype

```
bool FDMXPortReferenceCustomizationBase::IsInputPort() const
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-874448"></a>

## FDMXPortReferenceCustomizationBase::GetPortGuidHandle

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXPortReferenceCustomizationBase.h, строка 38 · prototype

```
const TSharedPtr<IPropertyHandle> & FDMXPortReferenceCustomizationBase::GetPortGuidHandle() const
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-874449"></a>

## FDMXPortReferenceCustomizationBase::OnPortSelected

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXPortReferenceCustomizationBase.h, строка 42 · prototype

```
void FDMXPortReferenceCustomizationBase::OnPortSelected()
```

[Разбор связанной реализации](symbols-0875.md#sym-874435)

Комментарий исходника

```
Called when a port was selected in the port selector
```

<a id="sym-874450"></a>

## FDMXPortReferenceCustomizationBase::OnPortsChanged

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXPortReferenceCustomizationBase.h, строка 45 · prototype

```
void FDMXPortReferenceCustomizationBase::OnPortsChanged()
```

[Разбор связанной реализации](symbols-0875.md#sym-874436)

Комментарий исходника

```
Called when ports changed
```

<a id="sym-874451"></a>

## FDMXPortReferenceCustomizationBase::FindPortItems

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXPortReferenceCustomizationBase.h, строка 48 · prototype

```
TArray<FDMXPortSharedPtr> FDMXPortReferenceCustomizationBase::FindPortItems() const
```

[Разбор связанной реализации](symbols-0875.md#sym-874437)

Комментарий исходника

```
Helper function that finds the corresponding input port, or nullptr if no corresponding port
```

<a id="sym-874452"></a>

## FDMXPortReferenceCustomizationBase::ApplySelectedPortGuid

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXPortReferenceCustomizationBase.h, строка 51 · prototype

```
void FDMXPortReferenceCustomizationBase::ApplySelectedPortGuid()
```

[Разбор связанной реализации](symbols-0875.md#sym-874440)

Комментарий исходника

```
Applies the selected port Guid to the customized struct
```

<a id="sym-874453"></a>

## FDMXPortReferenceCustomizationBase::GetPortGuids

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXPortReferenceCustomizationBase.h, строка 54 · prototype

```
TArray<FGuid> FDMXPortReferenceCustomizationBase::GetPortGuids() const
```

[Разбор связанной реализации](symbols-0875.md#sym-874442)

Комментарий исходника

```
Helper function that gets the Guid of the edited port(s)
```

<a id="sym-874454"></a>

## UE::DMXProtocolEditor::Private::DMXProtocolSettingsDetails::IsDMXEnginePluginEnabled

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXProtocolSettingsDetails.cpp, строка 13 · function

```
bool UE::DMXProtocolEditor::Private::DMXProtocolSettingsDetails::IsDMXEnginePluginEnabled()
```

AST · строки 13–19

```
15 Объявляет — static const FString DMXEnginePluginName = TEXT("DMXEngine");
17 Объявляет — const TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(DMXEnginePluginName);
18 Возвращает Plugin.IsValid() && Plugin->IsEnabled()
```

<a id="sym-874455"></a>

## FDMXProtocolSettingsDetails::FDMXProtocolSettingsDetails

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXProtocolSettingsDetails.cpp, строка 22 · function

```
FDMXProtocolSettingsDetails::FDMXProtocolSettingsDetails()
```

AST · строки 22–24

```
23 Инициализирует — : bIsDMXEnginePluginEnabled(UE::DMXProtocolEditor::Private::DMXProtocolSettingsDetails::IsDMXEnginePluginEnabled())
24 Пустое тело функции.
```

<a id="sym-874456"></a>

## FDMXProtocolSettingsDetails::MakeInstance

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXProtocolSettingsDetails.cpp, строка 26 · function

```
TSharedRef<IDetailCustomization> FDMXProtocolSettingsDetails::MakeInstance()
```

AST · строки 26–30

```
28 Объявляет — const TSharedRef<FDMXProtocolSettingsDetails> ProtocolSettingsDetails = MakeShared<FDMXProtocolSettingsDetails>();
29 Возвращает ProtocolSettingsDetails
```

<a id="sym-874457"></a>

## FDMXProtocolSettingsDetails::CustomizeDetails

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXProtocolSettingsDetails.cpp, строка 32 · function

```
void FDMXProtocolSettingsDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 32–38

```
34 Если (!bIsDMXEnginePluginEnabled)
36   Вызывает DetailBuilder.HideProperty(UDMXProtocolSettings::GetAllFixturePatchesReceiveDMXInEditorPropertyName())
```

<a id="sym-874458"></a>

## FDMXProtocolSettingsDetails::FDMXProtocolSettingsDetails

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXProtocolSettingsDetails.h, строка 15 · prototype

```
FDMXProtocolSettingsDetails::FDMXProtocolSettingsDetails()
```

[Разбор связанной реализации](symbols-0875.md#sym-874455)

Комментарий исходника

```
Constructor
```

<a id="sym-874459"></a>

## FDMXProtocolSettingsDetails::MakeInstance

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXProtocolSettingsDetails.h, строка 18 · prototype

```
TSharedRef<IDetailCustomization> FDMXProtocolSettingsDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0875.md#sym-874456)

Комментарий исходника

```
Creates a detail customization instance
```

<a id="sym-874460"></a>

## FDMXProtocolSettingsDetails::CustomizeDetails

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/DMXProtocolSettingsDetails.h, строка 22 · prototype

```
void FDMXProtocolSettingsDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0875.md#sym-874457)

Комментарий исходника

```
~ Begin IDetailCustomization interface
```

<a id="sym-874461"></a>

## SDMXCommunicationTypeComboBox::Construct

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/Widgets/SDMXCommunicationTypeComboBox.cpp, строка 20 · function

```
void SDMXCommunicationTypeComboBox::Construct(const FArguments & InArgs)
```

AST · строки 20–54

```
22 Записывает в OnCommunicationTypeSelected значение InArgs._OnCommunicationTypeSelected
24 Операция — ChildSlot [ SAssignNew(CommunicationTypeComboBox, SComboBox<TSharedPtr<FString>>) .OptionsSource(&CommunicationTypesSource) .OnGenerateWidget(this, &SDMXCommunicationTypeComboBox::GenerateCommunicationTypeComboBoxEntry) .OnSelectionChanged(this, &SDMXCommunicationTypeComboBox::HandleCommunicationTypeSelectionChanged) .Content() [ SAssignNew(CommunicationTypeTextBlock, STextBlock) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) ] ]
37 Вызывает SetCommunicationTypesInternal(InArgs._CommunicationTypes)
40 Если (InArgs._InitialCommunicationType != EDMXCommunicationType::InternalOnly)
42   Объявляет — TSharedPtr<FString> InitialSelection = CommunicationTypeToStringMap.FindChecked(InArgs._InitialCommunicationType);
44   Если (CommunicationTypesSource.Contains(InitialSelection))
46     Вызывает CommunicationTypeComboBox->SetSelectedItem(InitialSelection)
48   Иначе
48     Если (CommunicationTypesSource.Num() > 0)
51       Вызывает CommunicationTypeComboBox->SetSelectedItem(CommunicationTypesSource[0])
```

<a id="sym-874462"></a>

## SDMXCommunicationTypeComboBox::SetCommunicationTypesInternal

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/Widgets/SDMXCommunicationTypeComboBox.cpp, строка 56 · function

```
void SDMXCommunicationTypeComboBox::SetCommunicationTypesInternal(const TArray<EDMXCommunicationType> & NewCommunicationTypes)
```

AST · строки 56–103

```
58 Вызывает check(CommunicationTypeComboBox.IsValid())
59 Вызывает check(CommunicationTypeTextBlock.IsValid())
61 Если (NewCommunicationTypes.Num() == 0 || NewCommunicationTypes[0] == EDMXCommunicationType::InternalOnly)
65   Вызывает CommunicationTypeComboBox->ClearSelection()
67   Вызывает SetVisibility(EVisibility::Collapsed)
69 Иначе
72   Вызывает check(!NewCommunicationTypes.Contains(EDMXCommunicationType::InternalOnly))
74   Вызывает GenerateOptionsSource(NewCommunicationTypes)
76   Объявляет — TSharedPtr<FString> PreviousSelection = CommunicationTypeComboBox->GetSelectedItem();
78   Вызывает CommunicationTypeComboBox->RefreshOptions()
81   Если (PreviousSelection.IsValid())
83     Объявляет — const TSharedPtr<FString>* ReselectableItemPtr = CommunicationTypesSource.FindByPredicate([&PreviousSelection](const TSharedPtr<FString>& SourceEntry) { return *SourceEntry == *PreviousSelection; });
87     Если (ReselectableItemPtr)
89       Вызывает CommunicationTypeComboBox->SetSelectedItem(*ReselectableItemPtr)
92   Иначе
94     Вызывает CommunicationTypeComboBox->SetSelectedItem(CommunicationTypesSource[0])
97   Объявляет — TSharedPtr<FString> NewSelection = CommunicationTypeComboBox->GetSelectedItem();
98   Вызывает check(NewSelection.IsValid())
100   Вызывает CommunicationTypeTextBlock->SetText(FText::FromString(*NewSelection))
101   Вызывает SetVisibility(EVisibility::Visible)
```

<a id="sym-874463"></a>

## SDMXCommunicationTypeComboBox::SetCommunicationTypesInternal::__anon53a707750102

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/Widgets/SDMXCommunicationTypeComboBox.cpp, строка 83 · function

```
SDMXCommunicationTypeComboBox::SetCommunicationTypesInternal::__anon53a707750102(const TSharedPtr<FString>& SourceEntry)
```

Лямбда AST · строки 83–85

```
83 Захват лямбды — [&PreviousSelection]
84 Возвращает *SourceEntry == *PreviousSelection
```

<a id="sym-874464"></a>

## SDMXCommunicationTypeComboBox::GetSelectedCommunicationType

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/Widgets/SDMXCommunicationTypeComboBox.cpp, строка 105 · function

```
EDMXCommunicationType SDMXCommunicationTypeComboBox::GetSelectedCommunicationType() const
```

AST · строки 105–123

```
107 Вызывает check(CommunicationTypeComboBox.IsValid())
109 Объявляет — TSharedPtr<FString> Selection = CommunicationTypeComboBox->GetSelectedItem();
111 Если (Selection.IsValid())
113   Перебор — for (const TTuple<EDMXCommunicationType, TSharedPtr<FString>>& CommunicationTypeStringKvp : CommunicationTypeToStringMap)
115     Если (CommunicationTypeStringKvp.Value == Selection)
117       Возвращает CommunicationTypeStringKvp.Key
122 Возвращает EDMXCommunicationType::InternalOnly
```

<a id="sym-874465"></a>

## SDMXCommunicationTypeComboBox::GenerateOptionsSource

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/Widgets/SDMXCommunicationTypeComboBox.cpp, строка 125 · function

```
void SDMXCommunicationTypeComboBox::GenerateOptionsSource(const TArray<EDMXCommunicationType> & CommunicationTypes)
```

AST · строки 125–140

```
127 Вызывает CommunicationTypesSource.Reset()
128 Перебор — for (EDMXCommunicationType CommunicationType : CommunicationTypes)
130   Если (CommunicationType == EDMXCommunicationType::InternalOnly)
133     Переходит к следующей итерации — continue;
136   Объявляет — const TSharedPtr<FString>& CommunicationTypeString = CommunicationTypeToStringMap.FindChecked(CommunicationType);
138   Вызывает CommunicationTypesSource.Add(CommunicationTypeString)
```

<a id="sym-874466"></a>

## SDMXCommunicationTypeComboBox::GenerateCommunicationTypeComboBoxEntry

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/Widgets/SDMXCommunicationTypeComboBox.cpp, строка 142 · function

```
TSharedRef<SWidget> SDMXCommunicationTypeComboBox::GenerateCommunicationTypeComboBoxEntry(TSharedPtr<FString> InCommunicationType)
```

AST · строки 142–148

```
144 Возвращает SNew(STextBlock) .Text(FText::FromString(*InCommunicationType)) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont")))
```

<a id="sym-874467"></a>

## SDMXCommunicationTypeComboBox::HandleCommunicationTypeSelectionChanged

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/Widgets/SDMXCommunicationTypeComboBox.cpp, строка 150 · function

```
void SDMXCommunicationTypeComboBox::HandleCommunicationTypeSelectionChanged(TSharedPtr<FString> InCommunicationType,ESelectInfo::Type InSelectInfo)
```

AST · строки 150–163

```
152 Вызывает check(CommunicationTypeTextBlock.IsValid())
154 Если (ensure(InCommunicationType.IsValid()))
156   Вызывает CommunicationTypeTextBlock->SetText(FText::FromString(*InCommunicationType))
158   Если (InSelectInfo != ESelectInfo::Direct)
160     Вызывает OnCommunicationTypeSelected.ExecuteIfBound()
```

<a id="sym-874468"></a>

## SDMXCommunicationTypeComboBox::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/Widgets/SDMXCommunicationTypeComboBox.h, строка 26 · function

```
SDMXCommunicationTypeComboBox::SLATE_BEGIN_ARGS(SDMXCommunicationTypeComboBox)
```

AST · строки 26–28

```
27 Инициализирует — : _InitialCommunicationType(EDMXCommunicationType::InternalOnly)
28 Пустое тело функции.
```

<a id="sym-874469"></a>

## SDMXCommunicationTypeComboBox::SLATE_ARGUMENT

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/Widgets/SDMXCommunicationTypeComboBox.h, строка 30 · prototype

```
SDMXCommunicationTypeComboBox::SLATE_ARGUMENT(TArray<EDMXCommunicationType>,CommunicationTypes)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-874470"></a>

## SDMXCommunicationTypeComboBox::GetSelectedCommunicationType

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/Widgets/SDMXCommunicationTypeComboBox.h, строка 42 · prototype

```
EDMXCommunicationType SDMXCommunicationTypeComboBox::GetSelectedCommunicationType() const
```

[Разбор связанной реализации](symbols-0875.md#sym-874464)

Комментарий исходника

```
Returns the selected Communication Type
```

<a id="sym-874471"></a>

## SDMXCommunicationTypeComboBox::SetCommunicationTypesInternal

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/Widgets/SDMXCommunicationTypeComboBox.h, строка 46 · prototype

```
void SDMXCommunicationTypeComboBox::SetCommunicationTypesInternal(const TArray<EDMXCommunicationType> & NewCommunicationTypes)
```

[Разбор связанной реализации](symbols-0875.md#sym-874462)

Комментарий исходника

```
Sets the communication type but doesn't raise an external event, useful for initialization
```

<a id="sym-874472"></a>

## SDMXCommunicationTypeComboBox::GenerateOptionsSource

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/Widgets/SDMXCommunicationTypeComboBox.h, строка 49 · prototype

```
void SDMXCommunicationTypeComboBox::GenerateOptionsSource(const TArray<EDMXCommunicationType> & CommunicationTypes)
```

[Разбор связанной реализации](symbols-0875.md#sym-874465)

Комментарий исходника

```
Generates the CommunicationTypesSource from the provided Communication Types
```

<a id="sym-874473"></a>

## SDMXCommunicationTypeComboBox::GenerateCommunicationTypeComboBoxEntry

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/Widgets/SDMXCommunicationTypeComboBox.h, строка 52 · prototype

```
TSharedRef<SWidget> SDMXCommunicationTypeComboBox::GenerateCommunicationTypeComboBoxEntry(TSharedPtr<FString> InCommunicationTypeString)
```

[Разбор связанной реализации](symbols-0875.md#sym-874466)

Комментарий исходника

```
Called when the combo box creates its entries
```

<a id="sym-874474"></a>

## SDMXCommunicationTypeComboBox::HandleCommunicationTypeSelectionChanged

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/Widgets/SDMXCommunicationTypeComboBox.h, строка 55 · prototype

```
void SDMXCommunicationTypeComboBox::HandleCommunicationTypeSelectionChanged(TSharedPtr<FString> InCommunicationTypeString,ESelectInfo::Type InSelectInfo)
```

[Разбор связанной реализации](symbols-0875.md#sym-874467)

Комментарий исходника

```
Called when the communication type in the combo box changed
```

<a id="sym-874475"></a>

## SDMXDelayEditWidget::Construct

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/Widgets/SDMXDelayEditWidget.cpp, строка 17 · function

```
void SDMXDelayEditWidget::Construct(const FArguments & InArgs)
```

AST · строки 17–95

```
19 Записывает в OnDelayChanged значение InArgs._OnDelayChanged
20 Записывает в OnDelayFrameRateChanged значение InArgs._OnDelayFrameRateChanged
22 Записывает в Delay значение InArgs._InitialDelay
23 Записывает в DelayFrameRate значение InArgs._InitialDelayFrameRate
25 Объявляет — const FText InitialDelayText = FText::FromString(FString::SanitizeFloat(Delay));
27 Объявляет — const TAttribute<EVisibility> FPSVisiblityAttribute = TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateLambda([this]() { return DelayFrameRate.AsDecimal() == 1.f ? EVisibility::Collapsed : EVisibility::Visible; }));
33 Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SAssignNew(ValueEditBox, SEditableTextBox) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .Text(InitialDelayText) .OnVerifyTextChanged(this, &SDMXDelayEditWidget::OnVerifyValueTextChanged) .OnTextCommitted(this, &SDMXDelayEditWidget::OnValueTextCommitted) ] + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(8.f, 0.f, 8.f, 0.f) .AutoWidth() [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .Text_Lambda([this] { if (Delay == 1.0) { return LOCTEXT("FramesPerSecondLabelSingular", "frame at"); } else { return LOCTEXT("FramesPerSecondLabelPlural", "frames at"); } }) .Visibility(FPSVisiblityAttribute) ] + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ SNew(SComboButton) .OnGetMenuContent(this, &SDMXDelayEditWidget::GenerateDelayTypeMenu) .ButtonContent() [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .Text_Lambda([this]() { const double DelayFrameRateDecimal = DelayFrameRate.AsDecimal(); if (DelayFrameRateDecimal == 1.0) { return LOCTEXT("SecondsLabel", "Seconds"); } else { return FText::Format(LOCTEXT("FramesPerSecond", "{0} Frames Per Second"), DelayFrameRateDecimal); } }) ] ] ]
```

<a id="sym-874476"></a>

## SDMXDelayEditWidget::Construct::__anon8ee2c8bd0102

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/Widgets/SDMXDelayEditWidget.cpp, строка 28 · function

```
SDMXDelayEditWidget::Construct::__anon8ee2c8bd0102()
```

Лямбда AST · строки 28–30

```
27 Захват лямбды — [this]
29 Возвращает DelayFrameRate.AsDecimal() == 1.f ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-874477"></a>

## SDMXDelayEditWidget::Construct::__anon8ee2c8bd0202

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/Widgets/SDMXDelayEditWidget.cpp, строка 56 · function

```
SDMXDelayEditWidget::Construct::__anon8ee2c8bd0202
```

Лямбда AST · строки 56–65

```
55 Захват лямбды — [this]
57 Если (Delay == 1.0)
59   Возвращает LOCTEXT("FramesPerSecondLabelSingular", "frame at")
61 Иначе
63   Возвращает LOCTEXT("FramesPerSecondLabelPlural", "frames at")
```

<a id="sym-874478"></a>

## SDMXDelayEditWidget::Construct::__anon8ee2c8bd0302

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/Widgets/SDMXDelayEditWidget.cpp, строка 81 · function

```
SDMXDelayEditWidget::Construct::__anon8ee2c8bd0302()
```

Лямбда AST · строки 81–91

```
80 Захват лямбды — [this]
82 Объявляет — const double DelayFrameRateDecimal = DelayFrameRate.AsDecimal();
83 Если (DelayFrameRateDecimal == 1.0)
85   Возвращает LOCTEXT("SecondsLabel", "Seconds")
87 Иначе
89   Возвращает FText::Format(LOCTEXT("FramesPerSecond", "{0} Frames Per Second"), DelayFrameRateDecimal)
```

<a id="sym-874479"></a>

## SDMXDelayEditWidget::GetDelay

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/Widgets/SDMXDelayEditWidget.cpp, строка 97 · function

```
double SDMXDelayEditWidget::GetDelay() const
```

AST · строки 97–100

```
99 Возвращает Delay
```

<a id="sym-874480"></a>

## SDMXDelayEditWidget::GetDelayFrameRate

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/Widgets/SDMXDelayEditWidget.cpp, строка 102 · function

```
FFrameRate SDMXDelayEditWidget::GetDelayFrameRate() const
```

AST · строки 102–105

```
104 Возвращает DelayFrameRate
```

<a id="sym-874481"></a>

## SDMXDelayEditWidget::GenerateDelayTypeMenu

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/Widgets/SDMXDelayEditWidget.cpp, строка 107 · function

```
TSharedRef<SWidget> SDMXDelayEditWidget::GenerateDelayTypeMenu()
```

AST · строки 107–171

```
109 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
111 Объявляет — const FFrameRate OneFramePerSecond = FFrameRate(1, 1);
112 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("Seconds", "As Seconds"), LOCTEXT("SecondsDescription", "Sets the delay to Seconds"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SDMXDelayEditWidget::OnDelayTypeChanged, OneFramePerSecond)) )
120 Вызывает MenuBuilder.AddMenuSeparator()
122 Объявляет — TArray<FCommonFrameRateInfo> CommonFrameRates;
123 Перебор — for (const FCommonFrameRateInfo& Info : FCommonFrameRates::GetAll())
125   Вызывает CommonFrameRates.Add(Info)
128 Вызывает CommonFrameRates.Sort( [](const FCommonFrameRateInfo& A, const FCommonFrameRateInfo& B) { return A.FrameRate.AsDecimal() < B.FrameRate.AsDecimal(); } )
135 Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("RecommendedRates", "As Frame Rate"))
137 Перебор — for (const FCommonFrameRateInfo& Info : CommonFrameRates)
139   Вызывает MenuBuilder.AddMenuEntry( Info.DisplayName, Info.Description, FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SDMXDelayEditWidget::OnDelayTypeChanged, Info.FrameRate), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SDMXDelayEditWidget::IsSameDelayType, Info.FrameRate) ), NAME_None, EUserInterfaceActionType::RadioButton )
153 Вызывает MenuBuilder.AddWidget( SNew(SBox) .HAlign(HAlign_Right) .MaxDesiredWidth(100.f) [ SNew(SFrameRateEntryBox) .Value_Lambda([this] { return DelayFrameRate; }) .OnValueChanged(this, &SDMXDelayEditWidget::OnDelayTypeChanged) ], LOCTEXT("CustomFramerateDisplayLabel", "Custom") )
168 Вызывает MenuBuilder.EndSection()
170 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-874482"></a>

## SDMXDelayEditWidget::GenerateDelayTypeMenu::__anon8ee2c8bd0402

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/Widgets/SDMXDelayEditWidget.cpp, строка 130 · function

```
SDMXDelayEditWidget::GenerateDelayTypeMenu::__anon8ee2c8bd0402(const FCommonFrameRateInfo& A, const FCommonFrameRateInfo& B)
```

Лямбда AST · строки 130–132

```
129 Захват лямбды — []
131 Возвращает A.FrameRate.AsDecimal() < B.FrameRate.AsDecimal()
```

<a id="sym-874483"></a>

## SDMXDelayEditWidget::GenerateDelayTypeMenu::__anon8ee2c8bd0502

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/Widgets/SDMXDelayEditWidget.cpp, строка 160 · function

```
SDMXDelayEditWidget::GenerateDelayTypeMenu::__anon8ee2c8bd0502
```

Лямбда AST · строки 160–162

```
159 Захват лямбды — [this]
161 Возвращает DelayFrameRate
```

<a id="sym-874484"></a>

## SDMXDelayEditWidget::OnDelayTypeChanged

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/Widgets/SDMXDelayEditWidget.cpp, строка 173 · function

```
void SDMXDelayEditWidget::OnDelayTypeChanged(FFrameRate NewDelayFrameRate)
```

AST · строки 173–178

```
175 Записывает в DelayFrameRate значение NewDelayFrameRate
177 Вызывает OnDelayFrameRateChanged.ExecuteIfBound()
```

<a id="sym-874485"></a>

## SDMXDelayEditWidget::IsSameDelayType

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/Widgets/SDMXDelayEditWidget.cpp, строка 180 · function

```
bool SDMXDelayEditWidget::IsSameDelayType(FFrameRate FrameRate) const
```

AST · строки 180–188

```
182 Если (DelayFrameRate == FrameRate)
184   Возвращает true
187 Возвращает false
```

<a id="sym-874486"></a>

## SDMXDelayEditWidget::OnVerifyValueTextChanged

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/Widgets/SDMXDelayEditWidget.cpp, строка 190 · function

```
bool SDMXDelayEditWidget::OnVerifyValueTextChanged(const FText & InNewText,FText & OutErrorMessage)
```

AST · строки 190–205

```
192 Объявляет — FString StringValue = InNewText.ToString();
193 Объявляет — int32 Value;
194 Если (LexTryParseString<int32>(Value, *StringValue))
196   Если (Value >= 0.0)
198     Записывает в OutErrorMessage значение FText::GetEmpty()
199     Возвращает true
203 Записывает в OutErrorMessage значение LOCTEXT("InvalidValueError", "Only numeric values > 0 are supported")
204 Возвращает false
```

<a id="sym-874487"></a>

## SDMXDelayEditWidget::OnValueTextCommitted

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/Widgets/SDMXDelayEditWidget.cpp, строка 207 · function

```
void SDMXDelayEditWidget::OnValueTextCommitted(const FText & InNewText,ETextCommit::Type InTextCommit)
```

AST · строки 207–223

```
209 Объявляет — FString StringValue = InNewText.ToString();
210 Объявляет — double Value;
211 Если (LexTryParseString<double>(Value, *StringValue))
213   Если (Value >= 0.0)
215     Записывает в Delay значение Value
217     Объявляет — const FText ValueText = FText::FromString(FString::SanitizeFloat(Delay));
218     Вызывает ValueEditBox->SetText(ValueText)
220     Вызывает OnDelayChanged.ExecuteIfBound()
```

<a id="sym-874488"></a>

## SDMXDelayEditWidget::DisplayAsFramesPerSecond

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/Widgets/SDMXDelayEditWidget.cpp, строка 225 · function

```
bool SDMXDelayEditWidget::DisplayAsFramesPerSecond() const
```

AST · строки 225–230

```
227 Объявляет — const double Value = DelayFrameRate.AsDecimal() / Delay;
229 Возвращает FMath::IsNearlyEqual(Value, 1.0)
```

<a id="sym-874489"></a>

## SDMXDelayEditWidget::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/Widgets/SDMXDelayEditWidget.h, строка 19 · function

```
SDMXDelayEditWidget::SLATE_BEGIN_ARGS(SDMXDelayEditWidget)
```

AST · строки 19–20

```
20 Пустое тело функции.
```

<a id="sym-874490"></a>

## SDMXDelayEditWidget::SLATE_ARGUMENT

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/Widgets/SDMXDelayEditWidget.h, строка 23 · prototype

```
SDMXDelayEditWidget::SLATE_ARGUMENT(double,InitialDelay)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
The initially displayed delay in seconds
```

<a id="sym-874491"></a>

## SDMXDelayEditWidget::GetDelay

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/Widgets/SDMXDelayEditWidget.h, строка 40 · prototype

```
double SDMXDelayEditWidget::GetDelay() const
```

[Разбор связанной реализации](symbols-0875.md#sym-874479)

Комментарий исходника

```
Returns the delay in seconds
```

<a id="sym-874492"></a>

## SDMXDelayEditWidget::GetDelayFrameRate

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/Widgets/SDMXDelayEditWidget.h, строка 43 · prototype

```
FFrameRate SDMXDelayEditWidget::GetDelayFrameRate() const
```

[Разбор связанной реализации](symbols-0875.md#sym-874480)

Комментарий исходника

```
Returns the delay frame rate
```

<a id="sym-874493"></a>

## SDMXDelayEditWidget::GenerateDelayTypeMenu

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/Widgets/SDMXDelayEditWidget.h, строка 47 · prototype

```
TSharedRef<SWidget> SDMXDelayEditWidget::GenerateDelayTypeMenu()
```

[Разбор связанной реализации](symbols-0875.md#sym-874481)

Комментарий исходника

```
Generates the menu to select a Type
```

<a id="sym-874494"></a>

## SDMXDelayEditWidget::OnVerifyValueTextChanged

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/Widgets/SDMXDelayEditWidget.h, строка 50 · prototype

```
bool SDMXDelayEditWidget::OnVerifyValueTextChanged(const FText & InNewText,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-0875.md#sym-874486)

Комментарий исходника

```
Called when the value text changed but was not commited
```

<a id="sym-874495"></a>

## SDMXDelayEditWidget::OnValueTextCommitted

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/Widgets/SDMXDelayEditWidget.h, строка 53 · prototype

```
void SDMXDelayEditWidget::OnValueTextCommitted(const FText & InNewText,ETextCommit::Type InTextCommit)
```

[Разбор связанной реализации](symbols-0875.md#sym-874487)

Комментарий исходника

```
Called when the value text was commited
```

<a id="sym-874496"></a>

## SDMXDelayEditWidget::OnDelayTypeChanged

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/Widgets/SDMXDelayEditWidget.h, строка 56 · prototype

```
void SDMXDelayEditWidget::OnDelayTypeChanged(FFrameRate NewDelayFrameRate)
```

[Разбор связанной реализации](symbols-0875.md#sym-874484)

Комментарий исходника

```
Called when the delay Type changed
```

<a id="sym-874497"></a>

## SDMXDelayEditWidget::IsSameDelayType

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/Widgets/SDMXDelayEditWidget.h, строка 59 · prototype

```
bool SDMXDelayEditWidget::IsSameDelayType(FFrameRate FrameRate) const
```

[Разбор связанной реализации](symbols-0875.md#sym-874485)

Комментарий исходника

```
Called to test if the delay Type is the same as the selected one
```

<a id="sym-874498"></a>

## SDMXDelayEditWidget::DisplayAsFramesPerSecond

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/Widgets/SDMXDelayEditWidget.h, строка 62 · prototype

```
bool SDMXDelayEditWidget::DisplayAsFramesPerSecond() const
```

[Разбор связанной реализации](symbols-0875.md#sym-874488)

Комментарий исходника

```
Returns true if values should be displayed as frames per second
```

<a id="sym-874499"></a>

## SDMXIPAddressEditWidget::Construct

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/Widgets/SDMXIPAddressEditWidget.cpp, строка 16 · function

```
void SDMXIPAddressEditWidget::Construct(const FArguments & InArgs)
```

AST · строки 16–48

```
18 Записывает в OnIPAddressSelectedDelegate значение InArgs._OnIPAddressSelected
20 Записывает в LocalAdapterAddressSource значение FDMXProtocolUtils::GetLocalNetworkInterfaceCardIPs()
22 Объявляет — const TSharedRef<SEditableTextBox> IPAddressEditTextBox = SAssignNew(IPAddressEditableTextBlock, SEditableTextBox) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .Text(FText::FromString(InArgs._InitialValue)) .OnTextCommitted(this, &SDMXIPAddressEditWidget::OnIPAddressTextCommmited);
27 Если (InArgs._bShowLocalNICComboBox)
29   Операция — ChildSlot [ SAssignNew(LocalAdapterAddressComboBox, SComboBox<TSharedPtr<FString>>) .OptionsSource(&LocalAdapterAddressSource) .OnGenerateWidget(this, &SDMXIPAddressEditWidget::GenerateLocalAdapterAddressComboBoxEntry) .OnSelectionChanged(this, &SDMXIPAddressEditWidget::OnIpAddressSelected) .Content() [ IPAddressEditTextBox ] ]
41 Иначе
43   Операция — ChildSlot [ IPAddressEditTextBox ]
```

<a id="sym-874500"></a>

## SDMXIPAddressEditWidget::GetSelectedIPAddress

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/Widgets/SDMXIPAddressEditWidget.cpp, строка 50 · function

```
FString SDMXIPAddressEditWidget::GetSelectedIPAddress() const
```

AST · строки 50–53

```
52 Возвращает IPAddressEditableTextBlock->GetText().ToString()
```

<a id="sym-874501"></a>

## SDMXIPAddressEditWidget::OnIpAddressSelected

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/Widgets/SDMXIPAddressEditWidget.cpp, строка 55 · function

```
void SDMXIPAddressEditWidget::OnIpAddressSelected(TSharedPtr<FString> InAddress,ESelectInfo::Type InType)
```

AST · строки 55–63

```
57 Объявляет — TSharedPtr<FString> SelectedIPAddress = LocalAdapterAddressComboBox->GetSelectedItem();
58 Если (SelectedIPAddress.IsValid())
60   Вызывает IPAddressEditableTextBlock->SetText(FText::FromString(*SelectedIPAddress))
61   Вызывает OnIPAddressSelectedDelegate.ExecuteIfBound()
```

<a id="sym-874502"></a>

## SDMXIPAddressEditWidget::OnIPAddressTextCommmited

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/Widgets/SDMXIPAddressEditWidget.cpp, строка 65 · function

```
void SDMXIPAddressEditWidget::OnIPAddressTextCommmited(const FText &,ETextCommit::Type)
```

Передаёт управление OnIPAddressSelectedDelegate.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 65–68

```
67 Вызывает OnIPAddressSelectedDelegate.ExecuteIfBound()
```

<a id="sym-874503"></a>

## SDMXIPAddressEditWidget::GenerateLocalAdapterAddressComboBoxEntry

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/Widgets/SDMXIPAddressEditWidget.cpp, строка 70 · function

```
TSharedRef<SWidget> SDMXIPAddressEditWidget::GenerateLocalAdapterAddressComboBoxEntry(TSharedPtr<FString> InAddress)
```

AST · строки 70–76

```
72 Возвращает SNew(STextBlock) .Text(FText::FromString(*InAddress)) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont")))
```

<a id="sym-874504"></a>

## SDMXIPAddressEditWidget::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/Widgets/SDMXIPAddressEditWidget.h, строка 22 · function

```
SDMXIPAddressEditWidget::SLATE_BEGIN_ARGS(SDMXIPAddressEditWidget)
```

AST · строки 22–24

```
23 Инициализирует — : _bShowLocalNICComboBox(false)
24 Пустое тело функции.
```

<a id="sym-874505"></a>

## SDMXIPAddressEditWidget::SLATE_ARGUMENT

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/Widgets/SDMXIPAddressEditWidget.h, строка 26 · prototype

```
SDMXIPAddressEditWidget::SLATE_ARGUMENT(FString,InitialValue)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-874506"></a>

## SDMXIPAddressEditWidget::GetSelectedIPAddress

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/Widgets/SDMXIPAddressEditWidget.h, строка 39 · prototype

```
FString SDMXIPAddressEditWidget::GetSelectedIPAddress() const
```

[Разбор связанной реализации](symbols-0875.md#sym-874500)

Комментарий исходника

```
Returns the selected IP Address
```

<a id="sym-874507"></a>

## SDMXIPAddressEditWidget::OnIpAddressSelected

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/Widgets/SDMXIPAddressEditWidget.h, строка 43 · prototype

```
void SDMXIPAddressEditWidget::OnIpAddressSelected(TSharedPtr<FString> InAddress,ESelectInfo::Type InType)
```

[Разбор связанной реализации](symbols-0875.md#sym-874501)

Комментарий исходника

```
Handles changes in the local adapter address combo box
```

<a id="sym-874508"></a>

## SDMXIPAddressEditWidget::OnIPAddressTextCommmited

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/Widgets/SDMXIPAddressEditWidget.h, строка 46 · prototype

```
void SDMXIPAddressEditWidget::OnIPAddressTextCommmited(const FText &,ETextCommit::Type)
```

[Разбор связанной реализации](symbols-0875.md#sym-874502)

Комментарий исходника

```
Called when the IP Address was commited in the editable text block
```

<a id="sym-874509"></a>

## SDMXIPAddressEditWidget::GenerateLocalAdapterAddressComboBoxEntry

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/Widgets/SDMXIPAddressEditWidget.h, строка 49 · prototype

```
TSharedRef<SWidget> SDMXIPAddressEditWidget::GenerateLocalAdapterAddressComboBoxEntry(TSharedPtr<FString> InAddress)
```

[Разбор связанной реализации](symbols-0875.md#sym-874503)

Комментарий исходника

```
Generates an entry in the local adapter address combo box
```

<a id="sym-874510"></a>

## SDMXProtocolNameComboBox::Construct

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/Widgets/SDMXProtocolNameComboBox.cpp, строка 12 · function

```
void SDMXProtocolNameComboBox::Construct(const FArguments & InArgs)
```

AST · строки 12–64

```
14 Записывает в OnProtocolNameSelected значение InArgs._OnProtocolNameSelected
17 Объявляет — FDMXProtocolModule& DMXProtocolModule = FModuleManager::GetModuleChecked<FDMXProtocolModule>("DMXProtocol");
18 Объявляет — const TMap<FName, IDMXProtocolFactory*>& Protocols = DMXProtocolModule.GetProtocolFactories();
20 Объявляет — TArray<FName> ProtocolNames;
21 Вызывает Protocols.GenerateKeyArray(ProtocolNames)
23 Объявляет — TSharedPtr<FString> InitiallySelectedItem;
24 Перебор — for (const FName& ProtocolName : ProtocolNames)
26   Объявляет — TSharedRef<FString> ProtocolNameString = MakeShared<FString>(ProtocolName.ToString());
27   Вызывает ProtocolNamesSource.Add(ProtocolNameString)
28   Вызывает StringToProtocolMap.Add(ProtocolNameString, ProtocolName)
30   Если (ProtocolName == InArgs._InitiallySelectedProtocolName)
32     Записывает в InitiallySelectedItem значение ProtocolNameString
36 Если (!InitiallySelectedItem.IsValid())
38   Если (ProtocolNamesSource.Num() > 0)
40     Записывает в InitiallySelectedItem значение ProtocolNamesSource[0]
42   Иначе
44     Вызывает ProtocolNamesSource.Add(MakeShared<FString>(TEXT("No protocols available")))
45     Записывает в InitiallySelectedItem значение ProtocolNamesSource[0]
48 Вызывает check(InitiallySelectedItem.IsValid())
50 Операция — ChildSlot [ SAssignNew(ProtocolNameComboBox, SComboBox<TSharedRef<FString>>) .OptionsSource(&ProtocolNamesSource) .InitiallySelectedItem(InitiallySelectedItem) .OnGenerateWidget(this, &SDMXProtocolNameComboBox::GenerateProtocolNameComboBoxEntry) .OnSelectionChanged(this, &SDMXProtocolNameComboBox::HandleProtocolNameSelectionChanged) .Content() [ SAssignNew(ProtocolNameTextBlock, STextBlock) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .Text(FText::FromString(*InitiallySelectedItem)) ] ]
```

<a id="sym-874511"></a>

## SDMXProtocolNameComboBox::GetSelectedProtocolName

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/Widgets/SDMXProtocolNameComboBox.cpp, строка 66 · function

```
FName SDMXProtocolNameComboBox::GetSelectedProtocolName() const
```

AST · строки 66–74

```
68 Вызывает check(ProtocolNameComboBox.IsValid())
70 Объявляет — TSharedPtr<FString> SelectedItem = ProtocolNameComboBox->GetSelectedItem();
71 Вызывает check(SelectedItem.IsValid())
73 Возвращает StringToProtocolMap.FindChecked(SelectedItem.ToSharedRef())
```

<a id="sym-874512"></a>

## SDMXProtocolNameComboBox::GenerateProtocolNameComboBoxEntry

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/Widgets/SDMXProtocolNameComboBox.cpp, строка 76 · function

```
TSharedRef<SWidget> SDMXProtocolNameComboBox::GenerateProtocolNameComboBoxEntry(TSharedRef<FString> InProtocolNameString)
```

AST · строки 76–82

```
78 Возвращает SNew(STextBlock) .Text(FText::FromString(*InProtocolNameString)) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont")))
```

<a id="sym-874513"></a>

## SDMXProtocolNameComboBox::HandleProtocolNameSelectionChanged

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/Widgets/SDMXProtocolNameComboBox.cpp, строка 84 · function

```
void SDMXProtocolNameComboBox::HandleProtocolNameSelectionChanged(TSharedPtr<FString> InProtocolNameString,ESelectInfo::Type InSelectInfo)
```

AST · строки 84–91

```
86 Вызывает check(ProtocolNameTextBlock.IsValid())
88 Вызывает ProtocolNameTextBlock->SetText(FText::FromString(*InProtocolNameString))
90 Вызывает OnProtocolNameSelected.ExecuteIfBound()
```

<a id="sym-874514"></a>

## SDMXProtocolNameComboBox::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/Widgets/SDMXProtocolNameComboBox.h, строка 18 · function

```
SDMXProtocolNameComboBox::SLATE_BEGIN_ARGS(SDMXProtocolNameComboBox)
```

AST · строки 18–19

```
19 Пустое тело функции.
```

<a id="sym-874515"></a>

## SDMXProtocolNameComboBox::SLATE_ARGUMENT

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/Widgets/SDMXProtocolNameComboBox.h, строка 21 · prototype

```
SDMXProtocolNameComboBox::SLATE_ARGUMENT(FName,InitiallySelectedProtocolName)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-874516"></a>

## SDMXProtocolNameComboBox::GetSelectedProtocolName

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/Widgets/SDMXProtocolNameComboBox.h, строка 31 · prototype

```
FName SDMXProtocolNameComboBox::GetSelectedProtocolName() const
```

[Разбор связанной реализации](symbols-0875.md#sym-874511)

Комментарий исходника

```
Returns the selected Communication Type
```

<a id="sym-874517"></a>

## SDMXProtocolNameComboBox::GenerateProtocolNameComboBoxEntry

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/Widgets/SDMXProtocolNameComboBox.h, строка 34 · prototype

```
TSharedRef<SWidget> SDMXProtocolNameComboBox::GenerateProtocolNameComboBoxEntry(TSharedRef<FString> InProtocolNameString)
```

[Разбор связанной реализации](symbols-0875.md#sym-874512)

<a id="sym-874518"></a>

## SDMXProtocolNameComboBox::HandleProtocolNameSelectionChanged

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/DetailsCustomizations/Widgets/SDMXProtocolNameComboBox.h, строка 36 · prototype

```
void SDMXProtocolNameComboBox::HandleProtocolNameSelectionChanged(TSharedPtr<FString> InProtocolNameString,ESelectInfo::Type InSelectInfo)
```

[Разбор связанной реализации](symbols-0875.md#sym-874513)

<a id="sym-874519"></a>

## FDMXPortSelectorItem::CreateTitleRowItem

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/Widgets/SDMXPortSelector.cpp, строка 15 · function

```
TSharedRef<FDMXPortSelectorItem> FDMXPortSelectorItem::CreateTitleRowItem(const FString & TitleString)
```

AST · строки 15–23

```
17 Объявляет — TSharedRef<FDMXPortSelectorItem> NewItem = MakeShared<FDMXPortSelectorItem>();
19 Записывает в NewItem->ItemName значение TitleString
20 Записывает в NewItem->Type значение EDMXPortSelectorItemType::TitleRow
22 Возвращает NewItem
```

<a id="sym-874520"></a>

## FDMXPortSelectorItem::CreateItem

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/Widgets/SDMXPortSelector.cpp, строка 25 · function

```
TSharedRef<FDMXPortSelectorItem> FDMXPortSelectorItem::CreateItem(const FDMXInputPortConfig & InInputPortConfig)
```

AST · строки 25–35

```
27 Объявляет — TSharedRef<FDMXPortSelectorItem> NewItem = MakeShared<FDMXPortSelectorItem>();
29 Записывает в NewItem->ItemName значение InInputPortConfig.GetPortName()
30 Записывает в NewItem->PortGuid значение InInputPortConfig.GetPortGuid()
31 Записывает в NewItem->Type значение EDMXPortSelectorItemType::Input
33 Вызывает check(NewItem->PortGuid.IsValid())
34 Возвращает NewItem
```

<a id="sym-874521"></a>

## FDMXPortSelectorItem::CreateItem

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/Widgets/SDMXPortSelector.cpp, строка 37 · function

```
TSharedRef<FDMXPortSelectorItem> FDMXPortSelectorItem::CreateItem(const FDMXOutputPortConfig & InOutputPortConfig)
```

AST · строки 37–47

```
39 Объявляет — TSharedRef<FDMXPortSelectorItem> NewItem = MakeShared<FDMXPortSelectorItem>();
41 Записывает в NewItem->ItemName значение InOutputPortConfig.GetPortName()
42 Записывает в NewItem->PortGuid значение InOutputPortConfig.GetPortGuid()
43 Записывает в NewItem->Type значение EDMXPortSelectorItemType::Output
45 Вызывает check(NewItem->PortGuid.IsValid())
46 Возвращает NewItem
```

<a id="sym-874522"></a>

## SDMXPortSelector::Construct

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/Widgets/SDMXPortSelector.cpp, строка 49 · function

```
void SDMXPortSelector::Construct(const FArguments & InArgs)
```

AST · строки 49–76

```
51 Записывает в Mode значение InArgs._Mode
52 Записывает в OnPortSelected значение InArgs._OnPortSelected
55 Объявляет — UDMXProtocolSettings* ProtocolSettings = GetMutableDefault<UDMXProtocolSettings>();
56 Вызывает check(ProtocolSettings)
58 Вызывает FDMXPortManager::Get().OnPortsChanged.AddSP(this, &SDMXPortSelector::OnPortsChanged)
60 Операция — ChildSlot [ SAssignNew(ContentBorder, SBorder) .BorderImage(FAppStyle::GetBrush("NoBorder")) ]
66 Вызывает GenerateWidgetsFromPorts()
68 Объявляет — TSharedPtr<FDMXPortSelectorItem> InitialSelection = FindPortItem(InArgs._InitialSelection);
69 Если (InitialSelection.IsValid())
71   Вызывает check(PortNameComboBox.IsValid())
72   Вызывает PortNameComboBox->SetSelectedItem(InitialSelection)
75 Записывает в bIsUnderConstruction значение false
```

<a id="sym-874523"></a>

## SDMXPortSelector::IsInputPortSelected

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/Widgets/SDMXPortSelector.cpp, строка 78 · function

```
bool SDMXPortSelector::IsInputPortSelected() const
```

AST · строки 78–90

```
80 Если (!bHasMultipleValues)
82   Объявляет — const TSharedPtr<FDMXPortSelectorItem> CurrentSelection = PortNameComboBox->GetSelectedItem();
83   Если (CurrentSelection.IsValid())
85     Возвращает CurrentSelection->GetType() == EDMXPortSelectorItemType::Input
89 Возвращает false
```

<a id="sym-874524"></a>

## SDMXPortSelector::IsOutputPortSelected

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/Widgets/SDMXPortSelector.cpp, строка 92 · function

```
bool SDMXPortSelector::IsOutputPortSelected() const
```

AST · строки 92–104

```
94 Если (!bHasMultipleValues)
96   Объявляет — const TSharedPtr<FDMXPortSelectorItem> CurrentSelection = PortNameComboBox->GetSelectedItem();
97   Если (CurrentSelection.IsValid())
99     Возвращает CurrentSelection->GetType() == EDMXPortSelectorItemType::Output
103 Возвращает false
```

<a id="sym-874525"></a>

## SDMXPortSelector::GetSelectedInputPort

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/Widgets/SDMXPortSelector.cpp, строка 106 · function

```
FDMXInputPortSharedPtr SDMXPortSelector::GetSelectedInputPort() const
```

AST · строки 106–128

```
108 Если (!bHasMultipleValues)
110   Объявляет — const TSharedPtr<FDMXPortSelectorItem> CurrentSelection = PortNameComboBox->GetSelectedItem();
111   Если (CurrentSelection.IsValid() && CurrentSelection->GetType() == EDMXPortSelectorItemType::Input)
114     Объявляет — const TArray<FDMXInputPortSharedRef>& InputPorts = FDMXPortManager::Get().GetInputPorts();
116     Объявляет — const FDMXInputPortSharedRef* SelectedPortPtr = InputPorts.FindByPredicate([&CurrentSelection](const FDMXInputPortSharedRef& InputPort) { return InputPort->GetPortGuid() == CurrentSelection->GetGuid(); });
120     Если (SelectedPortPtr)
122       Возвращает *SelectedPortPtr
127 Возвращает nullptr
```

<a id="sym-874526"></a>

## SDMXPortSelector::GetSelectedInputPort::__anondbde0fe90102

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/Widgets/SDMXPortSelector.cpp, строка 116 · function

```
SDMXPortSelector::GetSelectedInputPort::__anondbde0fe90102(const FDMXInputPortSharedRef& InputPort)
```

Лямбда AST · строки 116–118

```
116 Захват лямбды — [&CurrentSelection]
117 Возвращает InputPort->GetPortGuid() == CurrentSelection->GetGuid()
```

<a id="sym-874527"></a>

## SDMXPortSelector::GetSelectedOutputPort

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/Widgets/SDMXPortSelector.cpp, строка 130 · function

```
FDMXOutputPortSharedPtr SDMXPortSelector::GetSelectedOutputPort() const
```

AST · строки 130–152

```
132 Если (!bHasMultipleValues)
134   Объявляет — const TSharedPtr<FDMXPortSelectorItem> CurrentSelection = PortNameComboBox->GetSelectedItem();
135   Если (CurrentSelection.IsValid() && CurrentSelection->GetType() == EDMXPortSelectorItemType::Output)
138     Объявляет — const TArray<FDMXOutputPortSharedRef>& OutputPorts = FDMXPortManager::Get().GetOutputPorts();
140     Объявляет — const FDMXOutputPortSharedRef* SelectedPortPtr = OutputPorts.FindByPredicate([&CurrentSelection](const FDMXOutputPortSharedRef& OutputPort) { return OutputPort->GetPortGuid() == CurrentSelection->GetGuid(); });
144     Если (SelectedPortPtr)
146       Возвращает *SelectedPortPtr
151 Возвращает nullptr
```

<a id="sym-874528"></a>

## SDMXPortSelector::GetSelectedOutputPort::__anondbde0fe90202

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/Widgets/SDMXPortSelector.cpp, строка 140 · function

```
SDMXPortSelector::GetSelectedOutputPort::__anondbde0fe90202(const FDMXOutputPortSharedRef& OutputPort)
```

Лямбда AST · строки 140–142

```
140 Захват лямбды — [&CurrentSelection]
141 Возвращает OutputPort->GetPortGuid() == CurrentSelection->GetGuid()
```

<a id="sym-874529"></a>

## SDMXPortSelector::HasSelection

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/Widgets/SDMXPortSelector.cpp, строка 154 · function

```
bool SDMXPortSelector::HasSelection() const
```

AST · строки 154–157

```
156 Возвращает PortNameComboBox->GetSelectedItem().IsValid()
```

<a id="sym-874530"></a>

## SDMXPortSelector::SelectPort

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/Widgets/SDMXPortSelector.cpp, строка 159 · function

```
void SDMXPortSelector::SelectPort(const FGuid & PortGuid)
```

AST · строки 159–177

```
161 Записывает в bHasMultipleValues значение false
163 Объявляет — TSharedPtr<FDMXPortSelectorItem> PortItem = FindPortItem(PortGuid);
164 Если (PortItem != PortNameComboBox->GetSelectedItem())
166   Если (PortItem.IsValid())
168     Вызывает PortNameComboBox->SetSelectedItem(PortItem)
170   Иначе
172     Вызывает PortNameComboBox->ClearSelection()
175   Вызывает OnPortSelected.ExecuteIfBound()
```

<a id="sym-874531"></a>

## SDMXPortSelector::SetHasMultipleValues

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/Widgets/SDMXPortSelector.cpp, строка 179 · function

```
void SDMXPortSelector::SetHasMultipleValues()
```

AST · строки 179–184

```
181 Записывает в bHasMultipleValues значение true
183 Вызывает PortNameTextBlock->SetText(LOCTEXT("ShowAsMultipleValues", "Mutiple Values"))
```

<a id="sym-874532"></a>

## SDMXPortSelector::GenerateComboBoxEntry

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/Widgets/SDMXPortSelector.cpp, строка 186 · function

```
TSharedRef<SWidget> SDMXPortSelector::GenerateComboBoxEntry(TSharedPtr<FDMXPortSelectorItem> Item)
```

AST · строки 186–205

```
188 Если (Item->IsTitleRow())
190   Возвращает SNew(STextBlock) .Text(FText::FromString(*Item->GetItemName())) .Font(FAppStyle::GetFontStyle("DetailsView.CategoryFontStyle"))
196 Возвращает SNew(SBorder) .BorderImage(FAppStyle::GetBrush("NoBorder")) .Padding(4.f) [ SNew(STextBlock) .Text(FText::FromString(*Item->GetItemName())) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) ]
```

<a id="sym-874533"></a>

## SDMXPortSelector::OnPortItemSelectionChanged

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/Widgets/SDMXPortSelector.cpp, строка 207 · function

```
void SDMXPortSelector::OnPortItemSelectionChanged(TSharedPtr<FDMXPortSelectorItem> Item,ESelectInfo::Type InSelectInfo)
```

AST · строки 207–243

```
209 Вызывает check(PortNameComboBox.IsValid())
210 Вызывает check(PortNameTextBlock.IsValid())
212 Если (Item.IsValid())
214   Записывает в bHasMultipleValues значение false
216   Если (Item->IsTitleRow())
219     Если (RestoreItem.IsValid())
221       Вызывает PortNameComboBox->SetSelectedItem(RestoreItem)
224   Иначе
226     Если (Item.IsValid())
228       Записывает в RestoreItem значение Item
229       Вызывает PortNameTextBlock->SetText(FText::FromString(Item->GetItemName()))
231     Иначе
233       Вызывает PortNameTextBlock->SetText(LOCTEXT("SelectPortPrompt", "Please select a port"))
237     Если (!bIsUnderConstruction)
239       Вызывает OnPortSelected.ExecuteIfBound()
```

<a id="sym-874534"></a>

## SDMXPortSelector::MakeComboBoxSource

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/Widgets/SDMXPortSelector.cpp, строка 245 · function

```
TArray<TSharedPtr<FDMXPortSelectorItem>> SDMXPortSelector::MakeComboBoxSource()
```

AST · строки 245–287

```
247 Объявляет — TArray<TSharedPtr<FDMXPortSelectorItem>> NewComboBoxSource;
249 Объявляет — const UDMXProtocolSettings* ProtocolSettings = GetDefault<UDMXProtocolSettings>();
250 Вызывает check(ProtocolSettings)
252 Если (Mode == EDMXPortSelectorMode::SelectFromAvailableInputs || Mode == EDMXPortSelectorMode::SelectFromAvailableInputsAndOutputs)
255   Вызывает NewComboBoxSource.Add(FDMXPortSelectorItem::CreateTitleRowItem(TEXT("Inputs")))
257   Перебор — for (const FDMXInputPortConfig& InputPortConfig : ProtocolSettings->InputPortConfigs)
260     Если (InputPortConfig.GetPortGuid().IsValid())
262       Объявляет — TSharedRef<FDMXPortSelectorItem> Item = FDMXPortSelectorItem::CreateItem(InputPortConfig);
264       Вызывает NewComboBoxSource.Add(Item)
269 Если (Mode == EDMXPortSelectorMode::SelectFromAvailableOutputs || Mode == EDMXPortSelectorMode::SelectFromAvailableInputsAndOutputs)
272   Вызывает NewComboBoxSource.Add(FDMXPortSelectorItem::CreateTitleRowItem(TEXT("Outputs")))
274   Перебор — for (const FDMXOutputPortConfig& OutputPortConfig : ProtocolSettings->OutputPortConfigs)
277     Если (OutputPortConfig.GetPortGuid().IsValid())
279       Объявляет — TSharedRef<FDMXPortSelectorItem> Item = FDMXPortSelectorItem::CreateItem(OutputPortConfig);
281       Вызывает NewComboBoxSource.Add(Item)
286 Возвращает NewComboBoxSource
```

<a id="sym-874535"></a>

## SDMXPortSelector::GenerateWidgetsFromPorts

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/Widgets/SDMXPortSelector.cpp, строка 289 · function

```
void SDMXPortSelector::GenerateWidgetsFromPorts()
```

AST · строки 289–359

```
291 Объявляет — const FGuid SelectedGuid = [this]() { if (PortNameComboBox.IsValid()) { if (TSharedPtr<FDMXPortSelectorItem> Item = PortNameComboBox->GetSelectedItem()) { return Item->GetGuid(); } } return FGuid(); }();
303 Записывает в ComboBoxSource значение MakeComboBoxSource()
304 Если (ComboBoxSource.Num() > 0)
306   Вызывает ContentBorder->SetContent( SNew(SBox) [ SAssignNew(PortNameComboBox, SComboBox<TSharedPtr<FDMXPortSelectorItem>>) .OptionsSource(&ComboBoxSource) .OnGenerateWidget(this, &SDMXPortSelector::GenerateComboBoxEntry) .OnSelectionChanged(this, &SDMXPortSelector::OnPortItemSelectionChanged) .Content() [ SAssignNew(PortNameTextBlock, STextBlock) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) ] ])
320   Вызывает PortNameComboBox->RefreshOptions()
323   Объявляет — const TSharedPtr<FDMXPortSelectorItem>* SelectedPortItemPtr = ComboBoxSource.FindByPredicate([SelectedGuid](const TSharedPtr<FDMXPortSelectorItem>& Item) { return Item->GetGuid() == SelectedGuid; });
328   Если (SelectedPortItemPtr)
330     Вызывает PortNameComboBox->SetSelectedItem(*SelectedPortItemPtr)
332   Иначе
332     Если (TSharedPtr<FDMXPortSelectorItem> NewSelection = GetFirstPortInComboBoxSource())
335       Вызывает check(NewSelection.IsValid())
338       Вызывает PortNameComboBox->SetSelectedItem(NewSelection)
341 Иначе
343   Вызывает ContentBorder->SetContent( SNew(SBox) [ SAssignNew(PortNameComboBox, SComboBox<TSharedPtr<FDMXPortSelectorItem>>) .OptionsSource(&ComboBoxSource) .Content() [ SAssignNew(PortNameTextBlock, STextBlock) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .Text(LOCTEXT("NoPortsDefinedInProjectSettings", "No DMX ports defined in Project Settings")) ] ])
357   Вызывает PortNameComboBox->ClearSelection()
```

<a id="sym-874536"></a>

## SDMXPortSelector::GenerateWidgetsFromPorts::__anondbde0fe90302

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/Widgets/SDMXPortSelector.cpp, строка 292 · function

```
SDMXPortSelector::GenerateWidgetsFromPorts::__anondbde0fe90302()
```

Лямбда AST · строки 292–301

```
291 Захват лямбды — [this]
293 Если (PortNameComboBox.IsValid())
295   Если (TSharedPtr<FDMXPortSelectorItem> Item = PortNameComboBox->GetSelectedItem())
297     Возвращает Item->GetGuid()
300 Возвращает FGuid()
```

<a id="sym-874537"></a>

## SDMXPortSelector::GenerateWidgetsFromPorts::__anondbde0fe90402

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/Widgets/SDMXPortSelector.cpp, строка 324 · function

```
SDMXPortSelector::GenerateWidgetsFromPorts::__anondbde0fe90402(const TSharedPtr<FDMXPortSelectorItem>& Item)
```

Лямбда AST · строки 324–326

```
323 Захват лямбды — [SelectedGuid]
325 Возвращает Item->GetGuid() == SelectedGuid
```

<a id="sym-874538"></a>

## SDMXPortSelector::FindPortItem

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/Widgets/SDMXPortSelector.cpp, строка 361 · function

```
TSharedPtr<FDMXPortSelectorItem> SDMXPortSelector::FindPortItem(const FGuid & PortGuid) const
```

AST · строки 361–376

```
364 Если (PortGuid.IsValid())
366   Перебор — for (const TSharedPtr<FDMXPortSelectorItem>& Item : ComboBoxSource)
368     Если (Item->GetGuid() == PortGuid)
370       Возвращает Item
375 Возвращает nullptr
```

<a id="sym-874539"></a>

## SDMXPortSelector::GetFirstPortInComboBoxSource

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/Widgets/SDMXPortSelector.cpp, строка 378 · function

```
TSharedPtr<FDMXPortSelectorItem> SDMXPortSelector::GetFirstPortInComboBoxSource() const
```

AST · строки 378–386

```
380 Объявляет — const TSharedPtr<FDMXPortSelectorItem>* PortItemPtr = ComboBoxSource.FindByPredicate([](const TSharedPtr<FDMXPortSelectorItem>& Item) { return Item->GetType() != EDMXPortSelectorItemType::TitleRow; });
385 Возвращает PortItemPtr ? *PortItemPtr : nullptr
```

<a id="sym-874540"></a>

## SDMXPortSelector::GetFirstPortInComboBoxSource::__anondbde0fe90502

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/Widgets/SDMXPortSelector.cpp, строка 380 · function

```
SDMXPortSelector::GetFirstPortInComboBoxSource::__anondbde0fe90502(const TSharedPtr<FDMXPortSelectorItem>& Item)
```

Лямбда AST · строки 380–382

```
380 Захват лямбды — []
381 Возвращает Item->GetType() != EDMXPortSelectorItemType::TitleRow
```

<a id="sym-874541"></a>

## SDMXPortSelector::OnPortsChanged

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Private/Widgets/SDMXPortSelector.cpp, строка 388 · function

```
void SDMXPortSelector::OnPortsChanged()
```

AST · строки 388–393

```
390 Вызывает check(PortNameComboBox.IsValid())
392 Вызывает GenerateWidgetsFromPorts()
```

<a id="sym-874542"></a>

## FDMXProtocolEditorModule::StartupModule

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Public/DMXProtocolEditorModule.h, строка 13 · prototype

```
void FDMXProtocolEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0875.md#sym-874272)

Комментарий исходника

```
~ Begin IModuleInterface implementation
```

<a id="sym-874543"></a>

## FDMXProtocolEditorModule::ShutdownModule

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Public/DMXProtocolEditorModule.h, строка 14 · prototype

```
void FDMXProtocolEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0875.md#sym-874273)

<a id="sym-874544"></a>

## FDMXProtocolEditorModule::Get

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Public/DMXProtocolEditorModule.h, строка 18 · prototype

```
FDMXProtocolEditorModule & FDMXProtocolEditorModule::Get()
```

[Разбор связанной реализации](symbols-0875.md#sym-874274)

Комментарий исходника

```
Get the instance of this module.
```

<a id="sym-874545"></a>

## FDMXProtocolEditorModule::RegisterDetailsCustomizations

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Public/DMXProtocolEditorModule.h, строка 22 · prototype

```
void FDMXProtocolEditorModule::RegisterDetailsCustomizations()
```

[Разбор связанной реализации](symbols-0875.md#sym-874275)

Комментарий исходника

```
Registers details customizations
```

<a id="sym-874546"></a>

## FDMXProtocolEditorModule::UnregisterDetailsCustomizations

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Public/DMXProtocolEditorModule.h, строка 25 · prototype

```
void FDMXProtocolEditorModule::UnregisterDetailsCustomizations()
```

[Разбор связанной реализации](symbols-0875.md#sym-874276)

Комментарий исходника

```
Unregisters details customizations
```

<a id="sym-874547"></a>

## FDMXPortSelectorItem::CreateTitleRowItem

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Public/Widgets/SDMXPortSelector.h, строка 40 · prototype

```
TSharedRef<FDMXPortSelectorItem> FDMXPortSelectorItem::CreateTitleRowItem(const FString & TitleString)
```

[Разбор связанной реализации](symbols-0875.md#sym-874519)

<a id="sym-874548"></a>

## FDMXPortSelectorItem::CreateItem

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Public/Widgets/SDMXPortSelector.h, строка 42 · prototype

```
TSharedRef<FDMXPortSelectorItem> FDMXPortSelectorItem::CreateItem(const FDMXInputPortConfig & InPortConfig)
```

[Разбор связанной реализации](symbols-0875.md#sym-874520)

<a id="sym-874549"></a>

## FDMXPortSelectorItem::CreateItem

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Public/Widgets/SDMXPortSelector.h, строка 44 · prototype

```
TSharedRef<FDMXPortSelectorItem> FDMXPortSelectorItem::CreateItem(const FDMXOutputPortConfig & InPortConfig)
```

[Разбор связанной реализации](symbols-0875.md#sym-874521)

<a id="sym-874550"></a>

## FDMXPortSelectorItem::IsTitleRow

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Public/Widgets/SDMXPortSelector.h, строка 46 · function

```
bool FDMXPortSelectorItem::IsTitleRow() const
```

AST · строки 46–46

```
46 Возвращает !PortGuid.IsValid()
```

<a id="sym-874551"></a>

## FDMXPortSelectorItem::GetGuid

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Public/Widgets/SDMXPortSelector.h, строка 48 · function

```
const FGuid & FDMXPortSelectorItem::GetGuid() const
```

Границы Ctags · строки 48–48

```
48 Возвращает PortGuid
```

<a id="sym-874552"></a>

## FDMXPortSelectorItem::GetItemName

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Public/Widgets/SDMXPortSelector.h, строка 50 · function

```
const FString & FDMXPortSelectorItem::GetItemName() const
```

Границы Ctags · строки 50–50

```
50 Возвращает ItemName
```

<a id="sym-874553"></a>

## FDMXPortSelectorItem::GetType

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Public/Widgets/SDMXPortSelector.h, строка 52 · function

```
const EDMXPortSelectorItemType FDMXPortSelectorItem::GetType() const
```

AST · строки 52–52

```
52 Возвращает Type
```

<a id="sym-874554"></a>

## SDMXPortSelector::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Public/Widgets/SDMXPortSelector.h, строка 73 · function

```
SDMXPortSelector::SLATE_BEGIN_ARGS(SDMXPortSelector)
```

AST · строки 73–76

```
74 Инициализирует — : _Mode(EDMXPortSelectorMode::SelectFromAvailableInputsAndOutputs) , _InitialSelection(FGuid())
76 Пустое тело функции.
```

<a id="sym-874555"></a>

## SDMXPortSelector::SLATE_ARGUMENT

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Public/Widgets/SDMXPortSelector.h, строка 78 · function

```
SDMXPortSelector::SLATE_ARGUMENT(EDMXPortSelectorMode,Mode)
```

Границы Ctags · строки 78–88

```
88 Пустое тело функции.
```

<a id="sym-874556"></a>

## SDMXPortSelector::Construct

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Public/Widgets/SDMXPortSelector.h, строка 91 · prototype

```
void SDMXPortSelector::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0875.md#sym-874522)

Комментарий исходника

```
Constructs the widget
```

<a id="sym-874557"></a>

## SDMXPortSelector::IsInputPortSelected

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Public/Widgets/SDMXPortSelector.h, строка 94 · prototype

```
bool SDMXPortSelector::IsInputPortSelected() const
```

[Разбор связанной реализации](symbols-0875.md#sym-874523)

Комментарий исходника

```
Returns true if an input port is selected
```

<a id="sym-874558"></a>

## SDMXPortSelector::IsOutputPortSelected

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Public/Widgets/SDMXPortSelector.h, строка 97 · prototype

```
bool SDMXPortSelector::IsOutputPortSelected() const
```

[Разбор связанной реализации](symbols-0875.md#sym-874524)

Комментарий исходника

```
Returns true if an output port is selected
```

<a id="sym-874559"></a>

## SDMXPortSelector::GetSelectedInputPort

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Public/Widgets/SDMXPortSelector.h, строка 100 · prototype

```
FDMXInputPortSharedPtr SDMXPortSelector::GetSelectedInputPort() const
```

[Разбор связанной реализации](symbols-0875.md#sym-874525)

Комментарий исходника

```
Returns the selected input port, or nullptr if no valid input port is selected
```

<a id="sym-874560"></a>

## SDMXPortSelector::GetSelectedOutputPort

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Public/Widgets/SDMXPortSelector.h, строка 103 · prototype

```
FDMXOutputPortSharedPtr SDMXPortSelector::GetSelectedOutputPort() const
```

[Разбор связанной реализации](symbols-0875.md#sym-874527)

Комментарий исходника

```
Returns the selected output port, or nullptr if no valid output port is selected
```

<a id="sym-874561"></a>

## SDMXPortSelector::HasSelection

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Public/Widgets/SDMXPortSelector.h, строка 106 · prototype

```
bool SDMXPortSelector::HasSelection() const
```

[Разбор связанной реализации](symbols-0875.md#sym-874529)

Комментарий исходника

```
Returns true if a valid port is selected
```

<a id="sym-874562"></a>

## SDMXPortSelector::SelectPort

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Public/Widgets/SDMXPortSelector.h, строка 109 · prototype

```
void SDMXPortSelector::SelectPort(const FGuid & PortGuid)
```

[Разбор связанной реализации](symbols-0875.md#sym-874530)

Комментарий исходника

```
Selects specified Port by Port Guid. If the Guid is not valid, clears the selection
```

<a id="sym-874563"></a>

## SDMXPortSelector::SetHasMultipleValues

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Public/Widgets/SDMXPortSelector.h, строка 115 · prototype

```
void SDMXPortSelector::SetHasMultipleValues()
```

[Разбор связанной реализации](symbols-0875.md#sym-874531)

Комментарий исходника

```
Instead of showing a selected port, the widget displays 'Multiple Values' and no longer returns a selected port.
The widget will no longer display 'Multiple Values' when a selection was made.
```

<a id="sym-874564"></a>

## SDMXPortSelector::GenerateComboBoxEntry

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Public/Widgets/SDMXPortSelector.h, строка 119 · prototype

```
TSharedRef<SWidget> SDMXPortSelector::GenerateComboBoxEntry(TSharedPtr<FDMXPortSelectorItem> Item)
```

[Разбор связанной реализации](symbols-0875.md#sym-874532)

Комментарий исходника

```
Called to generate entries in the port name combo box
```

<a id="sym-874565"></a>

## SDMXPortSelector::OnPortItemSelectionChanged

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Public/Widgets/SDMXPortSelector.h, строка 122 · prototype

```
void SDMXPortSelector::OnPortItemSelectionChanged(TSharedPtr<FDMXPortSelectorItem> Item,ESelectInfo::Type InSelectInfo)
```

[Разбор связанной реализации](symbols-0875.md#sym-874533)

Комментарий исходника

```
Called when an item was selected in the port name combo box
```

<a id="sym-874566"></a>

## SDMXPortSelector::MakeComboBoxSource

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Public/Widgets/SDMXPortSelector.h, строка 125 · prototype

```
TArray<TSharedPtr<FDMXPortSelectorItem>> SDMXPortSelector::MakeComboBoxSource()
```

[Разбор связанной реализации](symbols-0875.md#sym-874534)

Комментарий исходника

```
Creates a a combo box source froma what's currently in settings
```

<a id="sym-874567"></a>

## SDMXPortSelector::GenerateWidgetsFromPorts

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Public/Widgets/SDMXPortSelector.h, строка 128 · prototype

```
void SDMXPortSelector::GenerateWidgetsFromPorts()
```

[Разбор связанной реализации](symbols-0875.md#sym-874535)

Комментарий исходника

```
Generates new widgets in the selector from currently available port configs
```

<a id="sym-874568"></a>

## SDMXPortSelector::FindPortItem

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Public/Widgets/SDMXPortSelector.h, строка 131 · prototype

```
TSharedPtr<FDMXPortSelectorItem> SDMXPortSelector::FindPortItem(const FGuid & PortGuid) const
```

[Разбор связанной реализации](symbols-0875.md#sym-874538)

Комментарий исходника

```
Returns the port if it exists, or nullptr if the port doesn't exist
```

<a id="sym-874569"></a>

## SDMXPortSelector::GetFirstPortInComboBoxSource

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Public/Widgets/SDMXPortSelector.h, строка 134 · prototype

```
TSharedPtr<FDMXPortSelectorItem> SDMXPortSelector::GetFirstPortInComboBoxSource() const
```

[Разбор связанной реализации](symbols-0875.md#sym-874539)

Комментарий исходника

```
Returns the first valid port from the combo box source, or nullptr if there is no valid port
```

<a id="sym-874570"></a>

## SDMXPortSelector::OnPortsChanged

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolEditor/Public/Widgets/SDMXPortSelector.h, строка 137 · prototype

```
void SDMXPortSelector::OnPortsChanged()
```

[Разбор связанной реализации](symbols-0875.md#sym-874541)

Комментарий исходника

```
Called when ports changed
```

<a id="sym-874571"></a>

## FDMXProtocolSACN::FDMXProtocolSACN

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACN.cpp, строка 28 · function

```
FDMXProtocolSACN::FDMXProtocolSACN(const FName & InProtocolName)
```

AST · строки 28–30

```
29 Инициализирует — : ProtocolName(InProtocolName)
30 Пустое тело функции.
```

<a id="sym-874572"></a>

## FDMXProtocolSACN::Init

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACN.cpp, строка 32 · function

```
bool FDMXProtocolSACN::Init()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 32–35

```
34 Возвращает true
```

<a id="sym-874573"></a>

## FDMXProtocolSACN::Shutdown

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACN.cpp, строка 37 · function

```
bool FDMXProtocolSACN::Shutdown()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 37–40

```
39 Возвращает true
```

<a id="sym-874574"></a>

## FDMXProtocolSACN::Tick

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACN.cpp, строка 42 · function

```
bool FDMXProtocolSACN::Tick(float DeltaTime)
```

AST · строки 42–46

```
44 Вызывает checkNoEntry()
45 Возвращает false
```

<a id="sym-874575"></a>

## FDMXProtocolSACN::IsEnabled

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACN.cpp, строка 48 · function

```
bool FDMXProtocolSACN::IsEnabled() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 48–51

```
50 Возвращает true
```

<a id="sym-874576"></a>

## FDMXProtocolSACN::GetProtocolName

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACN.cpp, строка 53 · function

```
const FName & FDMXProtocolSACN::GetProtocolName() const
```

Границы Ctags · строки 53–56

```
55 Возвращает ProtocolName
```

<a id="sym-874577"></a>

## FDMXProtocolSACN::GetInputPortCommunicationTypes

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACN.cpp, строка 58 · function

```
const TArray<EDMXCommunicationType> FDMXProtocolSACN::GetInputPortCommunicationTypes() const
```

AST · строки 58–61

```
60 Возвращает InputPortCommunicationTypes
```

<a id="sym-874578"></a>

## FDMXProtocolSACN::GetOutputPortCommunicationTypes

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACN.cpp, строка 63 · function

```
const TArray<EDMXCommunicationType> FDMXProtocolSACN::GetOutputPortCommunicationTypes() const
```

AST · строки 63–66

```
65 Возвращает OutputPortCommunicationTypes
```

<a id="sym-874579"></a>

## FDMXProtocolSACN::GetMinUniverseID

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACN.cpp, строка 68 · function

```
int32 FDMXProtocolSACN::GetMinUniverseID() const
```

AST · строки 68–71

```
70 Возвращает ACN_MIN_UNIVERSE
```

<a id="sym-874580"></a>

## FDMXProtocolSACN::GetMaxUniverseID

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACN.cpp, строка 73 · function

```
int32 FDMXProtocolSACN::GetMaxUniverseID() const
```

AST · строки 73–76

```
75 Возвращает ACN_MAX_UNIVERSE
```

<a id="sym-874581"></a>

## FDMXProtocolSACN::IsValidUniverseID

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACN.cpp, строка 78 · function

```
bool FDMXProtocolSACN::IsValidUniverseID(int32 UniverseID) const
```

AST · строки 78–83

```
80 Возвращает UniverseID >= GetMinUniverseID() && UniverseID <= GetMaxUniverseID()
```

<a id="sym-874582"></a>

## FDMXProtocolSACN::MakeValidUniverseID

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACN.cpp, строка 85 · function

```
int32 FDMXProtocolSACN::MakeValidUniverseID(int32 DesiredUniverseID) const
```

AST · строки 85–88

```
87 Возвращает FMath::Clamp(DesiredUniverseID, static_cast<int32>(ACN_MIN_UNIVERSE), static_cast<int32>(ACN_MAX_UNIVERSE))
```

<a id="sym-874583"></a>

## FDMXProtocolSACN::SupportsPrioritySettings

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACN.cpp, строка 90 · function

```
bool FDMXProtocolSACN::SupportsPrioritySettings() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 90–93

```
92 Возвращает true
```

<a id="sym-874584"></a>

## FDMXProtocolSACN::RegisterInputPort

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACN.cpp, строка 95 · function

```
bool FDMXProtocolSACN::RegisterInputPort(const TSharedRef<FDMXInputPort,ESPMode::ThreadSafe> & InputPort)
```

AST · строки 95–123

```
97 Вызывает check(!InputPort->IsRegistered())
98 Вызывает check(!CachedInputPorts.Contains(InputPort))
100 Объявляет — const FString& NetworkInterfaceAddress = InputPort->GetDeviceAddress();
101 Объявляет — const EDMXCommunicationType CommunicationType = InputPort->GetCommunicationType();
104 Объявляет — TSharedPtr<FDMXProtocolSACNReceiver> Receiver = FindExistingReceiver(NetworkInterfaceAddress, CommunicationType);
105 Если (!Receiver.IsValid())
107   Записывает в Receiver значение FDMXProtocolSACNReceiver::TryCreate(SharedThis(this), NetworkInterfaceAddress)
110 Если (!Receiver.IsValid())
112   Вызывает UE_LOGF(LogDMXProtocol, Warning, "Could not create sACN receiver for input port %ls", *InputPort->GetPortName())
114   Возвращает false
117 Вызывает Receivers.Add(Receiver)
119 Вызывает Receiver->AssignInputPort(InputPort)
120 Вызывает CachedInputPorts.Add(InputPort)
122 Возвращает true
```

<a id="sym-874585"></a>

## FDMXProtocolSACN::UnregisterInputPort

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACN.cpp, строка 125 · function

```
void FDMXProtocolSACN::UnregisterInputPort(const TSharedRef<FDMXInputPort,ESPMode::ThreadSafe> & InputPort)
```

AST · строки 125–142

```
127 Вызывает check(CachedInputPorts.Contains(InputPort))
128 Вызывает CachedInputPorts.Remove(InputPort)
130 Перебор — for (const TSharedPtr<FDMXProtocolSACNReceiver>& Receiver : TSet<TSharedPtr<FDMXProtocolSACNReceiver>>(Receivers))
132   Если (Receiver->ContainsInputPort(InputPort))
134     Вызывает Receiver->UnassignInputPort(InputPort)
136     Если (Receiver->GetNumAssignedInputPorts() == 0)
138       Вызывает Receivers.Remove(Receiver)
```

<a id="sym-874586"></a>

## FDMXProtocolSACN::RegisterOutputPort

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACN.cpp, строка 144 · function

```
TArray<TSharedPtr<IDMXSender>> FDMXProtocolSACN::RegisterOutputPort(const TSharedRef<FDMXOutputPort,ESPMode::ThreadSafe> & OutputPort)
```

AST · строки 144–209

```
146 Вызывает check(!OutputPort->IsRegistered())
147 Вызывает check(!CachedOutputPorts.Contains(OutputPort))
149 Объявляет — const FString& NetworkInterfaceAddress = OutputPort->GetDeviceAddress();
150 Объявляет — const EDMXCommunicationType CommunicationType = OutputPort->GetCommunicationType();
151 Объявляет — const uint8 TTL = OutputPort->GetTimeToLive();
154 Объявляет — TArray<TSharedPtr<IDMXSender>> NewSenders;
155 Если (CommunicationType == EDMXCommunicationType::Multicast)
157   Объявляет — TSharedPtr<FDMXProtocolSACNSender> NewSender = FindExistingMulticastSender(NetworkInterfaceAddress);
158   Если (!NewSender.IsValid())
160     Записывает в NewSender значение FDMXProtocolSACNSender::TryCreateMulticastSender(SharedThis(this), NetworkInterfaceAddress, TTL)
163   Если (NewSender.IsValid())
165     Вызывает Senders.Add(NewSender)
166     Вызывает NewSender->AssignOutputPort(OutputPort)
167     Вызывает NewSenders.Add(NewSender)
170 Иначе
170   Если (CommunicationType == EDMXCommunicationType::Unicast)
172     Если (OutputPort->GetDestinationAddresses().Num() == 0)
174       Вызывает UE_LOGF(LogDMXProtocol, Warning, "Cannot create DMX Protocol sACN Sender for Output Port '%ls'. Port is set to Unicast, but does not specify any Destination Addresses.", *OutputPort->GetPortName())
177     Перебор — for (const FString& UnicastAddress : OutputPort->GetDestinationAddresses())
179       Объявляет — TSharedPtr<FDMXProtocolSACNSender> NewSender = FindExistingUnicastSender(NetworkInterfaceAddress, UnicastAddress);
180       Если (!NewSender.IsValid())
182         Записывает в NewSender значение FDMXProtocolSACNSender::TryCreateUnicastSender(SharedThis(this), NetworkInterfaceAddress, UnicastAddress)
185       Если (NewSender.IsValid())
187         Вызывает Senders.Add(NewSender)
188         Вызывает NewSender->AssignOutputPort(OutputPort)
189         Вызывает NewSenders.Add(NewSender)
193   Иначе
196     Вызывает UE_LOGF(LogDMXProtocol, Warning, "Cannot create DMX Protocol sACN Sender. The communication type specified is not supported.")
199 Если (NewSenders.Num() > 0)
201   Вызывает CachedOutputPorts.Add(OutputPort)
203 Иначе
205   Вызывает UE_LOGF(LogDMXProtocol, Warning, "Could not create sACN sender for Output Port '%ls'", *OutputPort->GetPortName())
208 Возвращает NewSenders
```

<a id="sym-874587"></a>

## FDMXProtocolSACN::UnregisterOutputPort

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACN.cpp, строка 211 · function

```
void FDMXProtocolSACN::UnregisterOutputPort(const TSharedRef<FDMXOutputPort,ESPMode::ThreadSafe> & OutputPort)
```

AST · строки 211–228

```
213 Вызывает check(CachedOutputPorts.Contains(OutputPort))
214 Вызывает CachedOutputPorts.Remove(OutputPort)
216 Перебор — for (const TSharedPtr<FDMXProtocolSACNSender>& Sender : TSet<TSharedPtr<FDMXProtocolSACNSender>>(Senders))
218   Если (Sender->ContainsOutputPort(OutputPort))
220     Вызывает Sender->UnassignOutputPort(OutputPort)
222     Если (Sender->GetNumAssignedOutputPorts() == 0)
224       Вызывает Senders.Remove(Sender)
```

<a id="sym-874588"></a>

## FDMXProtocolSACN::IsCausingLoopback

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACN.cpp, строка 230 · function

```
bool FDMXProtocolSACN::IsCausingLoopback(EDMXCommunicationType InCommunicationType)
```

Результат определяет оператор == для левого операнда InCommunicationType и правого операнда EDMXCommunicationType::Multicast.

AST · строки 230–233

```
232 Возвращает InCommunicationType == EDMXCommunicationType::Multicast
```

<a id="sym-874589"></a>

## FDMXProtocolSACN::FindExistingMulticastSender

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACN.cpp, строка 235 · function

```
TSharedPtr<FDMXProtocolSACNSender> FDMXProtocolSACN::FindExistingMulticastSender(const FString & NetworkInterfaceAddress) const
```

AST · строки 235–246

```
237 Перебор — for (const TSharedPtr<FDMXProtocolSACNSender>& Sender : Senders)
239   Если (Sender->EqualsEndpoint(NetworkInterfaceAddress, NetworkInterfaceAddress))
241     Возвращает Sender
245 Возвращает nullptr
```

<a id="sym-874590"></a>

## FDMXProtocolSACN::FindExistingUnicastSender

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACN.cpp, строка 248 · function

```
TSharedPtr<FDMXProtocolSACNSender> FDMXProtocolSACN::FindExistingUnicastSender(const FString & NetworkInterfaceAddress,const FString & DestinationAddress) const
```

AST · строки 248–259

```
250 Перебор — for (const TSharedPtr<FDMXProtocolSACNSender>& Sender : Senders)
252   Если (Sender->EqualsEndpoint(NetworkInterfaceAddress, DestinationAddress))
254     Возвращает Sender
258 Возвращает nullptr
```

<a id="sym-874591"></a>

## FDMXProtocolSACN::FindExistingReceiver

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACN.cpp, строка 261 · function

```
TSharedPtr<FDMXProtocolSACNReceiver> FDMXProtocolSACN::FindExistingReceiver(const FString & IPAddress,EDMXCommunicationType CommunicationType) const
```

AST · строки 261–272

```
263 Перебор — for (const TSharedPtr<FDMXProtocolSACNReceiver>& Receiver : Receivers)
265   Если (Receiver->EqualsEndpoint(IPAddress))
267     Возвращает Receiver
271 Возвращает nullptr
```

<a id="sym-874592"></a>

## FDMXProtocolSACN::FDMXProtocolSACN

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACN.h, строка 19 · prototype

```
FDMXProtocolSACN::FDMXProtocolSACN(const FName & InProtocolName)
```

[Разбор связанной реализации](symbols-0875.md#sym-874571)

<a id="sym-874593"></a>

## FDMXProtocolSACN::Init

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACN.h, строка 23 · prototype

```
bool FDMXProtocolSACN::Init()
```

[Разбор связанной реализации](symbols-0875.md#sym-874572)

Комментарий исходника

```
~ Begin IDMXProtocolBase implementation
```

<a id="sym-874594"></a>

## FDMXProtocolSACN::Shutdown

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACN.h, строка 24 · prototype

```
bool FDMXProtocolSACN::Shutdown()
```

[Разбор связанной реализации](symbols-0875.md#sym-874573)

<a id="sym-874595"></a>

## FDMXProtocolSACN::Tick

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACN.h, строка 25 · prototype

```
bool FDMXProtocolSACN::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0875.md#sym-874574)

<a id="sym-874596"></a>

## FDMXProtocolSACN::IsEnabled

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACN.h, строка 30 · prototype

```
bool FDMXProtocolSACN::IsEnabled() const
```

[Разбор связанной реализации](symbols-0875.md#sym-874575)

Комментарий исходника

```
~Begin IDMXProtocol implementation
```

<a id="sym-874597"></a>

## FDMXProtocolSACN::GetProtocolName

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACN.h, строка 31 · prototype

```
const FName & FDMXProtocolSACN::GetProtocolName() const
```

[Разбор связанной реализации](symbols-0875.md#sym-874576)

<a id="sym-874598"></a>

## FDMXProtocolSACN::GetInputPortCommunicationTypes

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACN.h, строка 32 · prototype

```
const TArray<EDMXCommunicationType> FDMXProtocolSACN::GetInputPortCommunicationTypes() const
```

[Разбор связанной реализации](symbols-0875.md#sym-874577)

<a id="sym-874599"></a>

## FDMXProtocolSACN::GetOutputPortCommunicationTypes

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACN.h, строка 33 · prototype

```
const TArray<EDMXCommunicationType> FDMXProtocolSACN::GetOutputPortCommunicationTypes() const
```

[Разбор связанной реализации](symbols-0875.md#sym-874578)

<a id="sym-874600"></a>

## FDMXProtocolSACN::GetMinUniverseID

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACN.h, строка 34 · prototype

```
int32 FDMXProtocolSACN::GetMinUniverseID() const
```

[Разбор связанной реализации](symbols-0875.md#sym-874579)

<a id="sym-874601"></a>

## FDMXProtocolSACN::GetMaxUniverseID

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACN.h, строка 35 · prototype

```
int32 FDMXProtocolSACN::GetMaxUniverseID() const
```

[Разбор связанной реализации](symbols-0875.md#sym-874580)

<a id="sym-874602"></a>

## FDMXProtocolSACN::IsValidUniverseID

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACN.h, строка 36 · prototype

```
bool FDMXProtocolSACN::IsValidUniverseID(int32 UniverseID) const
```

[Разбор связанной реализации](symbols-0875.md#sym-874581)

<a id="sym-874603"></a>

## FDMXProtocolSACN::MakeValidUniverseID

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACN.h, строка 37 · prototype

```
int32 FDMXProtocolSACN::MakeValidUniverseID(int32 DesiredUniverseID) const
```

[Разбор связанной реализации](symbols-0875.md#sym-874582)

<a id="sym-874604"></a>

## FDMXProtocolSACN::SupportsPrioritySettings

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACN.h, строка 38 · prototype

```
bool FDMXProtocolSACN::SupportsPrioritySettings() const
```

[Разбор связанной реализации](symbols-0875.md#sym-874583)

<a id="sym-874605"></a>

## FDMXProtocolSACN::RegisterInputPort

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACN.h, строка 39 · prototype

```
bool FDMXProtocolSACN::RegisterInputPort(const TSharedRef<FDMXInputPort,ESPMode::ThreadSafe> & InputPort)
```

[Разбор связанной реализации](symbols-0875.md#sym-874584)

<a id="sym-874606"></a>

## FDMXProtocolSACN::UnregisterInputPort

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACN.h, строка 40 · prototype

```
void FDMXProtocolSACN::UnregisterInputPort(const TSharedRef<FDMXInputPort,ESPMode::ThreadSafe> & InputPort)
```

[Разбор связанной реализации](symbols-0875.md#sym-874585)

<a id="sym-874607"></a>

## FDMXProtocolSACN::RegisterOutputPort

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACN.h, строка 41 · prototype

```
TArray<TSharedPtr<IDMXSender>> FDMXProtocolSACN::RegisterOutputPort(const TSharedRef<FDMXOutputPort,ESPMode::ThreadSafe> & OutputPort)
```

[Разбор связанной реализации](symbols-0875.md#sym-874586)

<a id="sym-874608"></a>

## FDMXProtocolSACN::IsCausingLoopback

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACN.h, строка 42 · prototype

```
bool FDMXProtocolSACN::IsCausingLoopback(EDMXCommunicationType InCommunicationType)
```

[Разбор связанной реализации](symbols-0875.md#sym-874588)

<a id="sym-874609"></a>

## FDMXProtocolSACN::UnregisterOutputPort

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACN.h, строка 43 · prototype

```
void FDMXProtocolSACN::UnregisterOutputPort(const TSharedRef<FDMXOutputPort,ESPMode::ThreadSafe> & OutputPort)
```

[Разбор связанной реализации](symbols-0875.md#sym-874587)

<a id="sym-874610"></a>

## FDMXProtocolSACN::FindExistingMulticastSender

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACN.h, строка 54 · prototype

```
TSharedPtr<FDMXProtocolSACNSender> FDMXProtocolSACN::FindExistingMulticastSender(const FString & NetworkInterfaceAddress) const
```

[Разбор связанной реализации](symbols-0875.md#sym-874589)

Комментарий исходника

```
Returns the sender for specified endpoint or nullptr if none exists
```

<a id="sym-874611"></a>

## FDMXProtocolSACN::FindExistingUnicastSender

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACN.h, строка 57 · prototype

```
TSharedPtr<FDMXProtocolSACNSender> FDMXProtocolSACN::FindExistingUnicastSender(const FString & NetworkInterfaceAddress,const FString & DestinationAddress) const
```

[Разбор связанной реализации](symbols-0875.md#sym-874590)

Комментарий исходника

```
Returns the sender for specified endpoint or nullptr if none exists
```

<a id="sym-874612"></a>

## FDMXProtocolSACN::FindExistingReceiver

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACN.h, строка 60 · prototype

```
TSharedPtr<FDMXProtocolSACNReceiver> FDMXProtocolSACN::FindExistingReceiver(const FString & IPAddress,EDMXCommunicationType CommunicationType) const
```

[Разбор связанной реализации](symbols-0875.md#sym-874591)

Комментарий исходника

```
Returns the receiver for specified endpoint or nullptr if none exists
```

<a id="sym-874613"></a>

## IMPLEMENT_MODULE

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACNModule.cpp, строка 17 · prototype

```
IMPLEMENT_MODULE(FDMXProtocolSACNModule,DMXProtocolSACN)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-874614"></a>

## FDMXProtocolFactorySACN::CreateProtocol

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACNModule.cpp, строка 33 · function

```
IDMXProtocolPtr FDMXProtocolFactorySACN::CreateProtocol(const FName & ProtocolName)
```

AST · строки 33–53

```
35 Объявляет — IDMXProtocolPtr ProtocolSACNPtr = MakeShared<FDMXProtocolSACN, ESPMode::ThreadSafe>(ProtocolName);
36 Если (ProtocolSACNPtr->IsEnabled())
38   Если (!ProtocolSACNPtr->Init())
40     Вызывает UE_LOG_DMXPROTOCOL(Verbose, TEXT("SACN failed to initialize!"))
41     Вызывает ProtocolSACNPtr->Shutdown()
42     Записывает в ProtocolSACNPtr значение nullptr
45 Иначе
47   Вызывает UE_LOG_DMXPROTOCOL(Verbose, TEXT("SACN disabled!"))
48   Вызывает ProtocolSACNPtr->Shutdown()
49   Записывает в ProtocolSACNPtr значение nullptr
52 Возвращает ProtocolSACNPtr
```

<a id="sym-874615"></a>

## FDMXProtocolSACNModule::StartupModule

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACNModule.cpp, строка 55 · function

```
void FDMXProtocolSACNModule::StartupModule()
```

AST · строки 55–61

```
57 Записывает в FactorySACN значение MakeUnique<FDMXProtocolFactorySACN>()
60 Вызывает FDMXProtocolModule::GetOnRequestProtocolRegistration().AddRaw(this, &FDMXProtocolSACNModule::RegisterWithProtocolModule)
```

<a id="sym-874616"></a>

## FDMXProtocolSACNModule::ShutdownModule

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACNModule.cpp, строка 63 · function

```
void FDMXProtocolSACNModule::ShutdownModule()
```

AST · строки 63–75

```
65 Вызывает FDMXProtocolModule::GetOnRequestProtocolRegistration().RemoveAll(this)
68 Объявляет — FDMXProtocolModule* DMXProtocolModule = FModuleManager::GetModulePtr<FDMXProtocolModule>("DMXProtocol");
69 Если (DMXProtocolModule != nullptr)
71   Вызывает DMXProtocolModule->UnregisterProtocol(DMX_PROTOCOLNAME_SACN)
74 Вызывает FactorySACN.Reset()
```

<a id="sym-874617"></a>

## FDMXProtocolSACNModule::Get

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACNModule.cpp, строка 77 · function

```
FDMXProtocolSACNModule & FDMXProtocolSACNModule::Get()
```

Границы Ctags · строки 77–80

```
79 Возвращает FModuleManager::GetModuleChecked<FDMXProtocolSACNModule>("DMXProtocolSACN")
```

<a id="sym-874618"></a>

## FDMXProtocolSACNModule::RegisterWithProtocolModule

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACNModule.cpp, строка 82 · function

```
void FDMXProtocolSACNModule::RegisterWithProtocolModule(TArray<FDMXProtocolRegistrationParams> & InOutProtocolRegistrationParamsArray)
```

AST · строки 82–89

```
84 Объявляет — FDMXProtocolRegistrationParams RegistrationParams;
85 Записывает в RegistrationParams.ProtocolName значение DMX_PROTOCOLNAME_SACN
86 Записывает в RegistrationParams.ProtocolFactory значение FactorySACN.Get()
88 Вызывает InOutProtocolRegistrationParamsArray.Add(RegistrationParams)
```

<a id="sym-874619"></a>

## FDMXProtocolSACNModule::SendDMXCommandHandler

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACNModule.cpp, строка 91 · function

```
void FDMXProtocolSACNModule::SendDMXCommandHandler(const TArray<FString> & Args)
```

AST · строки 91–148

```
93 Если (Args.Num() < 2)
95   Вызывает UE_LOG_DMXPROTOCOL(Verbose, TEXT("Not enough arguments. It won't be sent\n" "Command structure is DMX.SACN.SendDMX [UniverseID] Channel:Value Channel:Value Channel:Value\n" "For example: DMX.SACN.SendDMX 17 10:6 11:7 12:8 13:9"))
98   Завершает вызов без значения
101 Объявляет — uint32 UniverseID = 0;
102 Вызывает LexTryParseString<uint32>(UniverseID, *Args[0])
103 Если (UniverseID > ACN_MAX_UNIVERSE)
105   Вызывает UE_LOG_DMXPROTOCOL(Verbose, TEXT("The UniverseID is bigger then the max universe value. It won't be sent. It won't be sent\n" "For example: DMX.SACN.SendDMX 17 10:6 11:7 12:8 13:9\n" "Where Universe %d should be less then %d"), UniverseID, ACN_MAX_UNIVERSE)
108   Завершает вызов без значения
111 Объявляет — TMap<int32, uint8> ChannelToValueMap;
112 Цикл — for (int32 i = 1; i < Args.Num(); i++)
114   Объявляет — FString ChannelAndValue = Args[i];
116   Объявляет — FString KeyStr;
117   Объявляет — FString ValueStr;
118   Вызывает ChannelAndValue.Split(TEXT(":"), &KeyStr, &ValueStr)
120   Объявляет — uint32 Key = 0;
121   Объявляет — uint32 Value = 0;
122   Вызывает LexTryParseString<uint32>(Key, *KeyStr)
123   Если (Key > DMX_UNIVERSE_SIZE)
125     Вызывает UE_LOG_DMXPROTOCOL(Verbose, TEXT("The input channel is bigger then the universe size. It won't be sent\n" "For example: DMX.SACN.SendDMX 17 10:6 11:7 12:8 13:9\n" "Where channel %d should be less then %d"), Key, DMX_UNIVERSE_SIZE)
128     Завершает вызов без значения
130   Вызывает LexTryParseString<uint32>(Value, *ValueStr)
131   Если (Value > DMX_MAX_CHANNEL_VALUE)
133     Вызывает UE_LOG_DMXPROTOCOL(Verbose, TEXT("The input value is bigger then the universe size. It won't be sent\n" "For example: DMX.SACN.SendDMX 17 10:6 11:7 12:8 13:9\n" "Where value %d should be less then %d"), Value, DMX_MAX_CHANNEL_VALUE)
136     Завершает вызов без значения
138   Вызывает ChannelToValueMap.Add(Key, Value)
141 Перебор — for (const FDMXOutputPortSharedRef& OutputPort : FDMXPortManager::Get().GetOutputPorts())
143   Если (OutputPort->GetProtocol()->GetProtocolName() == DMX_PROTOCOLNAME_SACN)
145     Вызывает OutputPort->SendDMX(UniverseID, ChannelToValueMap)
```

<a id="sym-874620"></a>

## FDMXProtocolSACNModule::ResetDMXSendUniverseHandler

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACNModule.cpp, строка 150 · function

```
void FDMXProtocolSACNModule::ResetDMXSendUniverseHandler(const TArray<FString> & Args)
```

AST · строки 150–182

```
152 Если (Args.Num() < 1)
154   Вызывает UE_LOG_DMXPROTOCOL(Verbose, TEXT("Not enough arguments. It won't be sent\n" "Command structure is DMX.SACN.ResetDMXSend [UniverseID]"))
156   Завершает вызов без значения
159 Объявляет — uint32 UniverseID = 0;
160 Вызывает LexTryParseString<uint32>(UniverseID, *Args[0])
161 Если (UniverseID > ACN_MAX_UNIVERSE)
163   Вызывает UE_LOG_DMXPROTOCOL(Verbose, TEXT("The UniverseID is bigger then the max universe value. It won't be sent. It won't be sent\n" "Where Universe %d should be less then %d"), UniverseID, ACN_MAX_UNIVERSE)
165   Завершает вызов без значения
169 Объявляет — TMap<int32, uint8> ChannelToValueMap;
170 Цикл — for (int ChannelID = 1; ChannelID <= DMX_MAX_ADDRESS; ChannelID++)
172   Вызывает ChannelToValueMap.Add(ChannelID, 0)
175 Перебор — for (const FDMXOutputPortSharedRef& OutputPort : FDMXPortManager::Get().GetOutputPorts())
177   Если (OutputPort->GetProtocol()->GetProtocolName() == DMX_PROTOCOLNAME_SACN)
179     Вызывает OutputPort->SendDMX(UniverseID, ChannelToValueMap)
```

<a id="sym-874621"></a>

## FDMXProtocolSACNReceiver::FDMXProtocolSACNReceiver

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACNReceiver.cpp, строка 23 · function

```
FDMXProtocolSACNReceiver::FDMXProtocolSACNReceiver(const TSharedPtr<FDMXProtocolSACN,ESPMode::ThreadSafe> & InSACNProtocol,FSocket & InSocket,TSharedRef<FInternetAddr> InEndpointInternetAddr)
```

AST · строки 23–40

```
24 Инициализирует — : Protocol(InSACNProtocol) , Socket(&InSocket) , EndpointInternetAddr(InEndpointInternetAddr) , bStopping(false) , Thread(nullptr)
30 Вызывает check(Socket->GetSocketType() == SOCKTYPE_Datagram)
32 Объявляет — ISocketSubsystem* SocketSubsystem = ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM);
33 Записывает в ReceivedSenderInternetAddr значение SocketSubsystem->CreateInternetAddr()
34 Записывает в ReceivedDestinationInternetAddr значение SocketSubsystem->CreateInternetAddr()
36 Объявляет — FString ReceiverThreadName = FString(TEXT("SACNReceiver_")) + InEndpointInternetAddr->ToString(true);
37 Записывает в Thread значение FRunnableThread::Create(this, *ReceiverThreadName, 0, TPri_TimeCritical, FPlatformAffinity::GetPoolThreadMask())
39 Вызывает UE_LOGF(LogDMXProtocol, VeryVerbose, "Created sACN Receiver at %ls", *EndpointInternetAddr->ToString(false))
```

<a id="sym-874622"></a>

## FDMXProtocolSACNReceiver::~FDMXProtocolSACNReceiver

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACNReceiver.cpp, строка 42 · function

```
FDMXProtocolSACNReceiver::~FDMXProtocolSACNReceiver()
```

AST · строки 42–57

```
44 Если (Thread != nullptr)
46   Вызывает Thread->Kill(true)
47   Операция — delete Thread
50 Если (Socket)
52   Объявляет — ISocketSubsystem* SocketSubsystem = ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM);
53   Вызывает SocketSubsystem->DestroySocket(Socket)
56 Вызывает UE_LOGF(LogDMXProtocol, VeryVerbose, "Destroyed sACN Receiver at %ls", *EndpointInternetAddr->ToString(false))
```

<a id="sym-874623"></a>

## FDMXProtocolSACNReceiver::TryCreate

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACNReceiver.cpp, строка 59 · function

```
TSharedPtr<FDMXProtocolSACNReceiver> FDMXProtocolSACNReceiver::TryCreate(const TSharedPtr<FDMXProtocolSACN,ESPMode::ThreadSafe> & SACNProtocol,const FString & IPAddress)
```

AST с фрагментами · строки 59–101

```
61 Объявляет — const TSharedPtr<FInternetAddr> EndpointInternetAddr = FDMXProtocolUtils::CreateInternetAddr(IPAddress, ACN_PORT);
62 Если (!EndpointInternetAddr.IsValid())
64   Вызывает UE_LOGF(LogDMXProtocol, Warning, "Cannot create sACN receiver: Invalid IP address: %ls", *IPAddress)
65   Возвращает nullptr
67 Объявляет — const FIPv4Endpoint Endpoint(EndpointInternetAddr);
69 Объявляет — FSocket* NewListeningSocket = FUdpSocketBuilder(TEXT("UDPSACNListeningSocket")) .AsBlocking() .AsReusable()
72 Ветка препроцессора — #if PLATFORM_WINDOWS
73   Фрагмент с неоднозначным синтаксисом — .BoundToAddress(Endpoint.Address) #endif .BoundToPort(ACN_PORT) #if
76   Вызывает PLATFORM_SUPPORTS_UDP_MULTICAST_GROUP .WithMulticastLoopback() .WithMulticastTtl(1) .WithMulticastInterface(Endpoint.Address)
81 Операция — ;
83 Если (!NewListeningSocket)
85   Вызывает UE_LOGF(LogDMXProtocol, Warning, "Cannot create sACN receiver: Error create ListeningSocket for: %ls", *IPAddress)
86   Возвращает nullptr
89 Если (!NewListeningSocket->SetIpPktInfo(true))
91   Объявляет — ISocketSubsystem* SocketSubsystem = ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM);
92   Вызывает SocketSubsystem->DestroySocket(NewListeningSocket)
94   Вызывает UE_LOGF(LogDMXProtocol, Warning, "Cannot create sACN receiver: Platform does not support IP_PKTINFO required for sACN.")
95   Возвращает nullptr
98 Объявляет — TSharedPtr<FDMXProtocolSACNReceiver> NewReceiver = MakeShareable(new FDMXProtocolSACNReceiver(SACNProtocol, *NewListeningSocket, EndpointInternetAddr.ToSharedRef()));
100 Возвращает NewReceiver
```

<a id="sym-874624"></a>

## FDMXProtocolSACNReceiver::EqualsEndpoint

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACNReceiver.cpp, строка 103 · function

```
bool FDMXProtocolSACNReceiver::EqualsEndpoint(const FString & IPAddress) const
```

AST · строки 103–112

```
105 Объявляет — TSharedPtr<FInternetAddr> OtherEndpointInternetAddr = FDMXProtocolUtils::CreateInternetAddr(IPAddress, ACN_PORT);
106 Если (OtherEndpointInternetAddr.IsValid() && OtherEndpointInternetAddr->CompareEndpoints(*EndpointInternetAddr))
108   Возвращает true
111 Возвращает false
```

<a id="sym-874625"></a>

## FDMXProtocolSACNReceiver::AssignInputPort

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACNReceiver.cpp, строка 114 · function

```
void FDMXProtocolSACNReceiver::AssignInputPort(const TSharedPtr<FDMXInputPort,ESPMode::ThreadSafe> & InputPort)
```

AST · строки 114–145

```
116 Вызывает check(!AssignedInputPorts.Contains(InputPort))
118 Объявляет — const FScopeLock LockInputPorts(&AccessInputPortsMutex);
119 Вызывает AssignedInputPorts.Add(InputPort)
122 Объявляет — uint16 UniverseIDStart = InputPort->GetExternUniverseStart();
123 Объявляет — uint16 UniverseIDEnd = InputPort->GetExternUniverseEnd();
125 Объявляет — TArray<uint16> ExistingMulticastGroupUniverseIDs;
126 Вызывает MulticastGroupAddrToUniverseIDMap.GenerateValueArray(ExistingMulticastGroupUniverseIDs)
129 Цикл — for (int32 UniverseID = UniverseIDStart; UniverseID <= UniverseIDEnd; UniverseID++)
131   Если (!ExistingMulticastGroupUniverseIDs.Contains(UniverseID))
133     Объявляет — ISocketSubsystem* SocketSubsystem = ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM);
134     Объявляет — TSharedRef<FInternetAddr> NewMulticastGroupAddr = SocketSubsystem->CreateInternetAddr();
136     Объявляет — uint32 MulticastIp = FDMXProtocolSACNUtils::GetIpForUniverseID(UniverseID);
137     Вызывает NewMulticastGroupAddr->SetIp(MulticastIp)
138     Вызывает NewMulticastGroupAddr->SetPort(ACN_PORT)
140     Вызывает Socket->JoinMulticastGroup(*NewMulticastGroupAddr)
142     Вызывает MulticastGroupAddrToUniverseIDMap.Add(MulticastIp, UniverseID)
```

<a id="sym-874626"></a>

## FDMXProtocolSACNReceiver::UnassignInputPort

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACNReceiver.cpp, строка 147 · function

```
void FDMXProtocolSACNReceiver::UnassignInputPort(const TSharedPtr<FDMXInputPort,ESPMode::ThreadSafe> & InputPort)
```

AST · строки 147–176

```
149 Вызывает check(AssignedInputPorts.Contains(InputPort))
151 Объявляет — const FScopeLock LockInputPorts(&AccessInputPortsMutex);
152 Вызывает AssignedInputPorts.Remove(InputPort)
155 Перебор — for (const TTuple<uint32, uint16>& MulticastGroupAddrToUniverseIDKvp : TMap<uint32, uint16>(MulticastGroupAddrToUniverseIDMap))
157   Объявляет — const uint32 MulticastGroupAddr = MulticastGroupAddrToUniverseIDKvp.Key;
158   Объявляет — const uint16 UniverseID = MulticastGroupAddrToUniverseIDKvp.Value;
159   Объявляет — const bool bUniverseStillInUse = AssignedInputPorts.Array().ContainsByPredicate([UniverseID](const FDMXInputPortSharedPtr& OtherInputPort) { return OtherInputPort->IsExternUniverseInPortRange(UniverseID); });
164   Если (!bUniverseStillInUse)
166     Объявляет — ISocketSubsystem* SocketSubsystem = ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM);
167     Объявляет — TSharedRef<FInternetAddr> MulticastGroupAddrToLeave = SocketSubsystem->CreateInternetAddr();
168     Вызывает MulticastGroupAddrToLeave->SetIp(MulticastGroupAddr)
169     Вызывает MulticastGroupAddrToLeave->SetPort(ACN_PORT)
171     Вызывает Socket->LeaveMulticastGroup(*MulticastGroupAddrToLeave)
173     Вызывает MulticastGroupAddrToUniverseIDMap.Remove(MulticastGroupAddr)
```

<a id="sym-874627"></a>

## FDMXProtocolSACNReceiver::UnassignInputPort::__anona3d6f6140102

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACNReceiver.cpp, строка 160 · function

```
FDMXProtocolSACNReceiver::UnassignInputPort::__anona3d6f6140102(const FDMXInputPortSharedPtr& OtherInputPort)
```

Лямбда AST · строки 160–162

```
159 Захват лямбды — [UniverseID]
161 Возвращает OtherInputPort->IsExternUniverseInPortRange(UniverseID)
```

<a id="sym-874628"></a>

## FDMXProtocolSACNReceiver::Init

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACNReceiver.cpp, строка 178 · function

```
bool FDMXProtocolSACNReceiver::Init()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 178–181

```
180 Возвращает true
```

<a id="sym-874629"></a>

## FDMXProtocolSACNReceiver::Run

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACNReceiver.cpp, строка 183 · function

```
uint32 FDMXProtocolSACNReceiver::Run()
```

AST · строки 183–193

```
187 Цикл с условием — while (!bStopping)
189   Вызывает Update(FTimespan::FromMilliseconds(1000.f))
192 Возвращает 0
```

<a id="sym-874630"></a>

## FDMXProtocolSACNReceiver::Stop

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACNReceiver.cpp, строка 195 · function

```
void FDMXProtocolSACNReceiver::Stop()
```

Выполняет присваивание bStopping из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 195–198

```
197 Записывает в bStopping значение true
```

<a id="sym-874631"></a>

## FDMXProtocolSACNReceiver::Exit

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACNReceiver.cpp, строка 200 · function

```
void FDMXProtocolSACNReceiver::Exit()
```

AST · строки 200–202

```
201 Пустое тело функции.
```

<a id="sym-874632"></a>

## FDMXProtocolSACNReceiver::Tick

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACNReceiver.cpp, строка 204 · function

```
void FDMXProtocolSACNReceiver::Tick()
```

AST · строки 204–207

```
206 Вызывает Update(FTimespan::Zero())
```

<a id="sym-874633"></a>

## FDMXProtocolSACNReceiver::GetSingleThreadInterface

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACNReceiver.cpp, строка 209 · function

```
FSingleThreadRunnable * FDMXProtocolSACNReceiver::GetSingleThreadInterface()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 209–212

```
211 Возвращает this
```

<a id="sym-874634"></a>

## FDMXProtocolSACNReceiver::Update

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACNReceiver.cpp, строка 214 · function

```
void FDMXProtocolSACNReceiver::Update(const FTimespan & SocketWaitTime)
```

AST · строки 214–267

```
216 Если (!Socket->Wait(ESocketWaitConditions::WaitForRead, SocketWaitTime))
218   Завершает вызов без значения
221 Объявляет — uint32 Size = 0;
222 Объявляет — int32 NumBytesRead = 0;
223 Цикл с условием — while (Socket->HasPendingData(Size))
225   Объявляет — TSharedRef<FArrayReader> Reader = MakeShared<FArrayReader>(true);
228   Объявляет — constexpr uint32 SACNMaxReaderSize = 1024u;
229   Вызывает Reader->SetNumUninitialized(FMath::Min(Size, SACNMaxReaderSize))
231   Если (Socket->RecvFromWithPktInfo(Reader->GetData(), Reader->Num(), NumBytesRead, *ReceivedSenderInternetAddr, *ReceivedDestinationInternetAddr))
233     Вызывает Reader->RemoveAt(NumBytesRead, Reader->Num() - NumBytesRead, EAllowShrinking::No)
234     Объявляет — uint32 MulticastIp = 0;
235     Вызывает ReceivedDestinationInternetAddr->GetIp(MulticastIp)
237     Если (const uint16* UniverseIDPtr = MulticastGroupAddrToUniverseIDMap.Find(MulticastIp))
239       Объявляет — const uint16 UniverseID = *UniverseIDPtr;
240       Вызывает DistributeReceivedData(UniverseID, Reader)
243     Иначе
243       Если ((MulticastIp & 0xF0000000) != 0xE0000000)
246         Если (Reader->Num() >= ACN_DMX_ROOT_PACKAGE_SIZE + ACN_DMX_PDU_FRAMING_PACKAGE_SIZE)
249           Объявляет — constexpr int32 UniverseOffset = -2;
250           Вызывает Reader->Seek(ACN_DMX_ROOT_PACKAGE_SIZE + ACN_DMX_PDU_FRAMING_PACKAGE_SIZE + UniverseOffset)
251           Вызывает Reader->SetByteSwapping(true)
252           Объявляет — uint16 UniverseID = 0;
253           Операция — *Reader << UniverseID
254           Вызывает Reader->SetByteSwapping(false)
255           Вызывает Reader->Seek(0)
258           Объявляет — const uint32 FakeMulticastIp = FDMXProtocolSACNUtils::GetIpForUniverseID(UniverseID);
259           Если (MulticastGroupAddrToUniverseIDMap.Contains(FakeMulticastIp))
261             Вызывает DistributeReceivedData(UniverseID, Reader)
```

<a id="sym-874635"></a>

## FDMXProtocolSACNReceiver::DistributeReceivedData

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACNReceiver.cpp, строка 269 · function

```
void FDMXProtocolSACNReceiver::DistributeReceivedData(uint16 UniverseID,const TSharedRef<FArrayReader> & PacketReader)
```

AST · строки 269–283

```
271 Ветка препроцессора — #if UE_BUILD_DEBUG
272   Вызывает check(Protocol.IsValid())
275 Выбор ветви — switch (GetRootPacketType(PacketReader))
277   Ветка VECTOR_ROOT_E131_DATA
278     Вызывает HandleDataPacket(UniverseID, PacketReader)
279     Завершает вызов без значения
280   Ветка default
281     Завершает вызов без значения
```

<a id="sym-874636"></a>

## FDMXProtocolSACNReceiver::HandleDataPacket

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACNReceiver.cpp, строка 285 · function

```
void FDMXProtocolSACNReceiver::HandleDataPacket(uint16 UniverseID,const TSharedRef<FArrayReader> & PacketReader)
```

AST · строки 285–371

```
287 Вызывает check(Protocol.IsValid())
289 Объявляет — FDMXProtocolE131RootLayerPacket IncomingDMXRootLayer;
290 Объявляет — FDMXProtocolE131FramingLayerPacket IncomingDMXFramingLayer;
291 Объявляет — FDMXProtocolE131DMPLayerPacket IncomingDMXDMPLayer;
293 Объявляет — uint16 RootPayloadLength = 0;
294 Объявляет — uint16 FramingPayloadLength = 0;
295 Объявляет — uint16 DMPPayloadLength = 0;
297 Вызывает IncomingDMXRootLayer.Serialize(*PacketReader, RootPayloadLength)
300 Если (RootPayloadLength + ACN_RLP_PREAMBLE_SIZE > PacketReader->Num())
302   Завершает вызов без значения
305 Вызывает IncomingDMXFramingLayer.Serialize(*PacketReader, FramingPayloadLength)
307 Если (FramingPayloadLength + ACN_DMX_ROOT_PACKAGE_SIZE > PacketReader->Num())
309   Завершает вызов без значения
312 Вызывает IncomingDMXDMPLayer.Serialize(*PacketReader, DMPPayloadLength)
314 Если ((DMPPayloadLength + ACN_DMX_ROOT_PACKAGE_SIZE + ACN_DMX_PDU_FRAMING_PACKAGE_SIZE) > PacketReader->Num())
316   Завершает вызов без значения
320 Если (IncomingDMXDMPLayer.STARTCode == ACN_DMX_START_CODE_PER_ADDRESS_PRIORITY)
322   Объявляет — static bool PerAddressPriorityUnsupportedLogged = false;
323   Если (!PerAddressPriorityUnsupportedLogged)
325     Вызывает UE_LOGF(LogDMXProtocol, Warning, "Received DMX sACN packet(s) that specify a per address priority. This is not supported in the current Engine version.")
326     Записывает в PerAddressPriorityUnsupportedLogged значение true
328   Завершает вызов без значения
332 Если ((IncomingDMXDMPLayer.FirstPropertyAddress + IncomingDMXDMPLayer.PropertyValueCount) > (ACN_DMX_SIZE + 1))
334   Завершает вызов без значения
338 Если (IncomingDMXDMPLayer.AddressIncrement != ACN_ADDRESS_INC)
340   Завершает вызов без значения
345 Объявляет — TArray<uint8>* UniverseData = PropertiesCacheValues.Find(UniverseID);
346 Если (!UniverseData)
348   Объявляет — TArray<uint8> DefaultProperties;
349   Вызывает DefaultProperties.AddZeroed(ACN_DMX_SIZE)
350   Записывает в UniverseData значение &PropertiesCacheValues.Add(UniverseID, DefaultProperties)
354 Вызывает FMemory::Memcpy(UniverseData->GetData() + IncomingDMXDMPLayer.FirstPropertyAddress, IncomingDMXDMPLayer.DMX.GetData(), IncomingDMXDMPLayer.PropertyValueCount - 1)
356 Объявляет — FDMXSignalSharedRef DMXSignal = MakeShared<FDMXSignal, ESPMode::ThreadSafe>(FPlatformTime::Seconds(), UniverseID, IncomingDMXFramingLayer.Priority, PropertiesCacheValues[UniverseID]);
358 Вызывает AccessInputPortsMutex.Lock()
359 Перебор — for (const TSharedPtr<FDMXInputPort, ESPMode::ThreadSafe>& InputPort : AssignedInputPorts)
362   Если (!InputPort->CheckPriority(IncomingDMXFramingLayer.Priority))
364     Переходит к следующей итерации — continue;
366   Вызывает InputPort->InputDMXSignal(DMXSignal)
368 Вызывает AccessInputPortsMutex.Unlock()
370 Вызывает INC_DWORD_STAT(STAT_SACNPackagesReceived)
```

<a id="sym-874637"></a>

## FDMXProtocolSACNReceiver::GetRootPacketType

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACNReceiver.cpp, строка 373 · function

```
uint32 FDMXProtocolSACNReceiver::GetRootPacketType(const TSharedPtr<FArrayReader> & Buffer)
```

AST · строки 373–389

```
375 Объявляет — uint32 Vector = 0x00000000;
377 Если (Buffer->Num() > ACN_DMX_MIN_PACKAGE_SIZE)
380   Вызывает Buffer->Seek(ACN_ADDRESS_ROOT_VECTOR)
381   Операция — *Buffer << Vector
382   Вызывает Buffer->ByteSwap(&Vector, 4)
385   Вызывает Buffer->Seek(0)
388 Возвращает Vector
```

<a id="sym-874638"></a>

## FDMXProtocolSACNReceiver::GetIpForUniverseID

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACNReceiver.cpp, строка 391 · function

```
uint32 FDMXProtocolSACNReceiver::GetIpForUniverseID(uint16 InUniverseID)
```

AST · строки 391–407

```
393 Объявляет — ISocketSubsystem* SocketSubsystem = ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM);
394 Объявляет — TSharedPtr<FInternetAddr> InternetAddr = SocketSubsystem->CreateInternetAddr();
395 Объявляет — uint32 ReturnAddress = 0;
396 Объявляет — FBufferArchive IP;
397 Объявляет — uint8 IP_0 = ACN_UNIVERSE_IP_0;
398 Объявляет — uint8 IP_1 = ACN_UNIVERSE_IP_1;
399 Операция — IP << IP_0
400 Операция — IP << IP_1
401 Вызывает IP.ByteSwap(&InUniverseID, sizeof(uint16))
402 Операция — IP << InUniverseID
404 Вызывает InternetAddr->SetRawIp(IP)
405 Вызывает InternetAddr->GetIp(ReturnAddress)
406 Возвращает ReturnAddress
```

<a id="sym-874639"></a>

## FDMXProtocolSACNReceiver::FDMXProtocolSACNReceiver

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACNReceiver.h, строка 29 · prototype

```
FDMXProtocolSACNReceiver::FDMXProtocolSACNReceiver(const TSharedPtr<FDMXProtocolSACN,ESPMode::ThreadSafe> & InSACNProtocol,FSocket & InSocket,TSharedRef<FInternetAddr> InEndpointInternetAddr)
```

[Разбор связанной реализации](symbols-0875.md#sym-874621)

Комментарий исходника

```
Constructor. Hidden on purpose, use Create instead.
```

<a id="sym-874640"></a>

## FDMXProtocolSACNReceiver::~FDMXProtocolSACNReceiver

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACNReceiver.h, строка 33 · prototype

```
FDMXProtocolSACNReceiver::~FDMXProtocolSACNReceiver()
```

[Разбор связанной реализации](symbols-0875.md#sym-874622)

Комментарий исходника

```
Destructor
```

<a id="sym-874641"></a>

## FDMXProtocolSACNReceiver::TryCreate

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACNReceiver.h, строка 40 · prototype

```
TSharedPtr<FDMXProtocolSACNReceiver> FDMXProtocolSACNReceiver::TryCreate(const TSharedPtr<FDMXProtocolSACN,ESPMode::ThreadSafe> & SACNProtocol,const FString & IPAddress)
```

[Разбор связанной реализации](symbols-0875.md#sym-874623)

Комментарий исходника

```
Creates a new receiver for the specified IP address. returns null if no receiver can be created.
Note: Doesn't test if another receiver on same IP already exists. Use HandlesInputPort to test other instances.
If another receiver exists that handles IPAddress, reuse that instead.
```

<a id="sym-874642"></a>

## FDMXProtocolSACNReceiver::EqualsEndpoint

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACNReceiver.h, строка 44 · prototype

```
bool FDMXProtocolSACNReceiver::EqualsEndpoint(const FString & IPAddress) const
```

[Разбор связанной реализации](symbols-0875.md#sym-874624)

Комментарий исходника

```
Returns true if the receiver uses specified IP address
```

<a id="sym-874643"></a>

## FDMXProtocolSACNReceiver::AssignInputPort

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACNReceiver.h, строка 47 · prototype

```
void FDMXProtocolSACNReceiver::AssignInputPort(const TSharedPtr<FDMXInputPort,ESPMode::ThreadSafe> & InputPort)
```

[Разбор связанной реализации](symbols-0875.md#sym-874625)

Комментарий исходника

```
Assigns an input port to be handled by this receiver
```

<a id="sym-874644"></a>

## FDMXProtocolSACNReceiver::UnassignInputPort

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACNReceiver.h, строка 50 · prototype

```
void FDMXProtocolSACNReceiver::UnassignInputPort(const TSharedPtr<FDMXInputPort,ESPMode::ThreadSafe> & InputPort)
```

[Разбор связанной реализации](symbols-0875.md#sym-874626)

Комментарий исходника

```
Unassigns an input port from this receiver
```

<a id="sym-874645"></a>

## FDMXProtocolSACNReceiver::ContainsInputPort

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACNReceiver.h, строка 53 · function

```
bool FDMXProtocolSACNReceiver::ContainsInputPort(const TSharedPtr<FDMXInputPort,ESPMode::ThreadSafe> & InputPort) const
```

Возвращает результат AssignedInputPorts.Contains с аргументами InputPort. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–53

```
53 Возвращает AssignedInputPorts.Contains(InputPort)
```

<a id="sym-874646"></a>

## FDMXProtocolSACNReceiver::GetNumAssignedInputPorts

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACNReceiver.h, строка 56 · function

```
int32 FDMXProtocolSACNReceiver::GetNumAssignedInputPorts() const
```

Возвращает результат AssignedInputPorts.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–56

```
56 Возвращает AssignedInputPorts.Num()
```

<a id="sym-874647"></a>

## FDMXProtocolSACNReceiver::GetAssignedInputPorts

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACNReceiver.h, строка 59 · function

```
const TSet<TSharedPtr<FDMXInputPort,ESPMode::ThreadSafe>> & FDMXProtocolSACNReceiver::GetAssignedInputPorts() const
```

Границы Ctags · строки 59–59

```
59 Возвращает AssignedInputPorts
```

<a id="sym-874648"></a>

## FDMXProtocolSACNReceiver::GetIpForUniverseID

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACNReceiver.h, строка 63 · prototype

```
uint32 FDMXProtocolSACNReceiver::GetIpForUniverseID(uint16 InUniverseID)
```

[Разбор связанной реализации](symbols-0875.md#sym-874638)

Комментарий исходника

```
Returns the IP address of a universe
```

<a id="sym-874649"></a>

## FDMXProtocolSACNReceiver::Init

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACNReceiver.h, строка 74 · prototype

```
bool FDMXProtocolSACNReceiver::Init()
```

[Разбор связанной реализации](symbols-0875.md#sym-874628)

Комментарий исходника

```
~ Begin FRunnable implementation
```

<a id="sym-874650"></a>

## FDMXProtocolSACNReceiver::Run

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACNReceiver.h, строка 75 · prototype

```
uint32 FDMXProtocolSACNReceiver::Run()
```

[Разбор связанной реализации](symbols-0875.md#sym-874629)

<a id="sym-874651"></a>

## FDMXProtocolSACNReceiver::Stop

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACNReceiver.h, строка 76 · prototype

```
void FDMXProtocolSACNReceiver::Stop()
```

[Разбор связанной реализации](symbols-0875.md#sym-874630)

<a id="sym-874652"></a>

## FDMXProtocolSACNReceiver::Exit

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACNReceiver.h, строка 77 · prototype

```
void FDMXProtocolSACNReceiver::Exit()
```

[Разбор связанной реализации](symbols-0875.md#sym-874631)

<a id="sym-874653"></a>

## FDMXProtocolSACNReceiver::Tick

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACNReceiver.h, строка 81 · prototype

```
void FDMXProtocolSACNReceiver::Tick()
```

[Разбор связанной реализации](symbols-0875.md#sym-874632)

Комментарий исходника

```
~ Begin FSingleThreadRunnable implementation
```

<a id="sym-874654"></a>

## FDMXProtocolSACNReceiver::GetSingleThreadInterface

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACNReceiver.h, строка 82 · prototype

```
class:FSingleThreadRunnable * FDMXProtocolSACNReceiver::GetSingleThreadInterface()
```

[Разбор связанной реализации](symbols-0875.md#sym-874633)

<a id="sym-874655"></a>

## FDMXProtocolSACNReceiver::Update

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACNReceiver.h, строка 90 · prototype

```
void FDMXProtocolSACNReceiver::Update(const FTimespan & SocketWaitTime)
```

[Разбор связанной реализации](symbols-0875.md#sym-874634)

Комментарий исходника

```
Updates the thread with data from the socket.  
The socket will wait for specified time unless data is received.
```

<a id="sym-874656"></a>

## FDMXProtocolSACNReceiver::DistributeReceivedData

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACNReceiver.h, строка 93 · prototype

```
void FDMXProtocolSACNReceiver::DistributeReceivedData(uint16 UniverseID,const TSharedRef<FArrayReader> & PacketReader)
```

[Разбор связанной реализации](symbols-0875.md#sym-874635)

Комментарий исходника

```
Distributes received data to the protocol to be processed further
```

<a id="sym-874657"></a>

## FDMXProtocolSACNReceiver::HandleDataPacket

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACNReceiver.h, строка 96 · prototype

```
void FDMXProtocolSACNReceiver::HandleDataPacket(uint16 UniverseID,const TSharedRef<FArrayReader> & PacketReader)
```

[Разбор связанной реализации](symbols-0875.md#sym-874636)

Комментарий исходника

```
Handles a received sACN data packet
```

<a id="sym-874658"></a>

## FDMXProtocolSACNReceiver::GetRootPacketType

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACNReceiver.h, строка 99 · prototype

```
uint32 FDMXProtocolSACNReceiver::GetRootPacketType(const TSharedPtr<FArrayReader> & Buffer)
```

[Разбор связанной реализации](symbols-0875.md#sym-874637)

Комментарий исходника

```
Returns the type of the root packet
```

<a id="sym-874659"></a>

## FDMXProtocolSACNSender::FDMXProtocolSACNSender

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACNSender.cpp, строка 27 · function

```
FDMXProtocolSACNSender::FDMXProtocolSACNSender(const TSharedPtr<FDMXProtocolSACN,ESPMode::ThreadSafe> & InSACNProtocol,FSocket & InSocket,TSharedRef<FInternetAddr> InNetworkInterfaceInternetAddr,TSharedRef<FInternetAddr> InDestinationInternetAddr,const bool bInIsMulticast)
```

AST · строки 27–44

```
28 Инициализирует — : Protocol(InSACNProtocol) , Socket(&InSocket) , NetworkInterfaceInternetAddr(InNetworkInterfaceInternetAddr) , DestinationInternetAddr(InDestinationInternetAddr) , bIsMulticast(bInIsMulticast)
34 Вызывает check(DestinationInternetAddr.IsValid())
36 Если (bIsMulticast)
38   Вызывает UE_LOGF(LogDMXProtocol, VeryVerbose, "Created sACN Multicast Sender at %ls", *NetworkInterfaceInternetAddr->ToString(false))
40 Иначе
42   Вызывает UE_LOGF(LogDMXProtocol, VeryVerbose, "Created sACN Sender at %ls sending to %ls", *NetworkInterfaceInternetAddr->ToString(false), *DestinationInternetAddr->ToString(false))
```

<a id="sym-874660"></a>

## FDMXProtocolSACNSender::~FDMXProtocolSACNSender

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACNSender.cpp, строка 46 · function

```
FDMXProtocolSACNSender::~FDMXProtocolSACNSender()
```

AST · строки 46–55

```
48 Если (Socket)
50   Объявляет — ISocketSubsystem* SocketSubsystem = ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM);
51   Вызывает SocketSubsystem->DestroySocket(Socket)
54 Вызывает UE_LOGF(LogDMXProtocol, VeryVerbose, "Destroyed sACN Sender at %ls sending to %ls", *NetworkInterfaceInternetAddr->ToString(false), *DestinationInternetAddr->ToString(false))
```

<a id="sym-874661"></a>

## FDMXProtocolSACNSender::TryCreateUnicastSender

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACNSender.cpp, строка 57 · function

```
TSharedPtr<FDMXProtocolSACNSender> FDMXProtocolSACNSender::TryCreateUnicastSender(const TSharedPtr<FDMXProtocolSACN,ESPMode::ThreadSafe> & SACNProtocol,const FString & InNetworkInterfaceIP,const FString & InUnicastIP)
```

AST · строки 57–96

```
64 Объявляет — TSharedPtr<FInternetAddr> NewNetworkInterfaceInternetAddr = FDMXProtocolUtils::CreateInternetAddr(InNetworkInterfaceIP, ACN_PORT);
65 Если (!NewNetworkInterfaceInternetAddr.IsValid())
67   Вызывает UE_LOGF(LogDMXProtocol, Warning, "Cannot create sACN sender: Invalid IP address: %ls", *InNetworkInterfaceIP)
68   Возвращает nullptr
71 Объявляет — const FIPv4Endpoint NewNetworkInterfaceEndpoint = FIPv4Endpoint(NewNetworkInterfaceInternetAddr);
73 Объявляет — FSocket* NewSocket = FUdpSocketBuilder(TEXT("UDPSACNUnicastSocket")) .AsBlocking() .AsReusable() .BoundToEndpoint(NewNetworkInterfaceEndpoint);
79 Если (!NewSocket)
81   Вызывает UE_LOGF(LogDMXProtocol, Warning, "Invalid Network Interface IP %ls for DMX Port. Please update your Output Port in Project Settings -> Plugins -> DMX Plugin", *InNetworkInterfaceIP)
82   Возвращает nullptr
86 Объявляет — TSharedPtr<FInternetAddr> NewUnicastInternetAddr = FDMXProtocolUtils::CreateInternetAddr(InUnicastIP, ACN_PORT);
87 Если (!NewUnicastInternetAddr.IsValid())
89   Вызывает UE_LOGF(LogDMXProtocol, Warning, "Invalid Unicast IP %ls for DMX Port. Please update your Output Port in Project Settings -> Plugins -> DMX Plugin", *InUnicastIP)
90   Возвращает nullptr
93 Объявляет — TSharedPtr<FDMXProtocolSACNSender> NewSender = MakeShareable(new FDMXProtocolSACNSender(SACNProtocol, *NewSocket, NewNetworkInterfaceInternetAddr.ToSharedRef(), NewUnicastInternetAddr.ToSharedRef(), false));
95 Возвращает NewSender
```

<a id="sym-874662"></a>

## FDMXProtocolSACNSender::TryCreateMulticastSender

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACNSender.cpp, строка 98 · function

```
TSharedPtr<FDMXProtocolSACNSender> FDMXProtocolSACNSender::TryCreateMulticastSender(const TSharedPtr<FDMXProtocolSACN,ESPMode::ThreadSafe> & SACNProtocol,const FString & InNetworkInterfaceIP,const uint8 TTL)
```

AST с фрагментами · строки 98–139

```
105 Ветка препроцессора — #if !PLATFORM_SUPPORTS_UDP_MULTICAST_GROUP
106   Вызывает UE_LOGF(LogDMXProtocol, Warning, "Cannot create a multicast sACN sender. Platform doesn't support UDP multicast groups.")
107   Возвращает nullptr
108   Ветка препроцессора — #else
110     Объявляет — const TSharedPtr<FInternetAddr> NewNetworkInterfaceInternetAddr = FDMXProtocolUtils::CreateInternetAddr(InNetworkInterfaceIP, ACN_PORT);
111     Если (!NewNetworkInterfaceInternetAddr.IsValid())
113       Вызывает UE_LOGF(LogDMXProtocol, Warning, "Cannot create sACN sender: Invalid IP address: %ls", *InNetworkInterfaceIP)
114       Возвращает nullptr
116     Объявляет — FIPv4Endpoint NewNetworkInterfaceEndpoint = FIPv4Endpoint(NewNetworkInterfaceInternetAddr);
118     Объявляет — FSocket* NewSocket = FUdpSocketBuilder(TEXT("UDPSACNMulticastSocket")) .AsBlocking() .AsReusable()
122     Ветка препроцессора — #if PLATFORM_SUPPORTS_UDP_MULTICAST_GROUP
123       Фрагмент с неоднозначным синтаксисом — .WithMulticastLoopback() .WithMulticastInterface(NewNetworkInterfaceEndpoint.Address) .WithMulticastTtl(TTL)
127     Операция — ;
129     Если (!NewSocket)
131       Вызывает UE_LOGF(LogDMXProtocol, Warning, "Invalid Network Interface IP %ls for DMX Port. Please update your Output Ports in Project Settings -> Plugins -> DMX Plugin", *InNetworkInterfaceIP)
132       Возвращает nullptr
135     Объявляет — TSharedPtr<FDMXProtocolSACNSender> NewSender = MakeShareable(new FDMXProtocolSACNSender(SACNProtocol, *NewSocket, NewNetworkInterfaceInternetAddr.ToSharedRef(), NewNetworkInterfaceInternetAddr.ToSharedRef(), true));
137     Возвращает NewSender
```

<a id="sym-874663"></a>

## FDMXProtocolSACNSender::EqualsEndpoint

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACNSender.cpp, строка 141 · function

```
bool FDMXProtocolSACNSender::EqualsEndpoint(const FString & NetworkInterfaceIP,const FString & DestinationIPAddress) const
```

AST · строки 141–154

```
143 Объявляет — TSharedPtr<FInternetAddr> OtherNetworkInterfaceInternetAddr = FDMXProtocolUtils::CreateInternetAddr(NetworkInterfaceIP, ACN_PORT);
144 Если (OtherNetworkInterfaceInternetAddr.IsValid() && OtherNetworkInterfaceInternetAddr->CompareEndpoints(*NetworkInterfaceInternetAddr))
146   Объявляет — TSharedPtr<FInternetAddr> OtherDestinationInternetAddr = FDMXProtocolUtils::CreateInternetAddr(DestinationIPAddress, ACN_PORT);
147   Если (OtherDestinationInternetAddr.IsValid() && OtherDestinationInternetAddr->CompareEndpoints(*DestinationInternetAddr))
149     Возвращает true
153 Возвращает false
```

<a id="sym-874664"></a>

## FDMXProtocolSACNSender::AssignOutputPort

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACNSender.cpp, строка 156 · function

```
void FDMXProtocolSACNSender::AssignOutputPort(const TSharedPtr<FDMXOutputPort,ESPMode::ThreadSafe> & OutputPort)
```

AST · строки 156–160

```
158 Вызывает check(!AssignedOutputPorts.Contains(OutputPort))
159 Вызывает AssignedOutputPorts.Add(OutputPort)
```

<a id="sym-874665"></a>

## FDMXProtocolSACNSender::UnassignOutputPort

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACNSender.cpp, строка 162 · function

```
void FDMXProtocolSACNSender::UnassignOutputPort(const TSharedPtr<FDMXOutputPort,ESPMode::ThreadSafe> & OutputPort)
```

AST · строки 162–166

```
164 Вызывает check(AssignedOutputPorts.Contains(OutputPort))
165 Вызывает AssignedOutputPorts.Remove(OutputPort)
```

<a id="sym-874666"></a>

## FDMXProtocolSACNSender::IsCausingLoopback

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACNSender.cpp, строка 168 · function

```
bool FDMXProtocolSACNSender::IsCausingLoopback() const
```

Результат определяет оператор == для левого операнда CommunicationType и правого операнда EDMXCommunicationType::Broadcast.

AST · строки 168–171

```
170 Возвращает CommunicationType == EDMXCommunicationType::Broadcast
```

<a id="sym-874667"></a>

## FDMXProtocolSACNSender::SendDMXSignal

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACNSender.cpp, строка 173 · function

```
void FDMXProtocolSACNSender::SendDMXSignal(const FDMXSignalSharedRef & DMXSignal)
```

AST · строки 173–242

```
176 Объявляет — const FScopeLock SendDMXLock(&SendDMXCriticalSection);
178 Объявляет — TArray<uint8> Packet;
180 Объявляет — FDMXProtocolE131RootLayerPacket RootLayer;
181 Объявляет — static FGuid Guid = FGuid::NewGuid();
182 Вызывает FMemory::Memcpy(RootLayer.CID.GetData(), &Guid, ACN_CIDBYTES)
184 Вызывает Packet.Append(*RootLayer.Pack(ACN_DMX_SIZE))
186 Объявляет — int32 UniverseID = DMXSignal->ExternUniverseID;
188 Вызывает check(UniverseID > 0 && UniverseID <= TNumericLimits<uint16>::Max())
189 Объявляет — FDMXProtocolE131FramingLayerPacket FramingLayer;
190 Записывает в FramingLayer.Universe значение UniverseID
191 Записывает в FramingLayer.SequenceNumber значение UniverseIDToSequenceNumberMap.FindOrAdd(UniverseID, TNumericLimits<uint8>::Max())++
192 Записывает в FramingLayer.Priority значение DMXSignal->Priority
193 Вызывает Packet.Append(*FramingLayer.Pack(ACN_DMX_SIZE))
195 Объявляет — FDMXProtocolE131DMPLayerPacket DMPLayer;
196 Записывает в DMPLayer.AddressIncrement значение ACN_ADDRESS_INC
197 Записывает в DMPLayer.PropertyValueCount значение ACN_DMX_SIZE + 1
198 Вызывает FMemory::Memcpy(DMPLayer.DMX.GetData(), DMXSignal->ChannelData.GetData(), ACN_DMX_SIZE)
200 Вызывает Packet.Append(*DMPLayer.Pack(ACN_DMX_SIZE))
202 Объявляет — const int32 SendDataSize = Packet.Num();
205 Объявляет — static bool bErrorEverLogged = false;
206 Объявляет — TSharedPtr<FInternetAddr> CurrentDestination = DestinationInternetAddr;
209 Если (bIsMulticast)
211   Объявляет — ISocketSubsystem* SocketSubsystem = ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM);
212   Записывает в CurrentDestination значение SocketSubsystem->CreateInternetAddr()
214   Объявляет — uint32 IpForUniverse = FDMXProtocolSACNUtils::GetIpForUniverseID(UniverseID);
215   Вызывает CurrentDestination->SetIp(IpForUniverse)
216   Вызывает CurrentDestination->SetPort(ACN_PORT)
219 Объявляет — int32 BytesSent = -1;
220 Если (Socket->SendTo(Packet.GetData(), Packet.Num(), BytesSent, *CurrentDestination))
222   Вызывает INC_DWORD_STAT(STAT_SACNPackagesSent)
224 Иначе
226   Если (!bErrorEverLogged)
228     Объявляет — ISocketSubsystem* SocketSubsystem = ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM);
229     Объявляет — TEnumAsByte<ESocketErrors> RecvFromError = SocketSubsystem->GetLastErrorCode();
231     Вызывает UE_LOGF(LogDMXProtocol, Error, "Socket subsystem failed sending DMX to %ls with Error Code %d", *DestinationInternetAddr->ToString(false), RecvFromError.GetValue())
233     Записывает в bErrorEverLogged значение true
237 Если (BytesSent != SendDataSize && !bErrorEverLogged)
239   Вызывает UE_LOGF(LogDMXProtocol, Warning, "Incomplete DMX Packet sent to %ls", *DestinationInternetAddr->ToString(false))
240   Записывает в bErrorEverLogged значение true
```

<a id="sym-874668"></a>

## FDMXProtocolSACNSender::operator =

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACNSender.h, строка 28 · prototype

```
FDMXProtocolSACNSender & FDMXProtocolSACNSender::operator =(const FDMXProtocolSACNSender &)
```

Явное объявление · строки 28–28

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-874669"></a>

## FDMXProtocolSACNSender::FDMXProtocolSACNSender

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACNSender.h, строка 29 · prototype

```
FDMXProtocolSACNSender::FDMXProtocolSACNSender(const FDMXProtocolSACNSender &)
```

Явное объявление · строки 29–29

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-874670"></a>

## FDMXProtocolSACNSender::FDMXProtocolSACNSender

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACNSender.h, строка 32 · prototype

```
FDMXProtocolSACNSender::FDMXProtocolSACNSender(const TSharedPtr<FDMXProtocolSACN,ESPMode::ThreadSafe> & InSACNProtocol,FSocket & InSocket,TSharedRef<FInternetAddr> InNetworkInternetAddr,TSharedRef<FInternetAddr> InDestinationInternetAddr,const bool bInIsMulticast)
```

[Разбор связанной реализации](symbols-0875.md#sym-874659)

Комментарий исходника

```
Constructor. Hidden on purpose, use TryCreateUnicastSender and TryCreateMulticastSender instead.
```

<a id="sym-874671"></a>

## FDMXProtocolSACNSender::~FDMXProtocolSACNSender

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACNSender.h, строка 36 · prototype

```
FDMXProtocolSACNSender::~FDMXProtocolSACNSender()
```

[Разбор связанной реализации](symbols-0875.md#sym-874660)

Комментарий исходника

```
Destructor
```

<a id="sym-874672"></a>

## FDMXProtocolSACNSender::TryCreateUnicastSender

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACNSender.h, строка 47 · prototype

```
TSharedPtr<FDMXProtocolSACNSender> FDMXProtocolSACNSender::TryCreateUnicastSender(const TSharedPtr<FDMXProtocolSACN,ESPMode::ThreadSafe> & SACNProtocol,const FString & InNetworkInterfaceIP,const FString & InUnicastIP)
```

[Разбор связанной реализации](symbols-0875.md#sym-874661)

Комментарий исходника

```
Creates a new unicast sender for the specified IP address. Returns null if no sender can be created.
Note: Doesn't test if another sender on same IP already exists. Use EqualsEndpoint method to test other instances.
If another sender exists that handles IPAddress, reuse that instead.

@param SACNProtocol			The protocol instance that wants to create the sender
@param InNetworkInterfaceIP		The IP address of the network interface that is used to send data
@param InUnicastIP				The IP address to unicast to.
```

<a id="sym-874673"></a>

## FDMXProtocolSACNSender::TryCreateMulticastSender

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACNSender.h, строка 57 · prototype

```
TSharedPtr<FDMXProtocolSACNSender> FDMXProtocolSACNSender::TryCreateMulticastSender(const TSharedPtr<FDMXProtocolSACN,ESPMode::ThreadSafe> & SACNProtocol,const FString & InNetworkInterfaceIP,const uint8 TTL)
```

[Разбор связанной реализации](symbols-0875.md#sym-874662)

Комментарий исходника

```
Creates a new multicast sender for the specified IP address. Returns null if no sender can be created.
Note: Doesn't test if another sender on same IP already exists. Use EqualsEndpoint method to test other instances.
If another sender exists that handles IPAddress, reuse that instead.

@param SACNProtocol			The protocol instance that wants to create the sender
@param InNetworkInterfaceIP		The IP address of the network interface that is used to send data
```

<a id="sym-874674"></a>

## FDMXProtocolSACNSender::SendDMXSignal

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACNSender.h, строка 60 · prototype

```
void FDMXProtocolSACNSender::SendDMXSignal(const FDMXSignalSharedRef & DMXSignal)
```

[Разбор связанной реализации](symbols-0875.md#sym-874667)

Комментарий исходника

```
~Begin IDMXSender Interface
```

<a id="sym-874675"></a>

## FDMXProtocolSACNSender::IsCausingLoopback

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACNSender.h, строка 65 · prototype

```
bool FDMXProtocolSACNSender::IsCausingLoopback() const
```

[Разбор связанной реализации](symbols-0875.md#sym-874666)

Комментарий исходника

```
Returns true if the sender causes loopbacks over the network
```

<a id="sym-874676"></a>

## FDMXProtocolSACNSender::EqualsEndpoint

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACNSender.h, строка 68 · prototype

```
bool FDMXProtocolSACNSender::EqualsEndpoint(const FString & NetworkInterfaceIP,const FString & DestinationIPAddress) const
```

[Разбор связанной реализации](symbols-0875.md#sym-874663)

Комментарий исходника

```
Returns true if the sender uses specified endpoint
```

<a id="sym-874677"></a>

## FDMXProtocolSACNSender::AssignOutputPort

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACNSender.h, строка 71 · prototype

```
void FDMXProtocolSACNSender::AssignOutputPort(const TSharedPtr<FDMXOutputPort,ESPMode::ThreadSafe> & OutputPort)
```

[Разбор связанной реализации](symbols-0875.md#sym-874664)

Комментарий исходника

```
Assigns an output port to be handled by this sender
```

<a id="sym-874678"></a>

## FDMXProtocolSACNSender::UnassignOutputPort

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACNSender.h, строка 74 · prototype

```
void FDMXProtocolSACNSender::UnassignOutputPort(const TSharedPtr<FDMXOutputPort,ESPMode::ThreadSafe> & OutputPort)
```

[Разбор связанной реализации](symbols-0875.md#sym-874665)

Комментарий исходника

```
Unassigns an output port from this sender
```

<a id="sym-874679"></a>

## FDMXProtocolSACNSender::ContainsOutputPort

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACNSender.h, строка 77 · function

```
bool FDMXProtocolSACNSender::ContainsOutputPort(const TSharedPtr<FDMXOutputPort,ESPMode::ThreadSafe> & OutputPort) const
```

Возвращает результат AssignedOutputPorts.Contains с аргументами OutputPort. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–77

```
77 Возвращает AssignedOutputPorts.Contains(OutputPort)
```

<a id="sym-874680"></a>

## FDMXProtocolSACNSender::GetNumAssignedOutputPorts

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACNSender.h, строка 80 · function

```
int32 FDMXProtocolSACNSender::GetNumAssignedOutputPorts() const
```

Возвращает результат AssignedOutputPorts.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–80

```
80 Возвращает AssignedOutputPorts.Num()
```

<a id="sym-874681"></a>

## FDMXProtocolSACNSender::GetAssignedOutputPorts

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACNSender.h, строка 83 · function

```
const TSet<TSharedPtr<FDMXOutputPort,ESPMode::ThreadSafe>> & FDMXProtocolSACNSender::GetAssignedOutputPorts() const
```

Границы Ctags · строки 83–83

```
83 Возвращает AssignedOutputPorts
```

<a id="sym-874682"></a>

## FDMXProtocolSACNSequenceNumber::FDMXProtocolSACNSequenceNumber

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACNTypes.h, строка 10 · function

```
FDMXProtocolSACNSequenceNumber::FDMXProtocolSACNSequenceNumber()
```

AST · строки 10–12

```
11 Инициализирует — : Curr(0x00)
12 Пустое тело функции.
```

<a id="sym-874683"></a>

## FDMXProtocolSACNSequenceNumber::Increment

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACNTypes.h, строка 14 · function

```
uint8 FDMXProtocolSACNSequenceNumber::Increment()
```

AST · строки 14–22

```
16 Если (Curr == 0xFF)
18   Записывает в Curr значение 0x00
21 Возвращает Curr++
```

<a id="sym-874684"></a>

## FDMXProtocolSACNUtils::GetIpForUniverseID

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACNUtils.cpp, строка 10 · function

```
uint32 FDMXProtocolSACNUtils::GetIpForUniverseID(uint16 InUniverseID)
```

AST · строки 10–26

```
12 Объявляет — ISocketSubsystem* SocketSubsystem = ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM);
13 Объявляет — TSharedPtr<FInternetAddr> InternetAddr = SocketSubsystem->CreateInternetAddr();
14 Объявляет — uint32 ReturnAddress = 0;
15 Объявляет — FBufferArchive IP;
16 Объявляет — uint8 IP_0 = ACN_UNIVERSE_IP_0;
17 Объявляет — uint8 IP_1 = ACN_UNIVERSE_IP_1;
18 Операция — IP << IP_0
19 Операция — IP << IP_1
20 Вызывает IP.ByteSwap(&InUniverseID, sizeof(uint16))
21 Операция — IP << InUniverseID
23 Вызывает InternetAddr->SetRawIp(IP)
24 Вызывает InternetAddr->GetIp(ReturnAddress)
25 Возвращает ReturnAddress
```

<a id="sym-874685"></a>

## FDMXProtocolSACNUtils::GetIpForUniverseID

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACNUtils.h, строка 16 · prototype

```
uint32 FDMXProtocolSACNUtils::GetIpForUniverseID(uint16 InUniverseID)
```

[Разбор связанной реализации](symbols-0875.md#sym-874684)

Комментарий исходника

```
Returns the SACN specific IP for a Universe ID
```

<a id="sym-874686"></a>

## FDMXProtocolSACNUtils::FDMXProtocolSACNUtils

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/DMXProtocolSACNUtils.h, строка 19 · prototype

```
FDMXProtocolSACNUtils::FDMXProtocolSACNUtils()
```

Явное объявление · строки 19–19

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-874687"></a>

## FDMXProtocolE131RootLayerPacket::Pack

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/Packets/DMXProtocolE131PDUPacket.cpp, строка 9 · function

```
TSharedPtr<FBufferArchive> FDMXProtocolE131RootLayerPacket::Pack(uint16 PropertiesNum)
```

AST · строки 9–15

```
11 Объявляет — TSharedPtr<FBufferArchive> Writer = MakeShared<FBufferArchive>();
12 Объявляет — uint16 PayloadLength = ACN_DMX_MIN_PACKAGE_SIZE - ACN_RLP_PREAMBLE_SIZE + PropertiesNum;
13 Вызывает Serialize(*Writer, PayloadLength)
14 Возвращает Writer
```

<a id="sym-874688"></a>

## FDMXProtocolE131RootLayerPacket::Serialize

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/Packets/DMXProtocolE131PDUPacket.cpp, строка 17 · function

```
void FDMXProtocolE131RootLayerPacket::Serialize(FArchive & Ar,uint16 & PayloadLength)
```

AST · строки 17–38

```
19 Вызывает Ar.SetByteSwapping(true)
20 Операция — Ar << PreambleSize
21 Операция — Ar << PostambleSize
22 Вызывает Ar.SetByteSwapping(false)
23 Вызывает Ar.Serialize(reinterpret_cast<void*>(ACNPacketIdentifier.GetData()), ACN_IDENTIFIER_SIZE)
24 Вызывает Ar.SetByteSwapping(true)
25 Если (Ar.IsLoading())
27   Операция — Ar << FlagsAndLength
28   Записывает в PayloadLength значение FlagsAndLength & 0x0fff
30 Иначе
32   Записывает в FlagsAndLength значение 0x7000 | (PayloadLength & 0x0fff)
33   Операция — Ar << FlagsAndLength
35 Операция — Ar << Vector
36 Вызывает Ar.SetByteSwapping(false)
37 Вызывает Ar.Serialize(reinterpret_cast<void*>(CID.GetData()), ACN_CIDBYTES)
```

<a id="sym-874689"></a>

## FDMXProtocolE131FramingLayerPacket::Pack

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/Packets/DMXProtocolE131PDUPacket.cpp, строка 41 · function

```
TSharedPtr<FBufferArchive> FDMXProtocolE131FramingLayerPacket::Pack(uint16 PropertiesNum)
```

AST · строки 41–47

```
43 Объявляет — TSharedPtr<FBufferArchive> Writer = MakeShared<FBufferArchive>();
44 Объявляет — uint16 PayloadLength = ACN_DMX_MIN_PACKAGE_SIZE - ACN_DMX_ROOT_PACKAGE_SIZE + PropertiesNum;
45 Вызывает Serialize(*Writer, PayloadLength)
46 Возвращает Writer
```

<a id="sym-874690"></a>

## FDMXProtocolE131FramingLayerPacket::Serialize

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/Packets/DMXProtocolE131PDUPacket.cpp, строка 49 · function

```
void FDMXProtocolE131FramingLayerPacket::Serialize(FArchive & Ar,uint16 & PayloadLength)
```

AST · строки 49–71

```
51 Вызывает Ar.SetByteSwapping(true)
52 Если (Ar.IsLoading())
54   Операция — Ar << FlagsAndLength
55   Записывает в PayloadLength значение FlagsAndLength & 0x0fff
57 Иначе
59   Записывает в FlagsAndLength значение 0x7000 | (PayloadLength & 0x0fff)
60   Операция — Ar << FlagsAndLength
62 Операция — Ar << Vector
63 Вызывает Ar.SetByteSwapping(false)
64 Вызывает Ar.Serialize(reinterpret_cast<void*>(SourceName.GetData()), ACN_SOURCE_NAME_SIZE)
65 Вызывает Ar.SetByteSwapping(true)
66 Операция — Ar << Priority
67 Операция — Ar << SynchronizationAddress
68 Операция — Ar << SequenceNumber
69 Операция — Ar << Options
70 Операция — Ar << Universe
```

<a id="sym-874691"></a>

## FDMXProtocolE131DMPLayerPacket::Pack

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/Packets/DMXProtocolE131PDUPacket.cpp, строка 74 · function

```
TSharedPtr<FBufferArchive> FDMXProtocolE131DMPLayerPacket::Pack(uint16 PropertiesNum)
```

AST · строки 74–80

```
76 Объявляет — TSharedPtr<FBufferArchive> Writer = MakeShared<FBufferArchive>();
77 Объявляет — uint16 PayloadLength = ACN_DMX_MIN_PACKAGE_SIZE - ACN_DMX_ROOT_PACKAGE_SIZE - ACN_DMX_PDU_FRAMING_PACKAGE_SIZE + PropertiesNum;
78 Вызывает Serialize(*Writer, PayloadLength)
79 Возвращает Writer
```

<a id="sym-874692"></a>

## FDMXProtocolE131DMPLayerPacket::Serialize

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/Packets/DMXProtocolE131PDUPacket.cpp, строка 82 · function

```
void FDMXProtocolE131DMPLayerPacket::Serialize(FArchive & Ar,uint16 & PayloadLength)
```

AST · строки 82–105

```
84 Вызывает Ar.SetByteSwapping(true)
85 Если (Ar.IsLoading())
87   Операция — Ar << FlagsAndLength
88   Записывает в PayloadLength значение FlagsAndLength & 0x0fff
90 Иначе
92   Записывает в FlagsAndLength значение 0x7000 | (PayloadLength & 0x0fff)
93   Операция — Ar << FlagsAndLength
95 Операция — Ar << Vector
96 Операция — Ar << AddressTypeAndDataType
97 Операция — Ar << FirstPropertyAddress
98 Операция — Ar << AddressIncrement
99 Операция — Ar << PropertyValueCount
100 Операция — Ar << STARTCode
101 Вызывает Ar.SetByteSwapping(false)
104 Вызывает Ar.Serialize(reinterpret_cast<void*>(DMX.GetData()), PropertyValueCount - 1)
```

<a id="sym-874693"></a>

## FDMXProtocolE131RootLayerPacket::Pack

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/Packets/DMXProtocolE131PDUPacket.h, строка 14 · prototype

```
TSharedPtr<FBufferArchive> FDMXProtocolE131RootLayerPacket::Pack(const uint16 PropertiesNum)
```

[Разбор связанной реализации](symbols-0875.md#sym-874687)

Комментарий исходника

```
~ Begin IDMXProtocolPacket implementation
```

<a id="sym-874694"></a>

## FDMXProtocolE131RootLayerPacket::Serialize

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/Packets/DMXProtocolE131PDUPacket.h, строка 17 · prototype

```
void FDMXProtocolE131RootLayerPacket::Serialize(FArchive & Ar,uint16 & PayloadLength)
```

[Разбор связанной реализации](symbols-0875.md#sym-874688)

<a id="sym-874695"></a>

## FDMXProtocolE131FramingLayerPacket::Pack

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/Packets/DMXProtocolE131PDUPacket.h, строка 33 · prototype

```
TSharedPtr<FBufferArchive> FDMXProtocolE131FramingLayerPacket::Pack(const uint16 PropertiesNum)
```

[Разбор связанной реализации](symbols-0875.md#sym-874689)

Комментарий исходника

```
~ Begin IDMXProtocolPacket implementation
```

<a id="sym-874696"></a>

## FDMXProtocolE131FramingLayerPacket::Serialize

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/Packets/DMXProtocolE131PDUPacket.h, строка 36 · prototype

```
void FDMXProtocolE131FramingLayerPacket::Serialize(FArchive & Ar,uint16 & PayloadLength)
```

[Разбор связанной реализации](symbols-0875.md#sym-874690)

<a id="sym-874697"></a>

## FDMXProtocolE131DMPLayerPacket::FDMXProtocolE131DMPLayerPacket

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/Packets/DMXProtocolE131PDUPacket.h, строка 53 · function

```
FDMXProtocolE131DMPLayerPacket::FDMXProtocolE131DMPLayerPacket()
```

Передаёт управление DMX.AddZeroed с аргументами ACN_DMX_SIZE. Сам вызов записан как отдельная инструкция.

AST · строки 53–57

```
56 Вызывает DMX.AddZeroed(ACN_DMX_SIZE)
```

<a id="sym-874698"></a>

## FDMXProtocolE131DMPLayerPacket::Pack

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/Packets/DMXProtocolE131PDUPacket.h, строка 60 · prototype

```
TSharedPtr<FBufferArchive> FDMXProtocolE131DMPLayerPacket::Pack(const uint16 PropertiesNum)
```

[Разбор связанной реализации](symbols-0875.md#sym-874691)

Комментарий исходника

```
~ Begin IDMXProtocolPacket implementation
```

<a id="sym-874699"></a>

## FDMXProtocolE131DMPLayerPacket::Serialize

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Private/Packets/DMXProtocolE131PDUPacket.h, строка 63 · prototype

```
void FDMXProtocolE131DMPLayerPacket::Serialize(FArchive & Ar,uint16 & PayloadLength)
```

[Разбор связанной реализации](symbols-0875.md#sym-874692)

<a id="sym-874700"></a>

## FDMXProtocolFactorySACN::CreateProtocol

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Public/DMXProtocolSACNModule.h, строка 19 · prototype

```
IDMXProtocolPtr FDMXProtocolFactorySACN::CreateProtocol(const FName & ProtocolName)
```

[Разбор связанной реализации](symbols-0875.md#sym-874614)

<a id="sym-874701"></a>

## FDMXProtocolSACNModule::StartupModule

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Public/DMXProtocolSACNModule.h, строка 37 · prototype

```
void FDMXProtocolSACNModule::StartupModule()
```

[Разбор связанной реализации](symbols-0875.md#sym-874615)

Комментарий исходника

```
~ Begin IModuleInterface implementation
```

<a id="sym-874702"></a>

## FDMXProtocolSACNModule::ShutdownModule

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Public/DMXProtocolSACNModule.h, строка 38 · prototype

```
void FDMXProtocolSACNModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0875.md#sym-874616)

<a id="sym-874703"></a>

## FDMXProtocolSACNModule::Get

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Public/DMXProtocolSACNModule.h, строка 41 · prototype

```
FDMXProtocolSACNModule & FDMXProtocolSACNModule::Get()
```

[Разбор связанной реализации](symbols-0875.md#sym-874617)

<a id="sym-874704"></a>

## FDMXProtocolSACNModule::RegisterWithProtocolModule

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Public/DMXProtocolSACNModule.h, строка 45 · prototype

```
void FDMXProtocolSACNModule::RegisterWithProtocolModule(TArray<FDMXProtocolRegistrationParams> & InOutProtocolRegistrationParamsArray)
```

[Разбор связанной реализации](symbols-0875.md#sym-874618)

Комментарий исходника

```
Registers this sACN implementation with the Protocol Module
```

<a id="sym-874705"></a>

## FDMXProtocolSACNModule::SendDMXCommandHandler

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Public/DMXProtocolSACNModule.h, строка 57 · prototype

```
void FDMXProtocolSACNModule::SendDMXCommandHandler(const TArray<FString> & Args)
```

[Разбор связанной реализации](symbols-0875.md#sym-874619)

Комментарий исходника

```
Sending DMX through console command
Command structure is DMX.SACN.SendDMX [UniverseID] Channel:Value Channel:Value Channel:Value ...
Example:
DMX.SACN.SendDMX 7 25:156 26:0 27:10 28:15
It will send the DMX to Universe 7. It could be any value from 0 to 64214
And it update the channels values for channel 25, 26, 27, 28 with values 156, 0, 10, 15
Channel could be any value from 0 to 511
Value could be any value from 0 to 255
```

<a id="sym-874706"></a>

## FDMXProtocolSACNModule::ResetDMXSendUniverseHandler

Plugins/VirtualProduction/DMX/DMXProtocol/Source/DMXProtocolSACN/Public/DMXProtocolSACNModule.h, строка 65 · prototype

```
void FDMXProtocolSACNModule::ResetDMXSendUniverseHandler(const TArray<FString> & Args)
```

[Разбор связанной реализации](symbols-0875.md#sym-874620)

Комментарий исходника

```
Reset DMX through console command
Command structure is DMX.SACN.ResetDMXSend [UniverseID]
Example:
DMX.SACN.ResetDMXSend 7
```

<a id="sym-874707"></a>

## DECLARE_LOG_CATEGORY_CLASS

Plugins/VirtualProduction/DMX/DatasmithMVR/Source/DatasmithMVRTranslator/Private/DatasmithMVRNativeTranslator.cpp, строка 20 · prototype

```
DECLARE_LOG_CATEGORY_CLASS(LogDatasmithMVRNativeTranslator,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-327)

<a id="sym-874708"></a>

## FDatasmithMVRNativeTranslator::LoadScene

Plugins/VirtualProduction/DMX/DatasmithMVR/Source/DatasmithMVRTranslator/Private/DatasmithMVRNativeTranslator.cpp, строка 22 · function

```
bool FDatasmithMVRNativeTranslator::LoadScene(TSharedRef<IDatasmithScene> InOutScene)
```

AST · строки 22–81

```
24 Объявляет — const bool bNativeTranslatorSuccess = FDatasmithNativeTranslator::LoadScene(InOutScene);
25 Если (!bNativeTranslatorSuccess)
27   Возвращает false
30 Объявляет — TArray<TObjectPtr<UDatasmithOptionsBase>> ImportOptionsArray;
31 Вызывает GetSceneImportOptions(ImportOptionsArray)
33 Объявляет — const TObjectPtr<UDatasmithOptionsBase>* ImportOptionsPtr = Algo::FindByPredicate(ImportOptionsArray, [](const UDatasmithOptionsBase* ImportOptions) { return ImportOptions->GetClass() == UDatasmithMVRImportOptions::StaticClass(); });
37 Объявляет — UDatasmithMVRImportOptions* MVRImportOptions = ImportOptionsPtr ? Cast<UDatasmithMVRImportOptions>(*ImportOptionsPtr) : nullptr;
38 Если (MVRImportOptions && !MVRImportOptions->bImportMVR)
41   Возвращает true
44 Объявляет — FString MVRFilePathAndName;
45 Если (!FindMVRFile(MVRFilePathAndName))
48   Возвращает true
52 Если (!IsInGameThread())
55   Вызывает AsyncTask(ENamedThreads::GameThread, []() { const FNotificationInfo Info(NSLOCTEXT("FDatasmithMVRNativeTranslator", "InterchangeNotSupportedNotification", "MVR Import is not supported when importing Datasmith via interchange")); FSlateNotificationManager::Get().AddNotification(Info); })
62   Возвращает true
65 Вызывает InOutScene->SetHost(TEXT("DatasmithMVRNativeTranslator"))
66 Вызывает InOutScene->SetProductName(TEXT("DatasmithMVRNativeTranslator"))
68 Объявляет — UDMXLibrary* DMXLibrary = CreateDMXLibraryFromMVR(MVRFilePathAndName);
69 Если (DMXLibrary)
71   Вызывает ReplaceMVRActorsWithMVRSceneActor(InOutScene, DMXLibrary)
73 Иначе
75   Объявляет — const FNotificationInfo Info(NSLOCTEXT("FDatasmithMVRNativeTranslator", "FailedToImportMVRFileNotification", "Failed to import MVR. See log for details."));
76   Вызывает FSlateNotificationManager::Get().AddNotification(Info)
80 Возвращает true
```

<a id="sym-874709"></a>

## FDatasmithMVRNativeTranslator::LoadScene::__anon15f25d9b0102

Plugins/VirtualProduction/DMX/DatasmithMVR/Source/DatasmithMVRTranslator/Private/DatasmithMVRNativeTranslator.cpp, строка 34 · function

```
FDatasmithMVRNativeTranslator::LoadScene::__anon15f25d9b0102(const UDatasmithOptionsBase* ImportOptions)
```

Лямбда AST · строки 34–36

```
33 Захват лямбды — []
35 Возвращает ImportOptions->GetClass() == UDatasmithMVRImportOptions::StaticClass()
```

<a id="sym-874710"></a>

## FDatasmithMVRNativeTranslator::LoadScene::__anon15f25d9b0202

Plugins/VirtualProduction/DMX/DatasmithMVR/Source/DatasmithMVRTranslator/Private/DatasmithMVRNativeTranslator.cpp, строка 56 · function

```
FDatasmithMVRNativeTranslator::LoadScene::__anon15f25d9b0202()
```

Лямбда AST · строки 56–59

```
55 Захват лямбды — []
57 Объявляет — const FNotificationInfo Info(NSLOCTEXT("FDatasmithMVRNativeTranslator", "InterchangeNotSupportedNotification", "MVR Import is not supported when importing Datasmith via interchange"));
58 Вызывает FSlateNotificationManager::Get().AddNotification(Info)
```

<a id="sym-874711"></a>

## FDatasmithMVRNativeTranslator::GetSceneImportOptions

Plugins/VirtualProduction/DMX/DatasmithMVR/Source/DatasmithMVRTranslator/Private/DatasmithMVRNativeTranslator.cpp, строка 83 · function

```
void FDatasmithMVRNativeTranslator::GetSceneImportOptions(TArray<TObjectPtr<UDatasmithOptionsBase>> & Options)
```

AST · строки 83–88

```
85 Вызывает FDatasmithNativeTranslator::GetSceneImportOptions(Options)
87 Вызывает Options.Add(Datasmith::MakeOptionsPtr<UDatasmithMVRImportOptions>())
```

<a id="sym-874712"></a>

## FDatasmithMVRNativeTranslator::FindMVRFile

Plugins/VirtualProduction/DMX/DatasmithMVR/Source/DatasmithMVRTranslator/Private/DatasmithMVRNativeTranslator.cpp, строка 90 · function

```
bool FDatasmithMVRNativeTranslator::FindMVRFile(FString & OutMVRFilePathAndName) const
```

AST · строки 90–123

```
92 Объявляет — const FString DatasmithFilePathAndName = GetSource().GetSourceFile();
93 Объявляет — const FString DatasmithFileName = FPaths::GetBaseFilename(DatasmithFilePathAndName);
94 Объявляет — const FString DatasmithPath = FPaths::GetPath(DatasmithFilePathAndName);
95 Объявляет — const FString DatasmithAssetsPath = FPaths::GetPath(DatasmithFilePathAndName) / DatasmithFileName + TEXT("_Assets");
97 Объявляет — const FString MVRFilename = FPaths::GetBaseFilename(DatasmithFilePathAndName) + TEXT(".mvr");
98 Если (FPaths::FileExists(DatasmithPath / MVRFilename))
100   Записывает в OutMVRFilePathAndName значение DatasmithPath / MVRFilename
101   Возвращает true
103 Иначе
103   Если (FPaths::FileExists(DatasmithAssetsPath / MVRFilename))
105     Записывает в OutMVRFilePathAndName значение DatasmithAssetsPath / MVRFilename
106     Возвращает true
110 Объявляет — const FString MVRFilenameNoUnderscores = MVRFilename.Replace(TEXT("_"), TEXT(" "));
111 Если (FPaths::FileExists(DatasmithPath / MVRFilenameNoUnderscores))
113   Записывает в OutMVRFilePathAndName значение DatasmithPath / MVRFilenameNoUnderscores
114   Возвращает true
116 Иначе
116   Если (FPaths::FileExists(DatasmithAssetsPath / MVRFilenameNoUnderscores))
118     Записывает в OutMVRFilePathAndName значение DatasmithAssetsPath / MVRFilenameNoUnderscores
119     Возвращает true
122 Возвращает false
```

<a id="sym-874713"></a>

## FDatasmithMVRNativeTranslator::CreateDMXLibraryFromMVR

Plugins/VirtualProduction/DMX/DatasmithMVR/Source/DatasmithMVRTranslator/Private/DatasmithMVRNativeTranslator.cpp, строка 125 · function

```
UDMXLibrary * FDatasmithMVRNativeTranslator::CreateDMXLibraryFromMVR(const FString & MVRFilePathAndName) const
```

AST · строки 125–156

```
127 Если (!ensureMsgf(FPaths::FileExists(MVRFilePathAndName), TEXT("Tried to create a DMX Library from MVR, but the MVR file doesn't exist anymore.")))
129   Возвращает nullptr
132 Объявляет — UDMXLibraryFromMVRFactory* DMXLibraryFromMVRFactory = NewObject<UDMXLibraryFromMVRFactory>();
134 Объявляет — const FString SceneName = GetSource().GetSceneName();
135 Объявляет — const FString DMXLibraryName = FPaths::GetBaseFilename(TEXT("DMXLibrary_") + SceneName);
136 Объявляет — const FString PackageName = TEXT("/Game") / SceneName / DMXLibraryName;
137 Объявляет — UPackage* DMXLibraryAssetPackage = CreatePackage(*PackageName);
138 Вызывает DMXLibraryAssetPackage->FullyLoad()
140 Объявляет — bool bOperationCanceled;
141 Объявляет — UObject* NewDMXLibraryObject = DMXLibraryFromMVRFactory->FactoryCreateFile(UDMXLibrary::StaticClass(), DMXLibraryAssetPackage, *DMXLibraryName, RF_Public | RF_Standalone | RF_Transactional, MVRFilePathAndName, nullptr, GWarn, bOperationCanceled);
142 Если (bOperationCanceled)
144   Возвращает nullptr
147 Если (UDMXLibrary* DMXLibrary = Cast<UDMXLibrary>(NewDMXLibraryObject))
149   Вызывает FAssetRegistryModule::AssetCreated(DMXLibrary)
150   Вызывает DMXLibrary->MarkPackageDirty()
152   Возвращает DMXLibrary
155 Возвращает nullptr
```

<a id="sym-874714"></a>

## FDatasmithMVRNativeTranslator::ReplaceMVRActorsWithMVRSceneActor

Plugins/VirtualProduction/DMX/DatasmithMVR/Source/DatasmithMVRTranslator/Private/DatasmithMVRNativeTranslator.cpp, строка 158 · function

```
void FDatasmithMVRNativeTranslator::ReplaceMVRActorsWithMVRSceneActor(const TSharedRef<IDatasmithScene> & InOutScene,UDMXLibrary * DMXLibrary) const
```

AST · строки 158–262

```
160 Если (!ensureMsgf(DMXLibrary, TEXT("Tried to create an MVR scene in the datasmith scene, but DMXLibrary is null.")))
162   Завершает вызов без значения
166 Объявляет — static const FString MVRSceneActorName = TEXT("MVR Scene Actor");
167 Объявляет — static const FString MVRSceneActorPath = TEXT("/Script/DMXRuntime.DMXMVRSceneActor");
169 Объявляет — const TSharedRef<IDatasmithCustomActorElement> CustomMVRSceneActorElement = FDatasmithSceneFactory::CreateCustomActor(*MVRSceneActorName);
170 Вызывает InOutScene->AddActor(CustomMVRSceneActorElement)
171 Вызывает CustomMVRSceneActorElement->SetClassOrPathName(*MVRSceneActorPath)
172 Вызывает CustomMVRSceneActorElement->SetIsAComponent(false)
173 Вызывает CustomMVRSceneActorElement->SetRotation(FQuat::Identity)
174 Вызывает CustomMVRSceneActorElement->SetScale(FVector::OneVector)
175 Вызывает CustomMVRSceneActorElement->SetTranslation(FVector::ZeroVector)
178 Объявляет — const TSoftObjectPtr<UDMXLibrary> SoftDMXLibraryObject = DMXLibrary;
179 Объявляет — const TSharedRef<IDatasmithKeyValueProperty> FixturePatchKeyValueProperty = FDatasmithSceneFactory::CreateKeyValueProperty(TEXT("DMXLibraryPath"));
180 Вызывает FixturePatchKeyValueProperty->SetValue(*SoftDMXLibraryObject.ToString())
182 Объявляет — const TSharedRef<IDatasmithMetaDataElement> CustomActorMetaDataElement = FDatasmithSceneFactory::CreateMetaData(CustomMVRSceneActorElement->GetName());
183 Вызывает CustomActorMetaDataElement->AddProperty(FixturePatchKeyValueProperty)
184 Вызывает CustomActorMetaDataElement->SetAssociatedElement(CustomMVRSceneActorElement)
186 Вызывает InOutScene->AddMetaData(CustomActorMetaDataElement)
189 Объявляет — TArray<TSharedRef<IDatasmithMetaDataElement>> MetaDataElementsToRemove;
190 Объявляет — TArray<TSharedRef<IDatasmithActorElement>> ActorElementsToRemove;
192 Объявляет — const int32 NumMetaDatas = InOutScene->GetMetaDataCount();
194 Вызывает DMXLibrary->UpdateGeneralSceneDescription()
195 Объявляет — UDMXMVRGeneralSceneDescription* GeneralSceneDescription = DMXLibrary->GetLazyGeneralSceneDescription();
196 Если (!ensureAlwaysMsgf(GeneralSceneDescription, TEXT("Trying to remove MVR scene elements from datasmith scene, but the DMX Library that was created for it does not provide a General Scene Description.")))
198   Завершает вызов без значения
201 Объявляет — TArray<UDMXMVRFixtureNode*> FixtureNodes;
202 Вызывает GeneralSceneDescription->GetFixtureNodes(FixtureNodes)
203 Перебор — for (const UDMXMVRFixtureNode* MVRFixture : FixtureNodes)
205   Цикл — for (int32 MetaDataIndex = 0; MetaDataIndex < NumMetaDatas; MetaDataIndex++)
207     Объявляет — const TSharedPtr<IDatasmithMetaDataElement> MetaDataElement = InOutScene->GetMetaData(MetaDataIndex);
210     Объявляет — static const FString Generic_MVRUUIDName = TEXT("MVR_UUID");
211     Объявляет — static const FString VW_MVRUUIDName = TEXT("VW_UUID");
213     Объявляет — const TSharedPtr<IDatasmithKeyValueProperty> DatasmithKeyValueProperty = [&MetaDataElement]() { TSharedPtr<IDatasmithKeyValueProperty> Result = MetaDataElement->GetPropertyByName(*Generic_MVRUUIDName); if (!Result.IsValid()) { Result = MetaDataElement->GetPropertyByName(*VW_MVRUUIDName); } return Result; }();
224     Если (!DatasmithKeyValueProperty.IsValid())
226       Переходит к следующей итерации — continue;
230     Объявляет — const FString MetaDataMVRUUIDString = FString(DatasmithKeyValueProperty->GetValue());
231     Объявляет — FGuid MetaDataMVRUUID;
232     Если (!FGuid::Parse(MetaDataMVRUUIDString, MetaDataMVRUUID))
234       Переходит к следующей итерации — continue;
237     Если (MetaDataMVRUUID == MVRFixture->UUID)
239       Объявляет — const TSharedPtr<IDatasmithElement> AssociatedElementToRemove = MetaDataElement->GetAssociatedElement();
241       Объявляет — const bool bValidElementType = AssociatedElementToRemove.IsValid() || AssociatedElementToRemove->IsA(EDatasmithElementType::Actor);
242       Если (!ensureAlwaysMsgf(bValidElementType, TEXT("DatasmithMVRNativeTranslator unexpected Element type when trying to remove MVR element in favor of an MVR Scene Actor.")))
244         Переходит к следующей итерации — continue;
247       Объявляет — const TSharedRef<IDatasmithActorElement> ActorElementToRemove = StaticCastSharedRef<IDatasmithActorElement>(AssociatedElementToRemove.ToSharedRef());
248       Вызывает MetaDataElementsToRemove.Add(MetaDataElement.ToSharedRef())
249       Вызывает ActorElementsToRemove.Add(ActorElementToRemove)
254 Перебор — for (const TSharedRef<IDatasmithMetaDataElement>& MetaDataElementToRemove : MetaDataElementsToRemove)
256   Вызывает InOutScene->RemoveMetaData(MetaDataElementToRemove)
258 Перебор — for (const TSharedRef<IDatasmithActorElement>& ActorElementToRemove : ActorElementsToRemove)
260   Вызывает InOutScene->RemoveActor(ActorElementToRemove, EDatasmithActorRemovalRule::RemoveChildren)
```

<a id="sym-874715"></a>

## FDatasmithMVRNativeTranslator::ReplaceMVRActorsWithMVRSceneActor::__anon15f25d9b0302

Plugins/VirtualProduction/DMX/DatasmithMVR/Source/DatasmithMVRTranslator/Private/DatasmithMVRNativeTranslator.cpp, строка 214 · function

```
FDatasmithMVRNativeTranslator::ReplaceMVRActorsWithMVRSceneActor::__anon15f25d9b0302()
```

Лямбда AST · строки 214–222

```
213 Захват лямбды — [&MetaDataElement]
215 Объявляет — TSharedPtr<IDatasmithKeyValueProperty> Result = MetaDataElement->GetPropertyByName(*Generic_MVRUUIDName);
216 Если (!Result.IsValid())
218   Записывает в Result значение MetaDataElement->GetPropertyByName(*VW_MVRUUIDName)
221 Возвращает Result
```

<a id="sym-874716"></a>

## FDatasmithMVRNativeTranslator::GetFName

Plugins/VirtualProduction/DMX/DatasmithMVR/Source/DatasmithMVRTranslator/Private/DatasmithMVRNativeTranslator.h, строка 19 · function

```
FName FDatasmithMVRNativeTranslator::GetFName() const
```

AST · строки 19–19

```
19 Возвращает "DatasmithMVRNativeTranslator"
```

<a id="sym-874717"></a>

## FDatasmithMVRNativeTranslator::LoadScene

Plugins/VirtualProduction/DMX/DatasmithMVR/Source/DatasmithMVRTranslator/Private/DatasmithMVRNativeTranslator.h, строка 20 · prototype

```
bool FDatasmithMVRNativeTranslator::LoadScene(TSharedRef<IDatasmithScene> InOutScene)
```

[Разбор связанной реализации](symbols-0875.md#sym-874708)

<a id="sym-874718"></a>

## FDatasmithMVRNativeTranslator::GetSceneImportOptions

Plugins/VirtualProduction/DMX/DatasmithMVR/Source/DatasmithMVRTranslator/Private/DatasmithMVRNativeTranslator.h, строка 21 · prototype

```
void FDatasmithMVRNativeTranslator::GetSceneImportOptions(TArray<TObjectPtr<UDatasmithOptionsBase>> & Options)
```

[Разбор связанной реализации](symbols-0875.md#sym-874711)

<a id="sym-874719"></a>

## FDatasmithMVRNativeTranslator::FindMVRFile

Plugins/VirtualProduction/DMX/DatasmithMVR/Source/DatasmithMVRTranslator/Private/DatasmithMVRNativeTranslator.h, строка 26 · prototype

```
bool FDatasmithMVRNativeTranslator::FindMVRFile(FString & OutMVRFilePathAndName) const
```

[Разбор связанной реализации](symbols-0875.md#sym-874712)

Комментарий исходника

```
Tries to find an MVR file next to or inside the datasmith folder
```

<a id="sym-874720"></a>

## FDatasmithMVRNativeTranslator::CreateDMXLibraryFromMVR

Plugins/VirtualProduction/DMX/DatasmithMVR/Source/DatasmithMVRTranslator/Private/DatasmithMVRNativeTranslator.h, строка 29 · prototype

```
UDMXLibrary * FDatasmithMVRNativeTranslator::CreateDMXLibraryFromMVR(const FString & MVRFilePathAndName) const
```

[Разбор связанной реализации](symbols-0875.md#sym-874713)

Комментарий исходника

```
Creates a DMX Library from an MVR
```

<a id="sym-874721"></a>

## FDatasmithMVRNativeTranslator::ReplaceMVRActorsWithMVRSceneActor

Plugins/VirtualProduction/DMX/DatasmithMVR/Source/DatasmithMVRTranslator/Private/DatasmithMVRNativeTranslator.h, строка 32 · prototype

```
void FDatasmithMVRNativeTranslator::ReplaceMVRActorsWithMVRSceneActor(const TSharedRef<IDatasmithScene> & InOutScene,UDMXLibrary * DMXLibrary) const
```

[Разбор связанной реализации](symbols-0875.md#sym-874714)

Комментарий исходника

```
Replaces actors in the Datasmith Scene that correspond to the MVR with the MVR Scene Actor
```

<a id="sym-874722"></a>

## FDatasmithMVRTranslatorModule::StartupModule

Plugins/VirtualProduction/DMX/DatasmithMVR/Source/DatasmithMVRTranslator/Private/DatasmithMVRTranslatorModule.cpp, строка 10 · function

```
void FDatasmithMVRTranslatorModule::StartupModule()
```

AST · строки 10–16

```
12 Вызывает FModuleManager::Get().LoadModule(TEXT("DatasmithTranslator"))
15 Вызывает SetDatasmithMVRNativeTanslatorEnabled(true)
```

<a id="sym-874723"></a>

## FDatasmithMVRTranslatorModule::ShutdownModule

Plugins/VirtualProduction/DMX/DatasmithMVR/Source/DatasmithMVRTranslator/Private/DatasmithMVRTranslatorModule.cpp, строка 18 · function

```
void FDatasmithMVRTranslatorModule::ShutdownModule()
```

AST · строки 18–21

```
20 Вызывает Datasmith::UnregisterTranslator<FDatasmithMVRNativeTranslator>()
```

<a id="sym-874724"></a>

## FDatasmithMVRTranslatorModule::SetDatasmithMVRNativeTanslatorEnabled

Plugins/VirtualProduction/DMX/DatasmithMVR/Source/DatasmithMVRTranslator/Private/DatasmithMVRTranslatorModule.cpp, строка 23 · function

```
void FDatasmithMVRTranslatorModule::SetDatasmithMVRNativeTanslatorEnabled(bool bEnabled)
```

AST · строки 23–35

```
25 Если (bEnabled)
27   Вызывает Datasmith::UnregisterTranslator<FDatasmithNativeTranslator>()
28   Вызывает Datasmith::RegisterTranslator<FDatasmithMVRNativeTranslator>()
30 Иначе
32   Вызывает Datasmith::UnregisterTranslator<FDatasmithMVRNativeTranslator>()
33   Вызывает Datasmith::RegisterTranslator<FDatasmithNativeTranslator>()
```

<a id="sym-874725"></a>

## FDatasmithMVRTranslatorModule::StartupModule

Plugins/VirtualProduction/DMX/DatasmithMVR/Source/DatasmithMVRTranslator/Private/DatasmithMVRTranslatorModule.h, строка 13 · prototype

```
void FDatasmithMVRTranslatorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0875.md#sym-874722)

Комментарий исходника

```
~ Begin IModuleInterface interface
```

<a id="sym-874726"></a>

## FDatasmithMVRTranslatorModule::ShutdownModule

Plugins/VirtualProduction/DMX/DatasmithMVR/Source/DatasmithMVRTranslator/Private/DatasmithMVRTranslatorModule.h, строка 14 · prototype

```
void FDatasmithMVRTranslatorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0875.md#sym-874723)

<a id="sym-874727"></a>

## FDatasmithMVRTranslatorModule::SetDatasmithMVRNativeTanslatorEnabled

Plugins/VirtualProduction/DMX/DatasmithMVR/Source/DatasmithMVRTranslator/Private/DatasmithMVRTranslatorModule.h, строка 18 · prototype

```
void FDatasmithMVRTranslatorModule::SetDatasmithMVRNativeTanslatorEnabled(bool bEnabled)
```

[Разбор связанной реализации](symbols-0875.md#sym-874724)

Комментарий исходника

```
~ Begin IDatasmithMVRNativeTanslator inteface
```

<a id="sym-874728"></a>

## IDatasmithMVRTranslatorModule::Get

Plugins/VirtualProduction/DMX/DatasmithMVR/Source/DatasmithMVRTranslator/Public/IDatasmithMVRTranslatorModule.h, строка 15 · function

```
IDatasmithMVRTranslatorModule & IDatasmithMVRTranslatorModule::Get()
```

Границы Ctags · строки 15–18

```
17 Возвращает FModuleManager::Get().GetModuleChecked<IDatasmithMVRTranslatorModule>("DatasmithMVRTranslator")
```

<a id="sym-874729"></a>

## IDatasmithMVRTranslatorModule::SetDatasmithMVRNativeTanslatorEnabled

Plugins/VirtualProduction/DMX/DatasmithMVR/Source/DatasmithMVRTranslator/Public/IDatasmithMVRTranslatorModule.h, строка 21 · prototype

```
void IDatasmithMVRTranslatorModule::SetDatasmithMVRNativeTanslatorEnabled(bool bEnabled)
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-874730"></a>

## FDataChartsModule::StartupModule

Plugins/VirtualProduction/DataCharts/Source/DataCharts/Private/DataCharts.cpp, строка 8 · function

```
void FDataChartsModule::StartupModule()
```

AST · строки 8–8

```
8 Пустое тело функции.
```

<a id="sym-874731"></a>

## FDataChartsModule::ShutdownModule

Plugins/VirtualProduction/DataCharts/Source/DataCharts/Private/DataCharts.cpp, строка 10 · function

```
void FDataChartsModule::ShutdownModule()
```

AST · строки 10–10

```
10 Пустое тело функции.
```

<a id="sym-874732"></a>

## FDataChartsModule::StartupModule

Plugins/VirtualProduction/DataCharts/Source/DataCharts/Private/DataCharts.h, строка 12 · prototype

```
void FDataChartsModule::StartupModule()
```

[Разбор связанной реализации](symbols-0875.md#sym-874730)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-874733"></a>

## FDataChartsModule::ShutdownModule

Plugins/VirtualProduction/DataCharts/Source/DataCharts/Private/DataCharts.h, строка 13 · prototype

```
void FDataChartsModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0875.md#sym-874731)

<a id="sym-874734"></a>

## FDataChartsEditorModule::StartupModule

Plugins/VirtualProduction/DataCharts/Source/DataChartsEditor/Private/DataChartsEditor.cpp, строка 10 · function

```
void FDataChartsEditorModule::StartupModule()
```

AST · строки 10–14

```
12 Вызывает FDataChartsStyle::Initialize()
13 Вызывает FDataChartsPlacement::RegisterPlacement()
```

<a id="sym-874735"></a>

## FDataChartsEditorModule::ShutdownModule

Plugins/VirtualProduction/DataCharts/Source/DataChartsEditor/Private/DataChartsEditor.cpp, строка 16 · function

```
void FDataChartsEditorModule::ShutdownModule()
```

AST · строки 16–20

```
18 Вызывает FDataChartsStyle::Shutdown()
19 Вызывает FDataChartsPlacement::UnregisterPlacement()
```

<a id="sym-874736"></a>

## FDataChartsEditorModule::StartupModule

Plugins/VirtualProduction/DataCharts/Source/DataChartsEditor/Private/DataChartsEditor.h, строка 12 · prototype

```
void FDataChartsEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0875.md#sym-874734)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-874737"></a>

## FDataChartsEditorModule::ShutdownModule

Plugins/VirtualProduction/DataCharts/Source/DataChartsEditor/Private/DataChartsEditor.h, строка 13 · prototype

```
void FDataChartsEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0875.md#sym-874735)

<a id="sym-874738"></a>

## FDataChartsPlacement::RegisterPlacement

Plugins/VirtualProduction/DataCharts/Source/DataChartsEditor/Private/DataChartsPlacement.cpp, строка 12 · function

```
void FDataChartsPlacement::RegisterPlacement()
```

AST · строки 12–49

```
14 Объявляет — IPlacementModeModule& PlacementModeModule = IPlacementModeModule::Get();
15 Объявляет — FName CategoryName = "DataCharts";
16 Объявляет — FPlacementCategoryInfo Info(LOCTEXT("PlacementMode_DataCharts", "Data Charts"), FSlateIcon(FDataChartsStyle::Get()->GetStyleSetName(), "Icons.VirtualProduction"), CategoryName, TEXT("PMDataCharts"),45);
19 Вызывает PlacementModeModule.RegisterPlacementCategory(Info)
21 Объявляет — TMap<const FName, UBlueprint*> MCharts;
22 Вызывает MCharts.Add(FName("DataCharts.BarIcon"), Cast<UBlueprint>(FSoftObjectPath(TEXT("/DataCharts/Blueprints/BP_BarChart.BP_BarChart")).TryLoad()) )
23 Вызывает MCharts.Add(FName("DataCharts.PieIcon"), Cast<UBlueprint>(FSoftObjectPath(TEXT("/DataCharts/Blueprints/BP_PieChart.BP_PieChart")).TryLoad()) )
24 Вызывает MCharts.Add(FName("DataCharts.LineIcon"), Cast<UBlueprint>(FSoftObjectPath(TEXT("/DataCharts/Blueprints/BP_LineChart.BP_LineChart")).TryLoad()) )
26 Цикл — for (TMap<const FName, UBlueprint*>::TConstIterator It = MCharts.CreateConstIterator(); It; ++It)
28   Объявляет — UBlueprint* ChartBP = It.Value();
29   Если (ChartBP == nullptr)
31     Переходит к следующей итерации — continue;
34   Объявляет — FString ChartName = ChartBP->GetName();
35   Вызывает ChartName.RemoveFromStart("BP_")
37   Объявляет — FPlaceableItem* BPPlacement = new FPlaceableItem( *UActorFactoryBlueprint::StaticClass(), FAssetData(ChartBP, true), It.Key(), It.Key(), TOptional<FLinearColor>(), TOptional<int32>(), FText::FromString(ChartName) );
47   Вызывает IPlacementModeModule::Get().RegisterPlaceableItem(Info.UniqueHandle, MakeShareable(BPPlacement))
```

<a id="sym-874739"></a>

## FDataChartsPlacement::UnregisterPlacement

Plugins/VirtualProduction/DataCharts/Source/DataChartsEditor/Private/DataChartsPlacement.cpp, строка 51 · function

```
void FDataChartsPlacement::UnregisterPlacement()
```

AST · строки 51–57

```
53 Если (IPlacementModeModule::IsAvailable())
55   Вызывает IPlacementModeModule::Get().UnregisterPlacementCategory(TEXT("PMDataCharts"))
```

<a id="sym-874740"></a>

## FDataChartsPlacement::RegisterPlacement

Plugins/VirtualProduction/DataCharts/Source/DataChartsEditor/Private/DataChartsPlacement.h, строка 9 · prototype

```
void FDataChartsPlacement::RegisterPlacement()
```

[Разбор связанной реализации](symbols-0875.md#sym-874738)

<a id="sym-874741"></a>

## FDataChartsPlacement::UnregisterPlacement

Plugins/VirtualProduction/DataCharts/Source/DataChartsEditor/Private/DataChartsPlacement.h, строка 10 · prototype

```
void FDataChartsPlacement::UnregisterPlacement()
```

[Разбор связанной реализации](symbols-0875.md#sym-874739)

<a id="sym-874742"></a>

## FDataChartsStyle::Initialize

Plugins/VirtualProduction/DataCharts/Source/DataChartsEditor/Private/DataChartsStyle.cpp, строка 11 · function

```
void FDataChartsStyle::Initialize()
```

AST · строки 11–35

```
13 Если (StyleSet.IsValid())
15   Завершает вызов без значения
18 Записывает в StyleSet значение MakeShared<FSlateStyleSet>(FName("DataChartsStyle"))
20 Вызывает StyleSet->SetContentRoot(FPaths::EngineContentDir() / TEXT("Editor/Slate"))
21 Вызывает StyleSet->SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
23 Объявляет — FString IconFolder = IPluginManager::Get().FindPlugin(TEXT("DataCharts"))->GetBaseDir();
24 Объявляет — FString IconPathBar = IconFolder + TEXT("/Resources/Bar.png");
25 Объявляет — FString IconPathPie = IconFolder + TEXT("/Resources/Pie.png");
26 Объявляет — FString IconPathLine = IconFolder + TEXT("/Resources/Line.png");
27 Объявляет — FString VPIcon = IconFolder + TEXT("/Resources/VirtualProduction.svg");
28 Вызывает StyleSet->Set("DataCharts.BarIcon", new FSlateImageBrush(IconPathBar, FVector2D(40.0f, 40.0f)))
29 Вызывает StyleSet->Set("DataCharts.PieIcon", new FSlateImageBrush(IconPathPie, FVector2D(40.0f, 40.0f)))
30 Вызывает StyleSet->Set("DataCharts.LineIcon", new FSlateImageBrush(IconPathLine, FVector2D(40.0f, 40.0f)))
31 Вызывает StyleSet->Set("Icons.VirtualProduction", new FSlateVectorImageBrush(VPIcon, FVector2D(16.f, 16.f)))
34 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*StyleSet.Get())
```

<a id="sym-874743"></a>

## FDataChartsStyle::Shutdown

Plugins/VirtualProduction/DataCharts/Source/DataChartsEditor/Private/DataChartsStyle.cpp, строка 37 · function

```
void FDataChartsStyle::Shutdown()
```

AST · строки 37–45

```
39 Если (StyleSet.IsValid())
41   Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*StyleSet.Get())
42   Вызывает ensure(StyleSet.IsUnique())
43   Вызывает StyleSet.Reset()
```

<a id="sym-874744"></a>

## FDataChartsStyle::Initialize

Plugins/VirtualProduction/DataCharts/Source/DataChartsEditor/Private/DataChartsStyle.h, строка 12 · prototype

```
void FDataChartsStyle::Initialize()
```

[Разбор связанной реализации](symbols-0875.md#sym-874742)

<a id="sym-874745"></a>

## FDataChartsStyle::Shutdown

Plugins/VirtualProduction/DataCharts/Source/DataChartsEditor/Private/DataChartsStyle.h, строка 13 · prototype

```
void FDataChartsStyle::Shutdown()
```

[Разбор связанной реализации](symbols-0875.md#sym-874743)

<a id="sym-874746"></a>

## FDataChartsStyle::Get

Plugins/VirtualProduction/DataCharts/Source/DataChartsEditor/Private/DataChartsStyle.h, строка 14 · function

```
TSharedPtr<ISlateStyle> FDataChartsStyle::Get()
```

AST · строки 14–14

```
14 Возвращает StyleSet
```

<a id="sym-874747"></a>

## FDataLinkExecutor::Create

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/DataLinkExecutor.cpp, строка 23 · function

```
TSharedPtr<FDataLinkExecutor> FDataLinkExecutor::Create(FDataLinkExecutorArguments && InArgs)
```

AST · строки 23–45

```
25 Объявляет — TSharedRef<FDataLinkExecutor> Executor = MakeShared<FDataLinkExecutor>(FPrivateToken());
27 Ветка препроцессора — #if WITH_DATALINK_CONTEXT
28   Записывает в Executor->ContextName значение MoveTemp(InArgs.ContextName)
30 Записывает в Executor->ContextObject значение MoveTemp(InArgs.ContextObject)
31 Записывает в Executor->Instance значение MoveTemp(InArgs.Instance)
32 Записывает в Executor->Sink значение MoveTemp(InArgs.Sink)
33 Записывает в Executor->OutputProcessors значение MoveTemp(InArgs.OutputProcessors)
34 Записывает в Executor->OnOutputData значение MoveTemp(InArgs.OnOutputData)
35 Записывает в Executor->OnExecutionFinished значение MoveTemp(InArgs.OnExecutionFinished)
38 Вызывает Executor->OutputProcessors.RemoveAll( [](UDataLinkProcessor* InProcessor) { return !InProcessor; })
44 Возвращает Executor
```

<a id="sym-874748"></a>

## FDataLinkExecutor::Create::__anona004f6330102

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/DataLinkExecutor.cpp, строка 40 · function

```
FDataLinkExecutor::Create::__anona004f6330102(UDataLinkProcessor* InProcessor)
```

Лямбда AST · строки 40–42

```
39 Захват лямбды — []
41 Возвращает !InProcessor
```

<a id="sym-874749"></a>

## FDataLinkExecutor::FDataLinkExecutor

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/DataLinkExecutor.cpp, строка 47 · function

```
FDataLinkExecutor::FDataLinkExecutor(FPrivateToken)
```

AST · строки 47–50

```
48 Инициализирует — : ExecutorId(FGuid::NewGuid())
49 Пустое тело функции.
```

<a id="sym-874750"></a>

## FDataLinkExecutor::~FDataLinkExecutor

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/DataLinkExecutor.cpp, строка 52 · function

```
FDataLinkExecutor::~FDataLinkExecutor()
```

AST · строки 52–59

```
54 Если (bRunning && UObjectInitialized())
56   Записывает в bRunning значение false
57   Вызывает StopInternal()
```

<a id="sym-874751"></a>

## FDataLinkExecutor::GetExecutorId

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/DataLinkExecutor.cpp, строка 61 · function

```
const FGuid & FDataLinkExecutor::GetExecutorId() const
```

Границы Ctags · строки 61–64

```
63 Возвращает ExecutorId
```

<a id="sym-874752"></a>

## FDataLinkExecutor::GetContextName

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/DataLinkExecutor.cpp, строка 66 · function

```
FStringView FDataLinkExecutor::GetContextName() const
```

AST · строки 66–73

```
68 Ветка препроцессора — #if WITH_DATALINK_CONTEXT
69   Возвращает ContextName
70   Ветка препроцессора — #else
71     Возвращает FStringView()
```

<a id="sym-874753"></a>

## FDataLinkExecutor::GetContextObject

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/DataLinkExecutor.cpp, строка 75 · function

```
UObject * FDataLinkExecutor::GetContextObject() const
```

AST · строки 75–78

```
77 Возвращает ContextObject
```

<a id="sym-874754"></a>

## FDataLinkExecutor::GetReferencerName

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/DataLinkExecutor.cpp, строка 80 · function

```
FString FDataLinkExecutor::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FDataLinkExecutor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–83

```
82 Возвращает TEXT("FDataLinkExecutor")
```

<a id="sym-874755"></a>

## FDataLinkExecutor::AddReferencedObjects

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/DataLinkExecutor.cpp, строка 85 · function

```
void FDataLinkExecutor::AddReferencedObjects(FReferenceCollector & InCollector)
```

AST · строки 85–101

```
87 Вызывает InCollector.AddReferencedObject(ContextObject)
88 Вызывает InCollector.AddPropertyReferencesWithStructARO(FDataLinkInstance::StaticStruct(), &Instance)
90 Если (Sink.IsValid())
92   Вызывает Sink->AddStructReferencedObjects(InCollector)
95 Перебор — for (TPair<TObjectPtr<const UDataLinkNode>, FDataLinkNodeInstance>& Pair : NodeInstanceMap)
97   Вызывает Pair.Value.AddReferencedObjects(InCollector)
100 Вызывает InCollector.AddReferencedObjects(OutputProcessors)
```

<a id="sym-874756"></a>

## FDataLinkExecutor::Run

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/DataLinkExecutor.cpp, строка 103 · function

```
void FDataLinkExecutor::Run()
```

AST · строки 103–135

```
105 Если (bRunning)
107   Завершает вызов без значения
109 Записывает в bRunning значение true
111 Если (!ValidateRun())
113   Вызывает BroadcastFailure()
114   Завершает вызов без значения
118 Если (!Sink.IsValid())
120   Записывает в Sink значение MakeShared<FDataLinkSink>()
124 Объявляет — TSharedRef<FDataLinkExecutor> This = SharedThis(this);
126 Перебор — for (UDataLinkProcessor* OutputProcessor : OutputProcessors)
128   Вызывает OutputProcessor->Initialize(*this)
131 Если (!ExecuteEntryNodes())
133   Вызывает BroadcastFailure()
```

<a id="sym-874757"></a>

## FDataLinkExecutor::Stop

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/DataLinkExecutor.cpp, строка 137 · function

```
void FDataLinkExecutor::Stop(EDataLinkExecutionResult InExecutionResult)
```

AST · строки 137–157

```
139 Если (!bRunning)
141   Завершает вызов без значения
143 Записывает в bRunning значение false
145 Вызывает StopInternal()
149 Объявляет — const TSharedRef<FDataLinkExecutor> This = SharedThis(this);
151 Перебор — for (UDataLinkProcessor* OutputProcessor : OutputProcessors)
153   Вызывает OutputProcessor->Finalize(*this, InExecutionResult)
156 Вызывает OnExecutionFinished.ExecuteIfBound(*this, InExecutionResult)
```

<a id="sym-874758"></a>

## FDataLinkExecutor::GetNodeInstance

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/DataLinkExecutor.cpp, строка 159 · function

```
const FDataLinkNodeInstance & FDataLinkExecutor::GetNodeInstance(const UDataLinkNode * InNode) const
```

Возвращает результат NodeInstanceMap.FindChecked с аргументами InNode. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 159–162

```
161 Возвращает NodeInstanceMap.FindChecked(InNode)
```

<a id="sym-874759"></a>

## FDataLinkExecutor::GetNodeInstanceMutable

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/DataLinkExecutor.cpp, строка 164 · function

```
FDataLinkNodeInstance & FDataLinkExecutor::GetNodeInstanceMutable(const UDataLinkNode * InNode)
```

Возвращает результат NodeInstanceMap.FindChecked с аргументами InNode. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 164–167

```
166 Возвращает NodeInstanceMap.FindChecked(InNode)
```

<a id="sym-874760"></a>

## FDataLinkExecutor::FindNodeInstanceMutable

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/DataLinkExecutor.cpp, строка 169 · function

```
FDataLinkNodeInstance * FDataLinkExecutor::FindNodeInstanceMutable(const UDataLinkNode * InNode)
```

Возвращает результат NodeInstanceMap.Find с аргументами InNode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 169–172

```
171 Возвращает NodeInstanceMap.Find(InNode)
```

<a id="sym-874761"></a>

## FDataLinkExecutor::Next

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/DataLinkExecutor.cpp, строка 174 · function

```
void FDataLinkExecutor::Next(const UDataLinkNode * InNode)
```

AST · строки 174–223

```
176 Если (!ValidateNodeExecutionStatus(InNode))
178   Вызывает BroadcastFailure()
179   Завершает вызов без значения
182 Объявляет — TConstArrayView<FDataLinkPin> OutputPins = InNode->GetOutputPins();
184 Объявляет — TArray<FDataLinkPinReference, TInlineAllocator<1>> InputPinsToExecute;
185 Вызывает InputPinsToExecute.Reserve(OutputPins.Num())
187 Объявляет — TArray<FConstStructView, TInlineAllocator<1>> InputDataViews;
188 Вызывает InputDataViews.Reserve(OutputPins.Num())
190 Объявляет — const FDataLinkOutputDataViewer& OutputDataViewer = GetNodeInstance(InNode).GetOutputDataViewer();
192 Перебор — for (const FDataLinkPin& OutputPin : OutputPins)
194   Если (const FDataLinkPin* InputPin = OutputPin.GetLinkedInputPin())
197     Вызывает check(OutputPin.LinkedNode)
198     Вызывает InputPinsToExecute.Emplace(OutputPin.LinkedNode, InputPin)
199     Вызывает InputDataViews.Emplace(OutputDataViewer.Find(OutputPin.Name))
204 Если (InputPinsToExecute.IsEmpty())
207   Если (!ensureAlways(Instance.DataLinkGraph && Instance.DataLinkGraph->GetOutputNode() == InNode))
209     Вызывает UE_LOGF(LogDataLink, Error, "[%ls] Node ('%ls') has no node to go to and it's not an output node!", GetContextName().GetData(), *InNode->GetName())
210     Вызывает BroadcastFailure()
211     Завершает вызов без значения
214   Объявляет — FStructView ResultDataView = OutputDataViewer.Find(Instance.DataLinkGraph->GetOutputPinName());
215   Вызывает BroadcastOutputData(ResultDataView)
216   Завершает вызов без значения
219 Если (!ExecuteInputPins(InputPinsToExecute, InputDataViews))
221   Вызывает BroadcastFailure()
```

<a id="sym-874762"></a>

## FDataLinkExecutor::NextPersist

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/DataLinkExecutor.cpp, строка 225 · function

```
void FDataLinkExecutor::NextPersist(const UDataLinkNode * InNode)
```

AST · строки 225–229

```
227 Записывает в bPersistExecution значение true
228 Вызывает Next(InNode)
```

<a id="sym-874763"></a>

## FDataLinkExecutor::Fail

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/DataLinkExecutor.cpp, строка 231 · function

```
void FDataLinkExecutor::Fail(const UDataLinkNode * InNode)
```

AST · строки 231–237

```
233 Вызывает ValidateNodeExecutionStatus(InNode)
235 Вызывает UE_LOGF(LogDataLink, Log, "[%ls] Node ('%ls') has failed to execute. Data Link execution finished.", GetContextName().GetData(), *InNode->GetName())
236 Вызывает BroadcastFailure()
```

<a id="sym-874764"></a>

## FDataLinkExecutor::ValidateRun

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/DataLinkExecutor.cpp, строка 239 · function

```
bool FDataLinkExecutor::ValidateRun()
```

AST · строки 239–291

```
241 Если (!Instance.DataLinkGraph)
243   Вызывает UE_LOGF(LogDataLink, Error, "[%.*ls] Invalid Data Link specified!" , GetContextName().Len() , GetContextName().GetData())
246   Возвращает false
249 Если (!ValidateGraphOutputNode())
251   Возвращает false
254 Объявляет — const int32 InputPinCount = Instance.DataLinkGraph->GetInputPinCount();
256 Если (Instance.InputData.Num() != InputPinCount)
258   Вызывает UE_LOGF(LogDataLink, Error, "[%.*ls] DataLink Graph '%ls' requires %d inputs but %d were provided" , GetContextName().Len() , GetContextName().GetData() , *Instance.DataLinkGraph->GetName() , InputPinCount , Instance.InputData.Num())
264   Возвращает false
267 Объявляет — int32 PinIndex = 0;
270 Объявляет — const bool bResult = Instance.DataLinkGraph->ForEachInputPin( [&PinIndex, this](FDataLinkPinReference InPinReference)->bool { const int32 CurrentPinIndex = PinIndex++; if (InPinReference.Pin->Struct && InPinReference.Pin->Struct != Instance.InputData[CurrentPinIndex].Data.GetScriptStruct()) { UE_LOGF(LogDataLink, Error, "[%.*ls] Input pin (%ls': input struct '%ls', owner '%ls') is not compatible with input data view '%ls'" , GetContextName().Len() , GetContextName().GetData() , *InPinReference.Pin->Name.ToString() , *InPinReference.Pin->Struct->GetName() , *InPinReference.OwningNode->GetName() , *GetNameSafe(Instance.InputData[CurrentPinIndex].Data.GetScriptStruct())); return false; } return true; });
290 Возвращает bResult
```

<a id="sym-874765"></a>

## FDataLinkExecutor::ValidateRun::__anona004f6330202

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/DataLinkExecutor.cpp, строка 272 · function

```
bool FDataLinkExecutor::ValidateRun::__anona004f6330202(FDataLinkPinReference InPinReference)
```

Лямбда AST · строки 272–288

```
271 Захват лямбды — [&PinIndex, this]
273 Объявляет — const int32 CurrentPinIndex = PinIndex++;
275 Если (InPinReference.Pin->Struct && InPinReference.Pin->Struct != Instance.InputData[CurrentPinIndex].Data.GetScriptStruct())
277   Вызывает UE_LOGF(LogDataLink, Error, "[%.*ls] Input pin (%ls': input struct '%ls', owner '%ls') is not compatible with input data view '%ls'" , GetContextName().Len() , GetContextName().GetData() , *InPinReference.Pin->Name.ToString() , *InPinReference.Pin->Struct->GetName() , *InPinReference.OwningNode->GetName() , *GetNameSafe(Instance.InputData[CurrentPinIndex].Data.GetScriptStruct()))
284   Возвращает false
287 Возвращает true
```

<a id="sym-874766"></a>

## FDataLinkExecutor::ValidateGraphOutputNode

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/DataLinkExecutor.cpp, строка 293 · function

```
bool FDataLinkExecutor::ValidateGraphOutputNode()
```

AST · строки 293–348

```
295 Объявляет — using namespace UE::DataLink;
298 Вызывает check(Instance.DataLinkGraph)
300 Объявляет — const UDataLinkNode* OutputNode = Instance.DataLinkGraph->GetOutputNode();
301 Если (!OutputNode)
303   Вызывает UE_LOGF(LogDataLink, Error, "[%.*ls] Invalid Data Link output node! Graph: %ls" , GetContextName().Len() , GetContextName().GetData() , *Instance.DataLinkGraph->GetName())
307   Возвращает false
312 Объявляет — const FName OutputPinName = Instance.DataLinkGraph->GetOutputPinName();
313 Если (!OutputNode->GetOutputPins().Contains(OutputPinName))
316   Если (UE::DataLink::OnRequestCompilation.IsBound())
318     Вызывает UE_LOGF(LogDataLink, Warning, "[%.*ls] Output pin name '%ls' was not found as a valid pin name in output node '%ls' in Data Link Graph '%ls'. Recompiling graph..." , GetContextName().Len() , GetContextName().GetData() , *OutputPinName.ToString() , *OutputNode->GetName() , *Instance.DataLinkGraph->GetName())
325     Объявляет — const EGraphCompileStatus Result = UE::DataLink::OnRequestCompilation.Execute(Instance.DataLinkGraph);
326     Если (Result != EGraphCompileStatus::UpToDate)
328       Вызывает UE_LOGF(LogDataLink, Error, "[%.*ls] Graph '%ls' failed to compile. Recompile graph manually." , GetContextName().Len() , GetContextName().GetData() , *Instance.DataLinkGraph->GetName())
332       Возвращает false
335   Иначе
337     Вызывает UE_LOGF(LogDataLink, Error, "[%.*ls] Output pin name '%ls' was not found as a valid pin name in output node '%ls' in Data Link Graph '%ls'. Recompile Graph manually." , GetContextName().Len() , GetContextName().GetData() , *OutputPinName.ToString() , *OutputNode->GetName() , *Instance.DataLinkGraph->GetName())
343     Возвращает false
347 Возвращает true
```

<a id="sym-874767"></a>

## FDataLinkExecutor::ValidateInputPins

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/DataLinkExecutor.cpp, строка 350 · function

```
bool FDataLinkExecutor::ValidateInputPins(TConstArrayView<FDataLinkPinReference> InInputPins,TConstArrayView<FConstStructView> InInputDataViews) const
```

AST · строки 350–379

```
352 Если (!ensureAlways(InInputPins.Num() == InInputDataViews.Num()))
354   Вызывает UE_LOGF(LogDataLink, Error, "[%ls] Input Pin count %d does not match Input Data View %d" , GetContextName().GetData() , InInputPins.Num() , InInputDataViews.Num())
358   Возвращает false
361 Цикл — for (int32 InputIndex = 0; InputIndex < InInputPins.Num(); ++InputIndex)
363   Объявляет — const FDataLinkPin* InputPin = InInputPins[InputIndex].Pin;
364   Вызывает check(InputPin)
366   Объявляет — const FConstStructView& InputData = InInputDataViews[InputIndex];
367   Если (InputPin->Struct && InputPin->Struct != InputData.GetScriptStruct())
369     Вызывает UE_LOGF(LogDataLink, Error, "[%ls] Input Data struct '%ls' does not match expected input pin '%ls' of type '%ls'" , GetContextName().GetData() , *GetNameSafe(InputData.GetScriptStruct()) , *InputPin->Name.ToString() , *InputPin->Struct->GetName())
374     Возвращает false
378 Возвращает true
```

<a id="sym-874768"></a>

## FDataLinkExecutor::ExecuteEntryNodes

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/DataLinkExecutor.cpp, строка 381 · function

```
bool FDataLinkExecutor::ExecuteEntryNodes()
```

AST · строки 381–409

```
383 Объявляет — const TArray<FDataLinkPinReference> InputPinsToExecute = Instance.DataLinkGraph->GetInputPins();
385 Объявляет — uint16 NodesExecuted = 0;
386 Если (!ExecuteInputPins(InputPinsToExecute, Instance.GetInputDataViews(), &NodesExecuted))
388   Возвращает false
392 Перебор — for (const UDataLinkNode* InputNode : Instance.DataLinkGraph->GetInputNodes())
394   Если (InputNode->GetInputPins().IsEmpty())
397     Вызывает FindOrAddNodeInstance(InputNode)
399     Если (!ExecuteNode(*InputNode))
401       Возвращает false
404     Операция — ++NodesExecuted
408 Возвращает NodesExecuted > 0
```

<a id="sym-874769"></a>

## FDataLinkExecutor::ExecuteInputPins

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/DataLinkExecutor.cpp, строка 411 · function

```
bool FDataLinkExecutor::ExecuteInputPins(TConstArrayView<FDataLinkPinReference> InInputPins,TConstArrayView<FConstStructView> InInputDataViews,uint16 * OutNodesExecuted)
```

AST · строки 411–496

```
413 Если (!ValidateInputPins(InInputPins, InInputDataViews))
415   Возвращает false
419 Операция — struct FPinData { const FDataLinkPin* Pin; FConstStructView DataView; }
426 Операция — struct FNodeData { bool operator==(const UDataLinkNode* InNode) const { return InNode == Node; } const UDataLinkNode* Node = nullptr; TArray<FPinData> PinData; }
436 Объявляет — TArray<FNodeData> NodeData;
439 Цикл — for (int32 Index = 0; Index < InInputPins.Num(); ++Index)
441   Объявляет — const FDataLinkPinReference& InputPinReference = InInputPins[Index];
442   Вызывает check(InputPinReference.Pin)
444   Объявляет — FNodeData* NodeDataEntry = NodeData.FindByKey(InputPinReference.OwningNode);
445   Если (!NodeDataEntry)
447     Записывает в NodeDataEntry значение &NodeData.AddDefaulted_GetRef()
448     Записывает в NodeDataEntry->Node значение InputPinReference.OwningNode
451   Объявляет — FPinData& PinDataEntry = NodeDataEntry->PinData.AddDefaulted_GetRef();
452   Записывает в PinDataEntry.Pin значение InputPinReference.Pin
453   Записывает в PinDataEntry.DataView значение InInputDataViews[Index]
459 Перебор — for (const FNodeData& NodeDataEntry : NodeData)
461   Объявляет — FDataLinkInputDataViewer& InputDataViewer = FindOrAddNodeInstance(NodeDataEntry.Node).InputDataViewer;
464   Перебор — for (const FPinData& PinData : NodeDataEntry.PinData)
466     Вызывает InputDataViewer.SetEntryData(*PinData.Pin, PinData.DataView)
470 Объявляет — uint16 NodesExecuted = 0;
473 Перебор — for (const FNodeData& NodeInfo : NodeData)
475   Объявляет — FDataLinkNodeInstance& NodeInstance = GetNodeInstanceMutable(NodeInfo.Node);
478   Если (NodeInstance.InputDataViewer.HasInvalidDataEntry())
480     Переходит к следующей итерации — continue;
483   Если (!ExecuteNode(*NodeInfo.Node))
485     Возвращает false
488   Операция — ++NodesExecuted
491 Если (OutNodesExecuted)
493   Записывает в *OutNodesExecuted значение NodesExecuted
495 Возвращает true
```

<a id="sym-874770"></a>

## FDataLinkExecutor::ExecuteInputPins::FNodeData::operator ==

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/DataLinkExecutor.cpp, строка 428 · function

```
bool FDataLinkExecutor::ExecuteInputPins::FNodeData::operator ==(const UDataLinkNode * InNode) const
```

Результат определяет оператор == для левого операнда InNode и правого операнда Node.

AST · строки 428–431

```
430 Возвращает InNode == Node
```

<a id="sym-874771"></a>

## FDataLinkExecutor::ExecuteNode

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/DataLinkExecutor.cpp, строка 498 · function

```
bool FDataLinkExecutor::ExecuteNode(const UDataLinkNode & InNode)
```

AST · строки 498–504

```
500 Объявляет — FDataLinkNodeInstance& NodeInstance = GetNodeInstanceMutable(&InNode);
501 Записывает в NodeInstance.Status значение EDataLinkNodeStatus::Executing
502 Вызывает InNode.Execute(*this)
503 Возвращает true
```

<a id="sym-874772"></a>

## FDataLinkExecutor::StopInternal

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/DataLinkExecutor.cpp, строка 506 · function

```
void FDataLinkExecutor::StopInternal()
```

AST · строки 506–519

```
509 Перебор — for (const TPair<TObjectPtr<const UDataLinkNode>, FDataLinkNodeInstance>& Pair : NodeInstanceMap)
511   Если (Pair.Key && Pair.Value.Status == EDataLinkNodeStatus::Executing)
513     Вызывает Pair.Key->Stop(*this)
517 Вызывает NodeInstanceMap.Reset()
518 Вызывает Sink.Reset()
```

<a id="sym-874773"></a>

## FDataLinkExecutor::FindOrAddNodeInstance

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/DataLinkExecutor.cpp, строка 521 · function

```
FDataLinkNodeInstance & FDataLinkExecutor::FindOrAddNodeInstance(const UDataLinkNode * InNode)
```

Границы Ctags · строки 521–530

```
523 Вызывает check(InNode)
524 Объявляет — FDataLinkNodeInstance* NodeInstance = NodeInstanceMap.Find(InNode);
525 Если (!NodeInstance)
527   Записывает в NodeInstance значение &NodeInstanceMap.Add(InNode, FDataLinkNodeInstance(*InNode))
529 Возвращает *NodeInstance
```

<a id="sym-874774"></a>

## FDataLinkExecutor::ValidateNodeExecutionStatus

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/DataLinkExecutor.cpp, строка 532 · function

```
bool FDataLinkExecutor::ValidateNodeExecutionStatus(const UDataLinkNode * InNode)
```

AST · строки 532–562

```
534 Объявляет — FDataLinkNodeInstance* const NodeInstance = FindNodeInstanceMutable(InNode);
535 Если (!ensureAlwaysMsgf(NodeInstance, TEXT("[%.*s] Invalid Node Status. No node instance data found!"), GetContextName().Len(), GetContextName().GetData()))
537   Возвращает false
540 Объявляет — const bool bWasExecuting = NodeInstance->Status == EDataLinkNodeStatus::Executing;
541 Если (!ensureAlwaysMsgf(bWasExecuting, TEXT("[%.*s] Invalid Node Status. Node was not executing!"), GetContextName().Len(), GetContextName().GetData()))
543   Возвращает false
546 Ветка препроцессора — #if !NO_LOGGING
547   Если (UE::DataLink::Private::CVarDataLinkDebugNodeData.GetValueOnGameThread())
549     Вызывает UE_LOGF(LogDataLink, Log, "[%.*ls] Node %ls Finished Execution." "\n-------------------------------------------------------------" "\nINPUT PINS:\n%ls" "\n-------------------------------------------------------------" "\nOUTPUT PINS:\n%ls" "\n-------------------------------------------------------------" , GetContextName().Len(), GetContextName().GetData() , *InNode->GetName() , *NodeInstance->GetInputDataViewer().ToDebugString() , *NodeInstance->GetOutputDataViewer().ToDebugString())
561 Возвращает true
```

<a id="sym-874775"></a>

## FDataLinkExecutor::BroadcastFailure

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/DataLinkExecutor.cpp, строка 564 · function

```
void FDataLinkExecutor::BroadcastFailure()
```

AST · строки 564–568

```
566 Вызывает BroadcastOutputData(FConstStructView())
567 Вызывает Stop(EDataLinkExecutionResult::Failed)
```

<a id="sym-874776"></a>

## FDataLinkExecutor::BroadcastOutputData

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/DataLinkExecutor.cpp, строка 570 · function

```
void FDataLinkExecutor::BroadcastOutputData(FConstStructView InOutputData)
```

AST · строки 570–592

```
573 Если (!bRunning)
575   Завершает вызов без значения
578 Перебор — for (UDataLinkProcessor* OutputProcessor : OutputProcessors)
580   Вызывает OutputProcessor->ProcessOutput(*this, InOutputData)
583 Вызывает OnOutputData.ExecuteIfBound(*this, InOutputData)
585 Если (!bPersistExecution)
587   Вызывает Stop(EDataLinkExecutionResult::Succeeded)
591 Записывает в bPersistExecution значение false
```

<a id="sym-874777"></a>

## FDataLinkExecutorArguments::FDataLinkExecutorArguments

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/DataLinkExecutorArguments.cpp, строка 6 · function

```
FDataLinkExecutorArguments::FDataLinkExecutorArguments(const FDataLinkInstance & InInstance)
```

AST · строки 6–9

```
7 Инициализирует — : Instance(InInstance)
8 Пустое тело функции.
```

<a id="sym-874778"></a>

## FDataLinkExecutorArguments::FDataLinkExecutorArguments

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/DataLinkExecutorArguments.cpp, строка 11 · function

```
FDataLinkExecutorArguments::FDataLinkExecutorArguments(FDataLinkInstance && InInstance)
```

AST · строки 11–14

```
12 Инициализирует — : Instance(MoveTemp(InInstance))
13 Пустое тело функции.
```

<a id="sym-874779"></a>

## FDataLinkExecutorArguments::SetContextName

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/DataLinkExecutorArguments.cpp, строка 17 · function

```
FDataLinkExecutorArguments && FDataLinkExecutorArguments::SetContextName(const FString & InContextName)
```

Границы Ctags · строки 17–21

```
19 Записывает в ContextName значение InContextName
20 Возвращает MoveTemp(*this)
```

<a id="sym-874780"></a>

## FDataLinkExecutorArguments::SetContextName

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/DataLinkExecutorArguments.cpp, строка 23 · function

```
FDataLinkExecutorArguments && FDataLinkExecutorArguments::SetContextName(FString && InContextName)
```

Границы Ctags · строки 23–27

```
25 Записывает в ContextName значение MoveTemp(InContextName)
26 Возвращает MoveTemp(*this)
```

<a id="sym-874781"></a>

## FDataLinkExecutorArguments::SetContextObject

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/DataLinkExecutorArguments.cpp, строка 30 · function

```
FDataLinkExecutorArguments && FDataLinkExecutorArguments::SetContextObject(UObject * InContextObject)
```

Границы Ctags · строки 30–34

```
32 Записывает в ContextObject значение InContextObject
33 Возвращает MoveTemp(*this)
```

<a id="sym-874782"></a>

## FDataLinkExecutorArguments::SetSink

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/DataLinkExecutorArguments.cpp, строка 36 · function

```
FDataLinkExecutorArguments && FDataLinkExecutorArguments::SetSink(const TSharedPtr<FDataLinkSink> & InSink)
```

Границы Ctags · строки 36–40

```
38 Записывает в Sink значение InSink
39 Возвращает MoveTemp(*this)
```

<a id="sym-874783"></a>

## FDataLinkExecutorArguments::SetOutputProcessors

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/DataLinkExecutorArguments.cpp, строка 42 · function

```
FDataLinkExecutorArguments && FDataLinkExecutorArguments::SetOutputProcessors(TConstArrayView<UDataLinkProcessor * > InOutputProcessors)
```

Границы Ctags · строки 42–46

```
44 Записывает в OutputProcessors значение InOutputProcessors
45 Возвращает MoveTemp(*this)
```

<a id="sym-874784"></a>

## FDataLinkExecutorArguments::SetOnOutputData

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/DataLinkExecutorArguments.cpp, строка 48 · function

```
FDataLinkExecutorArguments && FDataLinkExecutorArguments::SetOnOutputData(FOnDataLinkOutputData && InDelegate)
```

Границы Ctags · строки 48–52

```
50 Записывает в OnOutputData значение MoveTemp(InDelegate)
51 Возвращает MoveTemp(*this)
```

<a id="sym-874785"></a>

## FDataLinkExecutorArguments::SetOnFinished

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/DataLinkExecutorArguments.cpp, строка 54 · function

```
FDataLinkExecutorArguments && FDataLinkExecutorArguments::SetOnFinished(FOnDataLinkExecutionFinished && InDelegate)
```

Границы Ctags · строки 54–58

```
56 Записывает в OnExecutionFinished значение MoveTemp(InDelegate)
57 Возвращает MoveTemp(*this)
```

<a id="sym-874786"></a>

## UDataLinkExecutorObject::IsRunning

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/DataLinkExecutorObject.cpp, строка 8 · function

```
bool UDataLinkExecutorObject::IsRunning() const
```

AST · строки 8–11

```
10 Возвращает Executor.IsValid() && Executor->IsRunning()
```

<a id="sym-874787"></a>

## UDataLinkExecutorObject::Run

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/DataLinkExecutorObject.cpp, строка 13 · function

```
void UDataLinkExecutorObject::Run()
```

AST с фрагментами · строки 13–27

```
15 Вызывает Stop()
17 Записывает в Executor значение FDataLinkExecutor::Create(FDataLinkExecutorArguments(DataLinkInstance) #if WITH_DATALINK_CONTEXT .SetContextName(ContextName) #endif .SetContextObject(GetOuter()) .SetSink(UE::DataLink::TryGetSink(SinkProvider)) .SetOnOutputData(FOnDataLinkOutputData::CreateUObject(this, &UDataLinkExecutorObject::NotifyOutputDataReceived)) .SetOnFinished(FOnDataLinkExecutionFinished::CreateUObject(this, &UDataLinkExecutorObject::NotifyExecutionFinished)))
26 Вызывает Executor->Run()
```

<a id="sym-874788"></a>

## UDataLinkExecutorObject::Stop

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/DataLinkExecutorObject.cpp, строка 29 · function

```
void UDataLinkExecutorObject::Stop()
```

AST · строки 29–36

```
31 Если (Executor.IsValid())
33   Вызывает Executor->Stop()
34   Вызывает Executor.Reset()
```

<a id="sym-874789"></a>

## UDataLinkExecutorObject::NotifyOutputDataReceived

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/DataLinkExecutorObject.cpp, строка 38 · function

```
void UDataLinkExecutorObject::NotifyOutputDataReceived(const FDataLinkExecutor & InExecutor,FConstStructView InOutputDataView)
```

AST · строки 38–41

```
40 Вызывает OnOutputData.Broadcast(FInstancedStruct(InOutputDataView))
```

<a id="sym-874790"></a>

## UDataLinkExecutorObject::NotifyExecutionFinished

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/DataLinkExecutorObject.cpp, строка 43 · function

```
void UDataLinkExecutorObject::NotifyExecutionFinished(const FDataLinkExecutor & InExecutor,EDataLinkExecutionResult InExecutionResult)
```

Передаёт управление OnExecutionFinished.Broadcast с аргументами InExecutionResult. Сам вызов записан как отдельная инструкция.

AST · строки 43–46

```
45 Вызывает OnExecutionFinished.Broadcast(InExecutionResult)
```

<a id="sym-874791"></a>

## UDataLinkGraph::GetInputPinCount

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/DataLinkGraph.cpp, строка 12 · function

```
int32 UDataLinkGraph::GetInputPinCount() const
```

AST · строки 12–23

```
14 Объявляет — int32 InputPinCount = 0;
16 Вызывает ForEachInputPin([&InputPinCount](FDataLinkPinReference) { ++InputPinCount; return true; })
22 Возвращает InputPinCount
```

<a id="sym-874792"></a>

## UDataLinkGraph::GetInputPinCount::__anon17d51df60102

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/DataLinkGraph.cpp, строка 17 · function

```
UDataLinkGraph::GetInputPinCount::__anon17d51df60102(FDataLinkPinReference)
```

Лямбда AST · строки 17–20

```
16 Захват лямбды — [&InputPinCount]
18 Операция — ++InputPinCount
19 Возвращает true
```

<a id="sym-874793"></a>

## UDataLinkGraph::GetInputPins

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/DataLinkGraph.cpp, строка 25 · function

```
TArray<FDataLinkPinReference> UDataLinkGraph::GetInputPins() const
```

AST · строки 25–38

```
27 Объявляет — TArray<FDataLinkPinReference> InputPins;
28 Вызывает InputPins.Reserve(GetInputPinCount())
30 Вызывает ForEachInputPin( [&InputPins](FDataLinkPinReference InPinReference) { InputPins.Add(MoveTemp(InPinReference)); return true; })
37 Возвращает InputPins
```

<a id="sym-874794"></a>

## UDataLinkGraph::GetInputPins::__anon17d51df60202

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/DataLinkGraph.cpp, строка 32 · function

```
UDataLinkGraph::GetInputPins::__anon17d51df60202(FDataLinkPinReference InPinReference)
```

Лямбда AST · строки 32–35

```
31 Захват лямбды — [&InputPins]
33 Вызывает InputPins.Add(MoveTemp(InPinReference))
34 Возвращает true
```

<a id="sym-874795"></a>

## UDataLinkGraph::ForEachInputPin

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/DataLinkGraph.cpp, строка 40 · function

```
bool UDataLinkGraph::ForEachInputPin(TFunctionRef<bool (FDataLinkPinReference)> InFunction) const
```

AST · строки 40–56

```
42 Перебор — for (const UDataLinkNode* InputNode : InputNodes)
44   Если (InputNode)
46     Перебор — for (const FDataLinkPin& InputPin : InputNode->GetInputPins())
48       Если (InputPin.LinkedNode == nullptr && !InFunction(FDataLinkPinReference(InputNode, &InputPin)))
50         Возвращает false
55 Возвращает true
```

<a id="sym-874796"></a>

## FDataLinkInputDataEntry::ToDebugString

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/DataLinkInputDataViewer.cpp, строка 7 · function

```
FString FDataLinkInputDataEntry::ToDebugString() const
```

AST · строки 7–10

```
9 Возвращает Name.ToString() + TEXT(" : ") + UE::DataLink::StructViewToDebugString(DataView)
```

<a id="sym-874797"></a>

## FDataLinkInputDataViewer::FDataLinkInputDataViewer

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/DataLinkInputDataViewer.cpp, строка 12 · function

```
FDataLinkInputDataViewer::FDataLinkInputDataViewer(TConstArrayView<FDataLinkPin> InInputPins)
```

AST · строки 12–22

```
14 Вызывает DataEntries.Reserve(InInputPins.Num())
17 Перебор — for (const FDataLinkPin& InputPin : InInputPins)
19   Объявляет — FDataLinkInputDataEntry& DataEntry = DataEntries.AddDefaulted_GetRef();
20   Записывает в DataEntry.Name значение InputPin.Name
```

<a id="sym-874798"></a>

## FDataLinkInputDataViewer::Find

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/DataLinkInputDataViewer.cpp, строка 24 · function

```
FConstStructView FDataLinkInputDataViewer::Find(FName InInputName) const
```

AST · строки 24–31

```
26 Если (const FDataLinkInputDataEntry* FoundEntry = DataEntries.FindByKey(InInputName))
28   Возвращает FoundEntry->DataView
30 Возвращает FConstStructView()
```

<a id="sym-874799"></a>

## FDataLinkInputDataViewer::GetDataEntries

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/DataLinkInputDataViewer.cpp, строка 33 · function

```
TConstArrayView<FDataLinkInputDataEntry> FDataLinkInputDataViewer::GetDataEntries() const
```

AST · строки 33–36

```
35 Возвращает DataEntries
```

<a id="sym-874800"></a>

## FDataLinkInputDataViewer::ToDebugString

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/DataLinkInputDataViewer.cpp, строка 38 · function

```
FString FDataLinkInputDataViewer::ToDebugString() const
```

AST · строки 38–45

```
40 Возвращает FString::JoinBy(DataEntries, TEXT("\n"), [](const FDataLinkInputDataEntry& InDataEntry) { return InDataEntry.ToDebugString(); })
```

<a id="sym-874801"></a>

## FDataLinkInputDataViewer::ToDebugString::__anonf701d8e00102

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/DataLinkInputDataViewer.cpp, строка 42 · function

```
FDataLinkInputDataViewer::ToDebugString::__anonf701d8e00102(const FDataLinkInputDataEntry& InDataEntry)
```

Лямбда AST · строки 42–44

```
41 Захват лямбды — []
43 Возвращает InDataEntry.ToDebugString()
```

<a id="sym-874802"></a>

## FDataLinkInputDataViewer::HasInvalidDataEntry

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/DataLinkInputDataViewer.cpp, строка 47 · function

```
bool FDataLinkInputDataViewer::HasInvalidDataEntry() const
```

AST · строки 47–57

```
49 Перебор — for (const FDataLinkInputDataEntry& DataEntry : DataEntries)
51   Если (!DataEntry.DataView.IsValid())
53     Возвращает true
56 Возвращает false
```

<a id="sym-874803"></a>

## FDataLinkInputDataViewer::SetEntryData

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/DataLinkInputDataViewer.cpp, строка 59 · function

```
void FDataLinkInputDataViewer::SetEntryData(const FDataLinkPin & InPin,FConstStructView InInputDataView)
```

AST · строки 59–64

```
61 Объявляет — FDataLinkInputDataEntry* DataEntry = DataEntries.FindByKey(InPin.Name);
62 Вызывает check(DataEntry)
63 Записывает в DataEntry->DataView значение InInputDataView
```

<a id="sym-874804"></a>

## FDataLinkInputData::SerializeFromMismatchedTag

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/DataLinkInstance.cpp, строка 6 · function

```
bool FDataLinkInputData::SerializeFromMismatchedTag(const FPropertyTag & InPropertyTag,FStructuredArchive::FSlot InSlot)
```

AST · строки 6–14

```
8 Если (InPropertyTag.GetType().IsStruct(FInstancedStruct::StaticStruct()->GetFName()))
10   Вызывает FInstancedStruct::StaticStruct()->SerializeItem(InSlot, &Data, nullptr)
11   Возвращает true
13 Возвращает false
```

<a id="sym-874805"></a>

## FDataLinkInstance::GetInputDataViews

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/DataLinkInstance.cpp, строка 16 · function

```
TArray<FConstStructView> FDataLinkInstance::GetInputDataViews() const
```

AST · строки 16–27

```
18 Объявляет — TArray<FConstStructView> StructViews;
19 Вызывает StructViews.Reserve(InputData.Num())
21 Перебор — for (const FDataLinkInputData& InputDataEntry : InputData)
23   Вызывает StructViews.Emplace(InputDataEntry.Data)
26 Возвращает StructViews
```

<a id="sym-874806"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/DataLinkModule.cpp, строка 6 · prototype

```
DEFINE_LOG_CATEGORY(LogDataLink)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-874807"></a>

## UDataLinkNode::Execute

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/DataLinkNode.cpp, строка 10 · function

```
void UDataLinkNode::Execute(FDataLinkExecutor & InExecutor) const
```

AST с фрагментами · строки 10–19

```
12 Объявляет — const EDataLinkExecutionReply Reply = OnExecute(InExecutor);
14 Если (Reply == EDataLinkExecutionReply::Unhandled)
16   Вызывает UE_LOGF(LogDataLink, Log, "[%ls] Node '%ls' did not handle execution.", InExecutor.GetContextName().GetData(), *GetName())
17   Вызывает InExecutor.Fail(this)
```

<a id="sym-874808"></a>

## UDataLinkNode::Stop

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/DataLinkNode.cpp, строка 21 · function

```
void UDataLinkNode::Stop(const FDataLinkExecutor & InExecutor) const
```

Передаёт управление OnStop с аргументами InExecutor. Сам вызов записан как отдельная инструкция.

AST · строки 21–24

```
23 Вызывает OnStop(InExecutor)
```

<a id="sym-874809"></a>

## UDataLinkNode::FixupNode

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/DataLinkNode.cpp, строка 27 · function

```
void UDataLinkNode::FixupNode()
```

Передаёт управление OnFixupNode без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 27–30

```
29 Вызывает OnFixupNode()
```

<a id="sym-874810"></a>

## UDataLinkNode::BuildMetadata

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/DataLinkNode.cpp, строка 32 · function

```
void UDataLinkNode::BuildMetadata(FDataLinkNodeMetadata & OutMetadata) const
```

AST · строки 32–39

```
34 Вызывает OutMetadata .SetDisplayName(GetClass()->GetDisplayNameText()) .SetTooltipText(GetClass()->GetToolTipText())
38 Вызывает OnBuildMetadata(OutMetadata)
```

<a id="sym-874811"></a>

## UDataLinkNode::BuildPins

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/DataLinkNode.cpp, строка 42 · function

```
void UDataLinkNode::BuildPins(TArray<FDataLinkPin> & OutInputPins,TArray<FDataLinkPin> & OutOutputPins) const
```

AST · строки 42–47

```
44 Объявляет — FDataLinkPinBuilder InputBuilder(OutInputPins);
45 Объявляет — FDataLinkPinBuilder OutputBuilder(OutOutputPins);
46 Вызывает OnBuildPins(InputBuilder, OutputBuilder)
```

<a id="sym-874812"></a>

## FDataLinkNodeInstance::FDataLinkNodeInstance

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/DataLinkNodeInstance.cpp, строка 6 · function

```
FDataLinkNodeInstance::FDataLinkNodeInstance(const UDataLinkNode & InNode)
```

AST · строки 6–11

```
7 Инициализирует — : InputDataViewer(InNode.GetInputPins()) , OutputDataViewer(InNode.GetOutputPins()) , InstanceData(InNode.GetInstanceStruct())
10 Пустое тело функции.
```

<a id="sym-874813"></a>

## FDataLinkNodeInstance::AddReferencedObjects

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/DataLinkNodeInstance.cpp, строка 13 · function

```
void FDataLinkNodeInstance::AddReferencedObjects(FReferenceCollector & InCollector)
```

Передаёт управление InstanceData.AddStructReferencedObjects с аргументами InCollector. Сам вызов записан как отдельная инструкция.

AST · строки 13–16

```
15 Вызывает InstanceData.AddStructReferencedObjects(InCollector)
```

<a id="sym-874814"></a>

## FDataLinkOutputDataEntry::GetDataView

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/DataLinkOutputDataViewer.cpp, строка 7 · function

```
FStructView FDataLinkOutputDataEntry::GetDataView(const UScriptStruct * InDesiredStruct) const
```

AST · строки 7–14

```
9 Если (InDesiredStruct && OutputData.GetScriptStruct() != InDesiredStruct)
11   Вызывает OutputData.InitializeAs(InDesiredStruct)
13 Возвращает FStructView(OutputData)
```

<a id="sym-874815"></a>

## FDataLinkOutputDataEntry::ToDebugString

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/DataLinkOutputDataViewer.cpp, строка 16 · function

```
FString FDataLinkOutputDataEntry::ToDebugString() const
```

AST · строки 16–19

```
18 Возвращает Name.ToString() + TEXT(" : ") + UE::DataLink::StructViewToDebugString(OutputData)
```

<a id="sym-874816"></a>

## FDataLinkOutputDataViewer::FDataLinkOutputDataViewer

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/DataLinkOutputDataViewer.cpp, строка 21 · function

```
FDataLinkOutputDataViewer::FDataLinkOutputDataViewer(TConstArrayView<FDataLinkPin> InOutputPins)
```

AST · строки 21–31

```
23 Вызывает DataEntries.Reserve(InOutputPins.Num())
26 Перебор — for (const FDataLinkPin& OutputPin : InOutputPins)
28   Объявляет — FDataLinkOutputDataEntry& DataEntry = DataEntries.AddDefaulted_GetRef();
29   Записывает в DataEntry.Name значение OutputPin.Name
```

<a id="sym-874817"></a>

## FDataLinkOutputDataViewer::Find

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/DataLinkOutputDataViewer.cpp, строка 33 · function

```
FStructView FDataLinkOutputDataViewer::Find(FName InOutputName,const UScriptStruct * InDesiredStruct) const
```

AST · строки 33–40

```
35 Если (const FDataLinkOutputDataEntry* FoundEntry = DataEntries.FindByKey(InOutputName))
37   Возвращает FoundEntry->GetDataView(InDesiredStruct)
39 Возвращает FStructView()
```

<a id="sym-874818"></a>

## FDataLinkOutputDataViewer::ToDebugString

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/DataLinkOutputDataViewer.cpp, строка 42 · function

```
FString FDataLinkOutputDataViewer::ToDebugString() const
```

AST · строки 42–49

```
44 Возвращает FString::JoinBy(DataEntries, TEXT("\n"), [](const FDataLinkOutputDataEntry& InDataEntry) { return InDataEntry.ToDebugString(); })
```

<a id="sym-874819"></a>

## FDataLinkOutputDataViewer::ToDebugString::__anonf507a3210102

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/DataLinkOutputDataViewer.cpp, строка 46 · function

```
FDataLinkOutputDataViewer::ToDebugString::__anonf507a3210102(const FDataLinkOutputDataEntry& InDataEntry)
```

Лямбда AST · строки 46–48

```
45 Захват лямбды — []
47 Возвращает InDataEntry.ToDebugString()
```

<a id="sym-874820"></a>

## FDataLinkPin::FDataLinkPin

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/DataLinkPin.cpp, строка 6 · function

```
FDataLinkPin::FDataLinkPin(FName InPinName)
```

AST · строки 6–9

```
7 Инициализирует — : Name(InPinName)
8 Пустое тело функции.
```

<a id="sym-874821"></a>

## FDataLinkPin::GetLinkedInputPin

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/DataLinkPin.cpp, строка 11 · function

```
const FDataLinkPin * FDataLinkPin::GetLinkedInputPin() const
```

AST · строки 11–25

```
13 Если (!LinkedNode)
15   Возвращает nullptr
18 Объявляет — TConstArrayView<FDataLinkPin> LinkedInputPins = LinkedNode->GetInputPins();
19 Если (LinkedInputPins.IsValidIndex(LinkedIndex))
21   Возвращает &LinkedInputPins[LinkedIndex]
24 Возвращает nullptr
```

<a id="sym-874822"></a>

## FDataLinkPin::GetDisplayName

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/DataLinkPin.cpp, строка 27 · function

```
FText FDataLinkPin::GetDisplayName() const
```

AST · строки 27–34

```
29 Если (DisplayName.IsEmpty())
31   Возвращает FText::FromString(Name.ToString())
33 Возвращает DisplayName
```

<a id="sym-874823"></a>

## FDataLinkPinParameters::FDataLinkPinParameters

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/DataLinkPinBuilder.cpp, строка 5 · function

```
FDataLinkPinParameters::FDataLinkPinParameters(FDataLinkPin & InPin)
```

AST · строки 5–8

```
6 Инициализирует — : Pin(InPin)
7 Пустое тело функции.
```

<a id="sym-874824"></a>

## FDataLinkPinParameters::SetDisplayName

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/DataLinkPinBuilder.cpp, строка 10 · function

```
FDataLinkPinParameters & FDataLinkPinParameters::SetDisplayName(FText && InPinDisplayName)
```

Границы Ctags · строки 10–14

```
12 Записывает в Pin.DisplayName значение MoveTemp(InPinDisplayName)
13 Возвращает *this
```

<a id="sym-874825"></a>

## FDataLinkPinParameters::SetStruct

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/DataLinkPinBuilder.cpp, строка 16 · function

```
FDataLinkPinParameters & FDataLinkPinParameters::SetStruct(const UScriptStruct * InPinStruct)
```

Границы Ctags · строки 16–20

```
18 Записывает в Pin.Struct значение InPinStruct
19 Возвращает *this
```

<a id="sym-874826"></a>

## FDataLinkPinBuilder::FDataLinkPinBuilder

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/DataLinkPinBuilder.cpp, строка 22 · function

```
FDataLinkPinBuilder::FDataLinkPinBuilder(TArray<FDataLinkPin> & OutPins)
```

AST · строки 22–25

```
23 Инициализирует — : Pins(OutPins)
24 Пустое тело функции.
```

<a id="sym-874827"></a>

## FDataLinkPinBuilder::AddCapacity

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/DataLinkPinBuilder.cpp, строка 27 · function

```
void FDataLinkPinBuilder::AddCapacity(int32 InNumToAdd)
```

AST · строки 27–30

```
29 Вызывает Pins.Reserve(Pins.Num() + InNumToAdd)
```

<a id="sym-874828"></a>

## FDataLinkPinBuilder::Add

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/DataLinkPinBuilder.cpp, строка 32 · function

```
FDataLinkPinParameters FDataLinkPinBuilder::Add(FName InPinName)
```

AST · строки 32–36

```
34 Вызывает checkf(!Pins.Contains(InPinName), TEXT("Pin Name '%s' already exists! Should be unique"), *InPinName.ToString())
35 Возвращает FDataLinkPinParameters(Pins.Emplace_GetRef(InPinName))
```

<a id="sym-874829"></a>

## UDataLinkProcessor::Initialize

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/DataLinkProcessor.cpp, строка 6 · function

```
void UDataLinkProcessor::Initialize(const FDataLinkExecutor & InExecutor)
```

Передаёт управление OnInitialize с аргументами InExecutor. Сам вызов записан как отдельная инструкция.

AST · строки 6–9

```
8 Вызывает OnInitialize(InExecutor)
```

<a id="sym-874830"></a>

## UDataLinkProcessor::ProcessOutput

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/DataLinkProcessor.cpp, строка 11 · function

```
void UDataLinkProcessor::ProcessOutput(const FDataLinkExecutor & InExecutor,FConstStructView InOutputDataView)
```

Передаёт управление OnProcessOutput с аргументами InExecutor, InOutputDataView. Сам вызов записан как отдельная инструкция.

AST · строки 11–14

```
13 Вызывает OnProcessOutput(InExecutor, InOutputDataView)
```

<a id="sym-874831"></a>

## UDataLinkProcessor::Finalize

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/DataLinkProcessor.cpp, строка 16 · function

```
void UDataLinkProcessor::Finalize(const FDataLinkExecutor & InExecutor,EDataLinkExecutionResult InExecutionResult)
```

Передаёт управление OnFinalize с аргументами InExecutor, InExecutionResult. Сам вызов записан как отдельная инструкция.

AST · строки 16–19

```
18 Вызывает OnFinalize(InExecutor, InExecutionResult)
```

<a id="sym-874832"></a>

## UDataLinkProcessorBlueprint::GetContextObject

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/DataLinkProcessorBlueprint.cpp, строка 7 · function

```
UObject * UDataLinkProcessorBlueprint::GetContextObject() const
```

AST · строки 7–14

```
9 Если (TSharedPtr<const FDataLinkExecutor> Executor = ExecutorWeak.Pin())
11   Возвращает Executor->GetContextObject()
13 Возвращает nullptr
```

<a id="sym-874833"></a>

## UDataLinkProcessorBlueprint::OnInitialize

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/DataLinkProcessorBlueprint.cpp, строка 16 · function

```
void UDataLinkProcessorBlueprint::OnInitialize(const FDataLinkExecutor & InExecutor)
```

AST · строки 16–20

```
18 Записывает в ExecutorWeak значение InExecutor.AsWeak()
19 Вызывает Initialize()
```

<a id="sym-874834"></a>

## UDataLinkProcessorBlueprint::OnProcessOutput

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/DataLinkProcessorBlueprint.cpp, строка 22 · function

```
void UDataLinkProcessorBlueprint::OnProcessOutput(const FDataLinkExecutor & InExecutor,FConstStructView InOutputDataView)
```

AST · строки 22–27

```
24 Записывает в OutputData значение InOutputDataView
25 Записывает в ExecutorWeak значение InExecutor.AsWeak()
26 Вызывает ProcessOutput(OutputData)
```

<a id="sym-874835"></a>

## UDataLinkProcessorBlueprint::OnFinalize

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/DataLinkProcessorBlueprint.cpp, строка 29 · function

```
void UDataLinkProcessorBlueprint::OnFinalize(const FDataLinkExecutor & InExecutor,EDataLinkExecutionResult InExecutionResult)
```

AST · строки 29–33

```
31 Записывает в ExecutorWeak значение InExecutor.AsWeak()
32 Вызывает Finalize(InExecutionResult)
```

<a id="sym-874836"></a>

## UDataLinkProcessorBlueprint::GetWorld

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/DataLinkProcessorBlueprint.cpp, строка 35 · function

```
UWorld * UDataLinkProcessorBlueprint::GetWorld() const
```

AST · строки 35–47

```
37 Если (UObject* Context = GetContextObject())
39   Если (UWorld* World = Context->GetWorld())
41     Возвращает World
46 Возвращает GWorld
```

<a id="sym-874837"></a>

## UDataLinkRequestProxy::CreateRequestProxy

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/DataLinkRequestProxy.cpp, строка 11 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UDataLinkRequestProxy * UDataLinkRequestProxy::CreateRequestProxy(FDataLinkInstance InDataLinkInstance,UObject * InExecutionContext,TScriptInterface<IDataLinkSinkProvider> InDataLinkSinkProvider)
```

AST · строки 11–17

```
13 Объявляет — UDataLinkRequestProxy* RequestProxy = NewObject<UDataLinkRequestProxy>();
14 Вызывает RequestProxy->SetFlags(RF_StrongRefOnFrame)
15 Вызывает RequestProxy->ProcessRequest(MoveTemp(InDataLinkInstance), InExecutionContext, InDataLinkSinkProvider)
16 Возвращает RequestProxy
```

<a id="sym-874838"></a>

## UDataLinkRequestProxy::ProcessRequest

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/DataLinkRequestProxy.cpp, строка 20 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void UDataLinkRequestProxy::ProcessRequest(FDataLinkInstance && InDataLinkInstance,UObject * InExecutionContext,TScriptInterface<IDataLinkSinkProvider> InDataLinkSinkProvider)
```

AST с фрагментами · строки 20–45

```
22 Записывает в DataLinkExecutor значение FDataLinkExecutor::Create(FDataLinkExecutorArguments(MoveTemp(InDataLinkInstance)) #if WITH_DATALINK_CONTEXT .SetContextName(GetName()) #endif .SetContextObject(InExecutionContext) .SetSink(UE::DataLink::TryGetSink(InDataLinkSinkProvider)) PRAGMA_DISABLE_DEPRECATION_WARNINGS .SetOnOutputData(FOnDataLinkOutputData::CreateUObject(this, &UDataLinkRequestProxy::OnOutputDataReceived)))
30 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS // Delay execution by 1 frame. This is so that even for executions that finish immediately, // the Async Call blueprint script still has chance to get the returned Proxy and listen to execution finished event // Note: a fix for this would be to have the Async Node create the object first, bind to the delegate, then execute a 'run' command FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateWeakLambda(this, [this](float) mutable -> bool { if (ensureAlways(DataLinkExecutor.IsValid())) { DataLinkExecutor->Run(); } // Fire once return false; }));
```

<a id="sym-874839"></a>

## UDataLinkRequestProxy::ProcessRequest::__anonbcfbb96f0102

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/DataLinkRequestProxy.cpp, строка 37 · function

```
UDataLinkRequestProxy::ProcessRequest::__anonbcfbb96f0102(float)
```

Лямбда AST · строки 37–44

```
36 Захват лямбды — [this]
38 Если (ensureAlways(DataLinkExecutor.IsValid()))
40   Вызывает DataLinkExecutor->Run()
43 Возвращает false
```

<a id="sym-874840"></a>

## UDataLinkRequestProxy::OnOutputDataReceived

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/DataLinkRequestProxy.cpp, строка 47 · function

```
void UDataLinkRequestProxy::OnOutputDataReceived(const FDataLinkExecutor & InExecutor,FConstStructView InOutputData)
```

AST · строки 47–58

```
49 Объявляет — FInstancedStruct OutputData(InOutputData);
51 Объявляет — const EDataLinkExecutionResult ExecutionResult = InOutputData.IsValid() ? EDataLinkExecutionResult::Succeeded : EDataLinkExecutionResult::Failed;
56 Объявляет — FEditorScriptExecutionGuard ScriptGuard;
57 Вызывает OnOutputData.Broadcast(OutputData, ExecutionResult)
```

<a id="sym-874841"></a>

## UE::DataLink::Private::CompareDataEntries

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/DataLinkSink.cpp, строка 10 · function

```
bool UE::DataLink::Private::CompareDataEntries(const FDataLinkInputDataEntry & InDataEntry,const FDataLinkInputDataEntry & InOtherDataEntry)
```

AST · строки 10–25

```
12 Если (InDataEntry.Name != InOtherDataEntry.Name)
14   Возвращает false
17 Объявляет — const UScriptStruct* DataStruct = InDataEntry.DataView.GetScriptStruct();
18 Если (DataStruct != InOtherDataEntry.DataView.GetScriptStruct())
20   Возвращает false
23 Объявляет — constexpr uint32 PortFlags = PPF_None;
24 Возвращает !DataStruct || DataStruct->CompareScriptStruct(InDataEntry.DataView.GetMemory(), InOtherDataEntry.DataView.GetMemory(), PortFlags)
```

<a id="sym-874842"></a>

## FDataLinkSinkKey::FDataLinkSinkKey

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/DataLinkSink.cpp, строка 28 · function

```
FDataLinkSinkKey::FDataLinkSinkKey(TSubclassOf<UDataLinkNode> InNodeClass,const FDataLinkInputDataViewer & InInputDataViewer)
```

AST · строки 28–46

```
29 Инициализирует — : NodeClass(InNodeClass) , InputDataEntries(InInputDataViewer.GetDataEntries())
32 Записывает в CachedHash значение GetTypeHash(NodeClass)
34 Перебор — for (const FDataLinkInputDataEntry& InputDataEntry : InputDataEntries)
36   Объявляет — const UScriptStruct* InputStruct = InputDataEntry.DataView.GetScriptStruct();
38   Записывает в CachedHash значение HashCombineFast(CachedHash, GetTypeHash(InputDataEntry.Name))
39   Записывает в CachedHash значение HashCombineFast(CachedHash, GetTypeHash(InputStruct))
41   Если (InputDataEntry.DataView.IsValid())
43     Записывает в CachedHash значение HashCombineFast(CachedHash, UE::StructUtils::GetStructHash64(InputDataEntry.DataView))
```

<a id="sym-874843"></a>

## FDataLinkSinkKey::operator ==

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/DataLinkSink.cpp, строка 48 · function

```
bool FDataLinkSinkKey::operator ==(const FDataLinkSinkKey & InOther) const
```

AST · строки 48–74

```
50 Если (CachedHash != InOther.CachedHash)
52   Возвращает false
55 Если (NodeClass != InOther.NodeClass)
57   Возвращает false
60 Если (InputDataEntries.Num() != InOther.InputDataEntries.Num())
62   Возвращает false
65 Цикл — for (int32 Index = 0; Index < InputDataEntries.Num(); ++Index)
67   Если (!UE::DataLink::Private::CompareDataEntries(InputDataEntries[Index], InOther.InputDataEntries[Index]))
69     Возвращает false
73 Возвращает true
```

<a id="sym-874844"></a>

## GetTypeHash

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/DataLinkSink.cpp, строка 76 · function

```
uint64 GetTypeHash(const FDataLinkSinkKey & InKey)
```

AST · строки 76–79

```
78 Возвращает InKey.CachedHash
```

<a id="sym-874845"></a>

## FDataLinkSink::FindOrAddCachedData

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/DataLinkSink.cpp, строка 81 · function

```
FInstancedStruct & FDataLinkSink::FindOrAddCachedData(const FDataLinkNodeInstance & InNodeInstance,TOptional<const UScriptStruct * > InDesiredStruct)
```

Границы Ctags · строки 81–89

```
83 Объявляет — FInstancedStruct& InstancedStruct = CachedDataMap.FindOrAdd(InNodeInstance.GetSinkKey());
84 Если (InDesiredStruct.IsSet() && InstancedStruct.GetScriptStruct() != *InDesiredStruct)
86   Вызывает InstancedStruct.InitializeAs(*InDesiredStruct)
88 Возвращает InstancedStruct
```

<a id="sym-874846"></a>

## FDataLinkSink::AddStructReferencedObjects

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/DataLinkSink.cpp, строка 91 · function

```
void FDataLinkSink::AddStructReferencedObjects(FReferenceCollector & InCollector)
```

AST · строки 91–97

```
93 Перебор — for (TPair<FDataLinkSinkKey, FInstancedStruct>& Pair : CachedDataMap)
95   Вызывает Pair.Value.AddStructReferencedObjects(InCollector)
```

<a id="sym-874847"></a>

## UDataLinkSinkObject::UDataLinkSinkObject

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/DataLinkSinkObject.cpp, строка 6 · function

```
UDataLinkSinkObject::UDataLinkSinkObject()
```

AST · строки 6–9

```
8 Записывает в Sink значение MakeShared<FDataLinkSink>()
```

<a id="sym-874848"></a>

## UDataLinkSinkObject::ResetSink

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/DataLinkSinkObject.cpp, строка 11 · function

```
void UDataLinkSinkObject::ResetSink()
```

AST · строки 11–14

```
13 Записывает в Sink значение MakeShared<FDataLinkSink>()
```

<a id="sym-874849"></a>

## UDataLinkSinkObject::GetSink

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/DataLinkSinkObject.cpp, строка 16 · function

```
TSharedPtr<FDataLinkSink> UDataLinkSinkObject::GetSink() const
```

AST · строки 16–19

```
18 Возвращает Sink
```

<a id="sym-874850"></a>

## UDataLinkSinkObject::GetSinkObject_Implementation

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/DataLinkSinkObject.cpp, строка 21 · function

```
const UDataLinkSinkObject * UDataLinkSinkObject::GetSinkObject_Implementation() const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 21–24

```
23 Возвращает this
```

<a id="sym-874851"></a>

## UE::DataLink::CopyDataView

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/DataLinkUtils.cpp, строка 21 · function

```
bool UE::DataLink::CopyDataView(FStructView InDestView,FConstStructView InSourceView)
```

AST · строки 21–35

```
23 Если (!InDestView.IsValid() || !InSourceView.IsValid())
25   Возвращает false
28 Если (InDestView.GetScriptStruct() != InSourceView.GetScriptStruct())
30   Возвращает false
33 Вызывает InDestView.GetScriptStruct()->CopyScriptStruct(InDestView.GetMemory(), InSourceView.GetMemory())
34 Возвращает true
```

<a id="sym-874852"></a>

## UE::DataLink::ReplaceObject

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/DataLinkUtils.cpp, строка 37 · function

```
bool UE::DataLink::ReplaceObject(UObject * & InOutObject,UObject * InOuter,UClass * InClass)
```

AST · строки 37–81

```
40 Если (InOutObject && InOutObject->GetClass() == InClass)
42   Вызывает UE_LOGF(LogDataLink, Log, "ReplaceObject did not take place as '%ls' is already of class %ls." , *InOutObject->GetName() , *GetNameSafe(InClass))
45   Возвращает false
48 Объявляет — UObject* const OldObject = InOutObject;
49 Записывает в InOutObject значение nullptr
52 Объявляет — const FName ObjectName = InOutObject ? InOutObject->GetFName() : NAME_None;
55 Если (InOutObject)
57   Объявляет — UObject* const NewOuter = GetTransientPackage();
58   Объявляет — const FName UniqueName = MakeUniqueObjectName(NewOuter, InOutObject->GetClass(), *(TEXT("TRASH_") + InOutObject->GetName()));
59   Вызывает InOutObject->Rename(*UniqueName.ToString(), NewOuter, REN_DoNotDirty | REN_DontCreateRedirectors | REN_NonTransactional)
60   Вызывает InOutObject->MarkAsGarbage()
61   Записывает в InOutObject значение nullptr
66 Если (InClass)
68   Объявляет — const EObjectFlags ObjectFlags = InOuter ? InOuter->GetMaskedFlags(RF_PropagateToSubObjects) : RF_NoFlags;
70   Записывает в InOutObject значение NewObject<UObject>(InOuter, InClass, ObjectName, ObjectFlags)
72   Если (OldObject && GEngine)
74     Объявляет — TMap<UObject*, UObject*> ReplacementMap;
75     Вызывает ReplacementMap.Add(OldObject, InOutObject)
76     Вызывает GEngine->NotifyToolsOfObjectReplacement(ReplacementMap)
80 Возвращает true
```

<a id="sym-874853"></a>

## UE::DataLink::TryGetSink

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/DataLinkUtils.cpp, строка 83 · function

```
TSharedPtr<FDataLinkSink> UE::DataLink::TryGetSink(TScriptInterface<IDataLinkSinkProvider> InSinkProvider)
```

AST · строки 83–109

```
85 Если (IDataLinkSinkProvider* SinkProvider = InSinkProvider.GetInterface())
87   Если (TSharedPtr<FDataLinkSink> Sink = SinkProvider->GetSink())
89     Возвращает Sink
92   Если (const UDataLinkSinkObject* SinkObject = SinkProvider->GetSinkObject())
94     Возвращает SinkObject->GetSink()
97 Иначе
97   Если (UObject* Object = InSinkProvider.GetObject())
99     Если (Object->GetClass()->ImplementsInterface(UDataLinkSinkProvider::StaticClass()))
101       Если (const UDataLinkSinkObject* SinkObject = IDataLinkSinkProvider::Execute_GetSinkObject(Object))
103         Возвращает SinkObject->GetSink()
108 Возвращает nullptr
```

<a id="sym-874854"></a>

## UE::DataLink::ResolveConstPropertyView

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/DataLinkUtils.cpp, строка 111 · function

```
FConstPropertyView UE::DataLink::ResolveConstPropertyView(FConstStructView InBaseStructView,const FString & InPropertyPath,FString * OutError)
```

AST · строки 111–177

```
113 Если (!InBaseStructView.IsValid())
115   Если (OutError)
117     Записывает в *OutError значение FString::Printf(TEXT("FindPropertyByPath Error. Invalid base struct data"))
119   Возвращает FConstPropertyView()
122 Объявляет — TArray<FString> PathSegments;
123 Вызывает InPropertyPath.ParseIntoArray(PathSegments, TEXT("."), /*bInCullEmpty*/true)
124 Если (PathSegments.IsEmpty())
126   Если (OutError)
128     Записывает в *OutError значение FString::Printf(TEXT("FindPropertyByPath Error. Path '%s' is not properly formatted. No path segments (defined by delimiter '.') found."), *InPropertyPath)
130   Возвращает FConstPropertyView()
133 Объявляет — const UStruct* CurrentStruct = InBaseStructView.GetScriptStruct();
135 Объявляет — FConstPropertyView Current;
136 Записывает в Current.Memory значение InBaseStructView.GetMemory()
138 Перебор — for (const FString& PathSegment : PathSegments)
140   Если (!CurrentStruct)
142     Если (OutError)
144       Записывает в *OutError значение FString::Printf(TEXT("FindPropertyByPath Error. Path could not find property '%s' as previous property was not a struct. Path: %s") , *PathSegment , *InPropertyPath)
148     Возвращает FConstPropertyView()
151   Записывает в Current.Property значение PropertyAccessUtil::FindPropertyByName(*PathSegment, CurrentStruct)
152   Если (!Current.Property)
154     Если (OutError)
156       Записывает в *OutError значение FString::Printf(TEXT("FindPropertyByPath Error. Property '%s' could not be found in struct '%s'. Path: %s.") , *PathSegment , *CurrentStruct->GetName() , *InPropertyPath)
161     Возвращает FConstPropertyView()
164   Записывает в Current.Memory значение Current.Property->ContainerPtrToValuePtr<uint8>(Current.Memory)
166   Если (const FStructProperty* StructProperty = CastField<FStructProperty>(Current.Property))
168     Записывает в CurrentStruct значение StructProperty->Struct
170   Иначе
172     Записывает в CurrentStruct значение nullptr
176 Возвращает Current
```

<a id="sym-874855"></a>

## UE::DataLink::ResolvePropertyView

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/DataLinkUtils.cpp, строка 179 · function

```
FPropertyView UE::DataLink::ResolvePropertyView(FStructView InBaseStructView,const FString & InPropertyPath,FString * OutError)
```

AST · строки 179–188

```
181 Объявляет — FPropertyView Result;
183 Объявляет — const FConstPropertyView ResolvedProperty = ResolveConstPropertyView(InBaseStructView, InPropertyPath, OutError);
184 Записывает в Result.Property значение const_cast<FProperty*>(ResolvedProperty.Property)
185 Записывает в Result.Memory значение const_cast<uint8*>(ResolvedProperty.Memory)
187 Возвращает Result
```

<a id="sym-874856"></a>

## UE::DataLink::SetInputData

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/DataLinkUtils.cpp, строка 190 · function

```
void UE::DataLink::SetInputData(UDataLinkGraph * InGraph,TArray<FDataLinkInputData> & OutInputData)
```

AST · строки 190–217

```
192 Если (!InGraph)
194   Вызывает OutInputData.Reset()
195   Завершает вызов без значения
198 Объявляет — const int32 InputPinCount = InGraph->GetInputPinCount();
199 Вызывает OutInputData.SetNum(InputPinCount)
201 Объявляет — int32 Index = 0;
202 Вызывает InGraph->ForEachInputPin( [&OutInputData, &Index](const FDataLinkPinReference& InPinReference)->bool { FDataLinkInputData& InputEntry = OutInputData[Index]; InputEntry.DisplayName = InPinReference.Pin->GetDisplayName(); if (InputEntry.Data.GetScriptStruct() != InPinReference.Pin->Struct) { // Input Struct can be null, FInstancedStruct will just be reset InputEntry.Data.InitializeAs(InPinReference.Pin->Struct); } ++Index; return true; })
```

<a id="sym-874857"></a>

## UE::DataLink::SetInputData::__anonae6b46d50102

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/DataLinkUtils.cpp, строка 204 · function

```
bool UE::DataLink::SetInputData::__anonae6b46d50102(const FDataLinkPinReference& InPinReference)
```

Лямбда AST · строки 204–216

```
203 Захват лямбды — [&OutInputData, &Index]
205 Объявляет — FDataLinkInputData& InputEntry = OutInputData[Index];
206 Записывает в InputEntry.DisplayName значение InPinReference.Pin->GetDisplayName()
208 Если (InputEntry.Data.GetScriptStruct() != InPinReference.Pin->Struct)
211   Вызывает InputEntry.Data.InitializeAs(InPinReference.Pin->Struct)
214 Операция — ++Index
215 Возвращает true
```

<a id="sym-874858"></a>

## UE::DataLink::StructViewToDebugString

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/DataLinkUtils.cpp, строка 219 · function

```
FString UE::DataLink::StructViewToDebugString(FConstStructView InDataView)
```

AST · строки 219–230

```
221 Если (!InDataView.IsValid())
223   Возвращает FString()
226 Объявляет — FString DebugString;
227 Объявляет — constexpr int32 PortFlags = PPF_PropertyWindow | PPF_BlueprintDebugView;
228 Вызывает InDataView.GetScriptStruct()->ExportText(DebugString, InDataView.GetMemory(), /*Defaults*/nullptr, /*OwnerObject*/nullptr, PortFlags, /*ExportRootScope*/nullptr)
229 Возвращает DebugString
```

<a id="sym-874859"></a>

## UDataLinkConstant::SetStruct

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/Nodes/DataLinkConstant.cpp, строка 12 · function

```
void UDataLinkConstant::SetStruct(const UScriptStruct * InStructType)
```

Передаёт управление Instance.InitializeAs с аргументами InStructType. Сам вызов записан как отдельная инструкция.

AST · строки 12–15

```
14 Вызывает Instance.InitializeAs(InStructType)
```

<a id="sym-874860"></a>

## UDataLinkConstant::OnFixupNode

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/Nodes/DataLinkConstant.cpp, строка 18 · function

```
void UDataLinkConstant::OnFixupNode()
```

AST · строки 18–63

```
20 Вызывает Super::OnFixupNode()
22 Если (!Instance.IsValid())
24   Завершает вызов без значения
28 Объявляет — auto InstanceObjectsFunc = [This=this](const FObjectProperty* InObjectProperty, void* InValueAddress) { if (!InObjectProperty || !InObjectProperty->HasAllPropertyFlags(CPF_InstancedReference)) { return; } // Only consider objects that should be outered to this constant node by verifying that its current outer is also a constant node. UObject* const TemplateObject = InObjectProperty->GetObjectPropertyValue(InValueAddress); if (!TemplateObject || !TemplateObject->GetTypedOuter<UDataLinkConstant>()) { return; } FObjectDuplicationParameters Parameters = InitStaticDuplicateObjectParams(TemplateObject, This); Parameters.DestName = MakeUniqueObjectName(Parameters.DestOuter, Parameters.SourceObject->GetClass(), Parameters.SourceObject->GetFName()); Parameters.FlagMask = RF_AllFlags & ~RF_DefaultSubObject; Parameters.PortFlags |= PPF_DuplicateVerbatim; // Skip resetting text IDs UObject* InstanceObject = StaticDuplicateObjectEx(Parameters); InObjectProperty->SetObjectPropertyValue(InValueAddress, InstanceObject); };
51 Вызывает Instance.GetScriptStruct()->Visit(Instance.GetMutableMemory(), [&InstanceObjectsFunc](const FPropertyVisitorContext& InContext)->EPropertyVisitorControlFlow { if (const FObjectProperty* ObjectProperty = CastField<FObjectProperty>(InContext.Path.Top().Property)) { InstanceObjectsFunc(ObjectProperty, InContext.Data.PropertyData); // Do not iterate into object. Object properties that don't have a UObject parent are the only ones that could need fixing. return EPropertyVisitorControlFlow::StepOver; } return EPropertyVisitorControlFlow::StepInto; })
```

<a id="sym-874861"></a>

## UDataLinkConstant::OnFixupNode::__anoncc2b83560102

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/Nodes/DataLinkConstant.cpp, строка 29 · function

```
UDataLinkConstant::OnFixupNode::__anoncc2b83560102(const FObjectProperty* InObjectProperty, void* InValueAddress)
```

Лямбда AST · строки 29–49

```
28 Захват лямбды — [This=this]
30 Если (!InObjectProperty || !InObjectProperty->HasAllPropertyFlags(CPF_InstancedReference))
32   Завершает вызов без значения
36 Объявляет — UObject* const TemplateObject = InObjectProperty->GetObjectPropertyValue(InValueAddress);
37 Если (!TemplateObject || !TemplateObject->GetTypedOuter<UDataLinkConstant>())
39   Завершает вызов без значения
42 Объявляет — FObjectDuplicationParameters Parameters = InitStaticDuplicateObjectParams(TemplateObject, This);
43 Записывает в Parameters.DestName значение MakeUniqueObjectName(Parameters.DestOuter, Parameters.SourceObject->GetClass(), Parameters.SourceObject->GetFName())
44 Записывает в Parameters.FlagMask значение RF_AllFlags & ~RF_DefaultSubObject
45 Обновляет Parameters.PortFlags операцией |= с PPF_DuplicateVerbatim
47 Объявляет — UObject* InstanceObject = StaticDuplicateObjectEx(Parameters);
48 Вызывает InObjectProperty->SetObjectPropertyValue(InValueAddress, InstanceObject)
```

<a id="sym-874862"></a>

## UDataLinkConstant::OnFixupNode::__anoncc2b83560202

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/Nodes/DataLinkConstant.cpp, строка 53 · function

```
EPropertyVisitorControlFlow UDataLinkConstant::OnFixupNode::__anoncc2b83560202(const FPropertyVisitorContext& InContext)
```

Лямбда AST · строки 53–62

```
52 Захват лямбды — [&InstanceObjectsFunc]
54 Если (const FObjectProperty* ObjectProperty = CastField<FObjectProperty>(InContext.Path.Top().Property))
56   Вызывает InstanceObjectsFunc(ObjectProperty, InContext.Data.PropertyData)
59   Возвращает EPropertyVisitorControlFlow::StepOver
61 Возвращает EPropertyVisitorControlFlow::StepInto
```

<a id="sym-874863"></a>

## UDataLinkConstant::OnBuildMetadata

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/Nodes/DataLinkConstant.cpp, строка 65 · function

```
void UDataLinkConstant::OnBuildMetadata(FDataLinkNodeMetadata & Metadata) const
```

AST · строки 65–80

```
67 Вызывает Super::OnBuildMetadata(Metadata)
69 Если (const UScriptStruct* Struct = Instance.GetScriptStruct())
71   Вызывает Metadata .SetDisplayName(Struct->GetDisplayNameText()) .SetTooltipText(Struct->GetToolTipText())
76 Если (!DisplayName.IsEmpty())
78   Вызывает Metadata.SetDisplayName(DisplayName)
```

<a id="sym-874864"></a>

## UDataLinkConstant::OnBuildPins

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/Nodes/DataLinkConstant.cpp, строка 83 · function

```
void UDataLinkConstant::OnBuildPins(FDataLinkPinBuilder & Inputs,FDataLinkPinBuilder & Outputs) const
```

AST · строки 83–92

```
85 Вызывает Super::OnBuildPins(Inputs, Outputs)
87 Если (const UScriptStruct* Struct = Instance.GetScriptStruct())
89   Вызывает Outputs.Add(UE::DataLink::OutputDefault) .SetStruct(Struct)
```

<a id="sym-874865"></a>

## UDataLinkConstant::OnExecute

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/Nodes/DataLinkConstant.cpp, строка 94 · function

```
EDataLinkExecutionReply UDataLinkConstant::OnExecute(FDataLinkExecutor & InExecutor) const
```

AST · строки 94–119

```
96 Если (!Instance.IsValid())
98   Вызывает UE_LOGF(LogDataLink, Error, "[%.*ls] DataLinkConstant failed. Instance is not valid" , InExecutor.GetContextName().Len(), InExecutor.GetContextName().GetData())
100   Возвращает EDataLinkExecutionReply::Unhandled
103 Объявляет — const FDataLinkNodeInstance& NodeInstance = InExecutor.GetNodeInstance(this);
105 Объявляет — const FDataLinkOutputDataViewer& OutputDataViewer = NodeInstance.GetOutputDataViewer();
107 Объявляет — const FStructView OutputDataView = OutputDataViewer.Find(UE::DataLink::OutputDefault, Instance.GetScriptStruct());
108 Если (!UE::DataLink::CopyDataView(OutputDataView, Instance))
110   Вызывает UE_LOGF(LogDataLink, Error, "[%.*ls] DataLinkConstant failed. %ls does not match output struct %ls" , InExecutor.GetContextName().Len(), InExecutor.GetContextName().GetData() , *GetNameSafe(Instance.GetScriptStruct()) , *GetNameSafe(OutputDataView.GetScriptStruct()))
114   Возвращает EDataLinkExecutionReply::Unhandled
117 Вызывает InExecutor.Next(this)
118 Возвращает EDataLinkExecutionReply::Handled
```

<a id="sym-874866"></a>

## UDataLinkScriptNode::Execute

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/Nodes/Script/DataLinkScriptNode.cpp, строка 11 · function

```
void UDataLinkScriptNode::Execute(const UDataLinkNode * InNode,FDataLinkExecutor & InExecutor)
```

AST · строки 11–16

```
13 Записывает в Node значение InNode
14 Записывает в ExecutorWeak значение InExecutor.AsWeak()
15 Вызывает OnExecute()
```

<a id="sym-874867"></a>

## UDataLinkScriptNode::Stop

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/Nodes/Script/DataLinkScriptNode.cpp, строка 18 · function

```
void UDataLinkScriptNode::Stop()
```

Передаёт управление OnStop без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 18–21

```
20 Вызывает OnStop()
```

<a id="sym-874868"></a>

## UDataLinkScriptNode::Succeed

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/Nodes/Script/DataLinkScriptNode.cpp, строка 23 · function

```
bool UDataLinkScriptNode::Succeed(const FInstancedStruct & OutputData,bool bPersistExecution)
```

AST · строки 23–60

```
25 Объявляет — const TSharedPtr<FDataLinkExecutor> Executor = ExecutorWeak.Pin();
26 Если (!Executor.IsValid())
28   Возвращает false
31 Объявляет — const UScriptStruct* OutputDataStruct = OutputData.GetScriptStruct();
32 Если (!OutputDataStruct || OutputPin.Struct != OutputDataStruct)
34   Вызывает Executor->Fail(Node)
35   Возвращает false
38 Объявляет — const FDataLinkNodeInstance& NodeInstance = Executor->GetNodeInstance(Node);
40 Объявляет — const FDataLinkOutputDataViewer& OutputDataViewer = NodeInstance.GetOutputDataViewer();
42 Объявляет — const FStructView OutputDataView = OutputDataViewer.Find(OutputPin.Name, OutputPin.Struct);
43 Если (!OutputDataView.IsValid())
45   Вызывает Executor->Fail(Node)
46   Возвращает false
49 Вызывает OutputDataStruct->CopyScriptStruct(OutputDataView.GetMemory(), OutputData.GetMemory())
51 Если (bPersistExecution)
53   Вызывает Executor->NextPersist(Node)
55 Иначе
57   Вызывает Executor->Next(Node)
59 Возвращает true
```

<a id="sym-874869"></a>

## UDataLinkScriptNode::Fail

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/Nodes/Script/DataLinkScriptNode.cpp, строка 62 · function

```
void UDataLinkScriptNode::Fail()
```

AST · строки 62–68

```
64 Если (TSharedPtr<FDataLinkExecutor> Executor = ExecutorWeak.Pin())
66   Вызывает Executor->Fail(Node)
```

<a id="sym-874870"></a>

## UDataLinkScriptNode::GetInputData

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/Nodes/Script/DataLinkScriptNode.cpp, строка 70 · function

```
bool UDataLinkScriptNode::GetInputData(FInstancedStruct & InputData,FName InputName) const
```

AST · строки 70–83

```
72 Если (TSharedPtr<FDataLinkExecutor> Executor = ExecutorWeak.Pin())
74   Объявляет — const FDataLinkInputDataViewer& InputDataViewer = Executor->GetNodeInstance(Node).GetInputDataViewer();
75   Объявляет — const FConstStructView InputDataView = InputDataViewer.Find(InputName);
76   Если (InputDataView.IsValid())
78     Записывает в InputData значение FInstancedStruct(InputDataView)
79     Возвращает true
82 Возвращает false
```

<a id="sym-874871"></a>

## UDataLinkScriptNode::GetWorld

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/Nodes/Script/DataLinkScriptNode.cpp, строка 85 · function

```
UWorld * UDataLinkScriptNode::GetWorld() const
```

AST · строки 85–97

```
87 Если (UObject* Context = GetContextObject())
89   Если (UWorld* World = Context->GetWorld())
91     Возвращает World
96 Возвращает GWorld
```

<a id="sym-874872"></a>

## UDataLinkScriptNode::GetContextObject

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/Nodes/Script/DataLinkScriptNode.cpp, строка 99 · function

```
UObject * UDataLinkScriptNode::GetContextObject() const
```

AST · строки 99–106

```
101 Если (TSharedPtr<FDataLinkExecutor> Executor = ExecutorWeak.Pin())
103   Возвращает Executor->GetContextObject()
105 Возвращает nullptr
```

<a id="sym-874873"></a>

## DEFINE_FUNCTION

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/Nodes/Script/DataLinkScriptNode.cpp, строка 108 · function

```
DEFINE_FUNCTION(UDataLinkScriptNode::execSucceedWildcard)
```

AST · строки 108–170

```
111 Записывает в Stack.MostRecentPropertyAddress значение nullptr
112 Записывает в Stack.MostRecentPropertyContainer значение nullptr
113 Вызывает Stack.StepCompiledIn<FStructProperty>(nullptr)
115 Объявляет — const FStructProperty* OutputStructProperty = CastField<FStructProperty>(Stack.MostRecentProperty);
116 Объявляет — void* OutputStructAddress = Stack.MostRecentPropertyAddress;
118 Вызывает P_GET_UBOOL(bPersistExecution)
120 Операция — P_FINISH
122 Записывает в *(bool*)RESULT_PARAM значение false
124 Если (!OutputStructProperty || !OutputStructProperty->Struct || !OutputStructAddress)
126   Вызывает FBlueprintCoreDelegates::ThrowScriptException(P_THIS, Stack, FBlueprintExceptionInfo(EBlueprintExceptionType::AbortExecution , LOCTEXT("InvalidOutputStructWarning", "Failed to resolve the Output Data on 'Finish Event'")))
129   Вызывает P_THIS->Fail()
130   Завершает вызов без значения
133 Если (P_THIS->OutputPin.Struct != OutputStructProperty->Struct)
135   Вызывает P_THIS->Fail()
136   Завершает вызов без значения
139 Операция — P_NATIVE_BEGIN
141 Если (TSharedPtr<FDataLinkExecutor> Executor = P_THIS->ExecutorWeak.Pin())
143   Объявляет — const FDataLinkNodeInstance& NodeInstance = Executor->GetNodeInstance(P_THIS->Node);
145   Объявляет — const FDataLinkOutputDataViewer& OutputDataViewer = NodeInstance.GetOutputDataViewer();
147   Объявляет — const FStructView OutputDataView = NodeInstance.GetOutputDataViewer().Find(P_THIS->OutputPin.Name, P_THIS->OutputPin.Struct);
148   Если (OutputDataView.IsValid())
150     Вызывает OutputStructProperty->Struct->CopyScriptStruct(OutputDataView.GetMemory(), OutputStructAddress)
152     Если (bPersistExecution)
154       Вызывает Executor->NextPersist(P_THIS->Node)
156     Иначе
158       Вызывает Executor->Next(P_THIS->Node)
161     Записывает в *(bool*)RESULT_PARAM значение true
163   Иначе
165     Вызывает Executor->Fail(P_THIS->Node)
169 Операция — P_NATIVE_END
```

<a id="sym-874874"></a>

## DEFINE_FUNCTION

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/Nodes/Script/DataLinkScriptNode.cpp, строка 172 · function

```
DEFINE_FUNCTION(UDataLinkScriptNode::execGetInputDataWildcard)
```

AST · строки 172–209

```
174 Записывает в Stack.MostRecentPropertyAddress значение nullptr
175 Записывает в Stack.MostRecentPropertyContainer значение nullptr
176 Вызывает Stack.StepCompiledIn<FStructProperty>(nullptr)
178 Объявляет — const FStructProperty* InputStructProperty = CastField<FStructProperty>(Stack.MostRecentProperty);
179 Объявляет — void* InputStructAddress = Stack.MostRecentPropertyAddress;
181 Вызывает P_GET_PROPERTY(FNameProperty, InputName)
183 Операция — P_FINISH
185 Записывает в *(bool*)RESULT_PARAM значение false
187 Если (!InputStructProperty || !InputStructProperty->Struct || !InputStructAddress)
189   Вызывает FBlueprintCoreDelegates::ThrowScriptException(P_THIS, Stack, FBlueprintExceptionInfo(EBlueprintExceptionType::AbortExecution , LOCTEXT("InvalidInputStructWarning", "Failed to resolve the Input Data on 'Get Input Data'")))
191   Завершает вызов без значения
194 Операция — P_NATIVE_BEGIN
196 Если (TSharedPtr<FDataLinkExecutor> Executor = P_THIS->ExecutorWeak.Pin())
198   Объявляет — const FDataLinkInputDataViewer& InputDataViewer = Executor->GetNodeInstance(P_THIS->Node).GetInputDataViewer();
199   Объявляет — const FConstStructView InputDataView = InputDataViewer.Find(InputName);
201   Если (InputDataView.IsValid() && InputDataView.GetScriptStruct() == InputStructProperty->Struct)
203     Вызывает InputStructProperty->Struct->CopyScriptStruct(InputStructAddress, InputDataView.GetMemory())
204     Записывает в *(bool*)RESULT_PARAM значение true
208 Операция — P_NATIVE_END
```

<a id="sym-874875"></a>

## UDataLinkScriptNodeWrapper::UDataLinkScriptNodeWrapper

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/Nodes/Script/DataLinkScriptNodeWrapper.cpp, строка 13 · function

```
UDataLinkScriptNodeWrapper::UDataLinkScriptNodeWrapper()
```

AST · строки 13–16

```
15 Записывает в InstanceStruct значение FDataLinkScriptNodeInstance::StaticStruct()
```

<a id="sym-874876"></a>

## UDataLinkScriptNodeWrapper::SetNodeClass

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/Nodes/Script/DataLinkScriptNodeWrapper.cpp, строка 18 · function

```
void UDataLinkScriptNodeWrapper::SetNodeClass(TSubclassOf<UDataLinkScriptNode> InNodeClass)
```

AST · строки 18–27

```
20 Записывает в NodeClass значение InNodeClass
22 Объявляет — UObject* Node = TemplateNode;
23 Если (UE::DataLink::ReplaceObject(Node, this, InNodeClass))
25   Записывает в TemplateNode значение Cast<UDataLinkScriptNode>(Node)
```

<a id="sym-874877"></a>

## UDataLinkScriptNodeWrapper::OnBuildMetadata

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/Nodes/Script/DataLinkScriptNodeWrapper.cpp, строка 30 · function

```
void UDataLinkScriptNodeWrapper::OnBuildMetadata(FDataLinkNodeMetadata & Metadata) const
```

AST · строки 30–40

```
32 Вызывает Super::OnBuildMetadata(Metadata)
34 Если (NodeClass)
36   Вызывает Metadata .SetDisplayName(NodeClass->GetDisplayNameText()) .SetTooltipText(NodeClass->GetToolTipText())
```

<a id="sym-874878"></a>

## UDataLinkScriptNodeWrapper::OnBuildPins

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/Nodes/Script/DataLinkScriptNodeWrapper.cpp, строка 43 · function

```
void UDataLinkScriptNodeWrapper::OnBuildPins(FDataLinkPinBuilder & Inputs,FDataLinkPinBuilder & Outputs) const
```

AST · строки 43–60

```
45 Вызывает Super::OnBuildPins(Inputs, Outputs)
47 Если (TemplateNode)
49   Вызывает Inputs.AddCapacity(TemplateNode->InputPins.Num())
51   Перебор — for (const FDataLinkScriptPin& Pin : TemplateNode->InputPins)
53     Вызывает Inputs.Add(Pin.Name) .SetStruct(Pin.Struct)
57   Вызывает Outputs.Add(TemplateNode->OutputPin.Name) .SetStruct(TemplateNode->OutputPin.Struct)
```

<a id="sym-874879"></a>

## UDataLinkScriptNodeWrapper::OnExecute

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/Nodes/Script/DataLinkScriptNodeWrapper.cpp, строка 62 · function

```
EDataLinkExecutionReply UDataLinkScriptNodeWrapper::OnExecute(FDataLinkExecutor & InExecutor) const
```

AST · строки 62–76

```
64 Если (!NodeClass)
66   Возвращает EDataLinkExecutionReply::Unhandled
69 Объявляет — FDataLinkNodeInstance& NodeInstance = InExecutor.GetNodeInstanceMutable(this);
71 Объявляет — FDataLinkScriptNodeInstance& Instance = NodeInstance.GetInstanceDataMutable().Get<FDataLinkScriptNodeInstance>();
72 Записывает в Instance.Node значение NewObject<UDataLinkScriptNode>(GetTransientPackage(), NodeClass, NAME_None, RF_Transient, TemplateNode)
73 Вызывает Instance.Node->Execute(this, InExecutor)
75 Возвращает EDataLinkExecutionReply::Handled
```

<a id="sym-874880"></a>

## UDataLinkScriptNodeWrapper::OnStop

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/Nodes/Script/DataLinkScriptNodeWrapper.cpp, строка 78 · function

```
void UDataLinkScriptNodeWrapper::OnStop(const FDataLinkExecutor & InExecutor) const
```

AST · строки 78–92

```
80 Если (!NodeClass)
82   Завершает вызов без значения
85 Объявляет — const FDataLinkNodeInstance& NodeInstance = InExecutor.GetNodeInstance(this);
87 Объявляет — const FDataLinkScriptNodeInstance& Instance = NodeInstance.GetInstanceData().Get<const FDataLinkScriptNodeInstance>();
88 Если (Instance.Node)
90   Вызывает Instance.Node->Stop()
```

<a id="sym-874881"></a>

## UDataLinkScriptNodeWrapper::GetDefaultNode

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/Nodes/Script/DataLinkScriptNodeWrapper.cpp, строка 94 · function

```
UDataLinkScriptNode * UDataLinkScriptNodeWrapper::GetDefaultNode() const
```

AST · строки 94–101

```
96 Если (NodeClass)
98   Возвращает NodeClass->GetDefaultObject<UDataLinkScriptNode>()
100 Возвращает nullptr
```

<a id="sym-874882"></a>

## UDataLinkNodeStringBuilder::OnBuildPins

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/Nodes/String/DataLinkNodeStringBuilder.cpp, строка 10 · function

```
void UDataLinkNodeStringBuilder::OnBuildPins(FDataLinkPinBuilder & Inputs,FDataLinkPinBuilder & Outputs) const
```

AST · строки 10–17

```
12 Вызывает FDataLinkStringBuilder(Segments, Tokens) .BuildInputPins(Inputs)
15 Вызывает Outputs.Add(UE::DataLink::OutputDefault) .SetStruct<FDataLinkString>()
```

<a id="sym-874883"></a>

## UDataLinkNodeStringBuilder::OnExecute

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/Nodes/String/DataLinkNodeStringBuilder.cpp, строка 19 · function

```
EDataLinkExecutionReply UDataLinkNodeStringBuilder::OnExecute(FDataLinkExecutor & InExecutor) const
```

AST · строки 19–38

```
21 Объявляет — const FDataLinkNodeInstance& NodeInstance = InExecutor.GetNodeInstance(this);
23 Объявляет — const FDataLinkOutputDataViewer& OutputDataViewer = NodeInstance.GetOutputDataViewer();
25 Объявляет — FDataLinkString& OutputString = OutputDataViewer.Get<FDataLinkString>(UE::DataLink::OutputDefault);
27 Объявляет — const FDataLinkStringBuilder StringBuilder(Segments, Tokens);
28 Если (StringBuilder.BuildString(NodeInstance.GetInputDataViewer(), OutputString.Value))
30   Вызывает InExecutor.Next(this)
32 Иначе
34   Вызывает InExecutor.Fail(this)
37 Возвращает EDataLinkExecutionReply::Handled
```

<a id="sym-874884"></a>

## UDataLinkNodeStringBuilder::PostEditChangeProperty

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/Nodes/String/DataLinkNodeStringBuilder.cpp, строка 41 · function

```
void UDataLinkNodeStringBuilder::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 41–49

```
43 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
45 Если (InPropertyChangedEvent.GetMemberPropertyName() == GET_MEMBER_NAME_CHECKED(UDataLinkNodeStringBuilder, Segments))
47   Вызывает FDataLinkStringBuilder::GatherTokens(Segments, Tokens)
```

<a id="sym-874885"></a>

## UE::DataLink::Private::FindCaptureGroups

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/Nodes/String/DataLinkReplaceString.cpp, строка 19 · function

```
TArray<int32,FCaptureGroupAllocator> UE::DataLink::Private::FindCaptureGroups(const FString & InString)
```

AST · строки 19–40

```
21 Объявляет — TArray<int32, FCaptureGroupAllocator> Groups;
22 Объявляет — static const FRegexPattern GroupPattern(TEXT("\\$(\\d+)"));
24 Объявляет — FRegexMatcher GroupMatcher(GroupPattern, InString);
25 Цикл с условием — while (GroupMatcher.FindNext())
27   Объявляет — const FString GroupString = *GroupMatcher.GetCaptureGroup(1);
29   Объявляет — FString::ElementType* End = nullptr;
30   Объявляет — const int32 GroupNumber = FCString::Strtoi(*GroupString, &End, /*Base*/10);
33   Если (GroupNumber >= 0 && End == (*GroupString + GroupString.Len()))
35     Вызывает Groups.AddUnique(GroupNumber)
39 Возвращает Groups
```

<a id="sym-874886"></a>

## UE::DataLink::Private::RegexReplace

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/Nodes/String/DataLinkReplaceString.cpp, строка 42 · function

```
FString UE::DataLink::Private::RegexReplace(const FString & InString,const FDataLinkReplaceStringEntry & InReplaceEntry)
```

AST · строки 42–91

```
44 Если (InString.IsEmpty())
46   Возвращает FString()
49 Объявляет — FRegexMatcher Matcher(FRegexPattern(InReplaceEntry.Pattern), InString);
51 Объявляет — const TArray<int32, FCaptureGroupAllocator> CaptureGroups = FindCaptureGroups(InReplaceEntry.Replacement);
53 Объявляет — FString Result;
56 Объявляет — int32 FirstUnprocessedIndex = 0;
58 Цикл с условием — while (Matcher.FindNext())
60   Объявляет — const int32 MatchBegin = Matcher.GetMatchBeginning();
61   Объявляет — const int32 MatchEnd = Matcher.GetMatchEnding();
64   Если (FirstUnprocessedIndex < MatchBegin)
66     Обновляет Result операцией += с InString.Mid(FirstUnprocessedIndex, MatchBegin - FirstUnprocessedIndex)
70   Записывает в FirstUnprocessedIndex значение MatchEnd
72   Объявляет — FString Replacement = InReplaceEntry.Replacement;
73   Перебор — for (int32 CaptureGroup : CaptureGroups)
75     Если (Matcher.GetCaptureGroupBeginning(CaptureGroup) != INDEX_NONE)
77       Вызывает Replacement.ReplaceInline(*FString::Printf(TEXT("$%i"), CaptureGroup), *Matcher.GetCaptureGroup(CaptureGroup))
81   Обновляет Result операцией += с MoveTemp(Replacement)
85 Если (FirstUnprocessedIndex < InString.Len())
87   Обновляет Result операцией += с InString.RightChop(FirstUnprocessedIndex)
90 Возвращает Result
```

<a id="sym-874887"></a>

## UDataLinkReplaceString::OnBuildPins

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/Nodes/String/DataLinkReplaceString.cpp, строка 95 · function

```
void UDataLinkReplaceString::OnBuildPins(FDataLinkPinBuilder & Inputs,FDataLinkPinBuilder & Outputs) const
```

AST · строки 95–110

```
97 Вызывает Super::OnBuildPins(Inputs, Outputs)
99 Вызывает Inputs.Add(UE::DataLink::InputDefault) .SetDisplayName(LOCTEXT("InputStringDisplayName", "Input String")) .SetStruct<FDataLinkString>()
103 Вызывает Inputs.Add(UE::DataLink::InputReplaceSettings) .SetDisplayName(LOCTEXT("ReplaceSettingsDisplayName", "Replace Settings")) .SetStruct<FDataLinkReplaceStringSettings>()
107 Вызывает Outputs.Add(UE::DataLink::OutputDefault) .SetDisplayName(LOCTEXT("OutputDisplayName", "Output")) .SetStruct<FDataLinkString>()
```

<a id="sym-874888"></a>

## UDataLinkReplaceString::OnExecute

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/Nodes/String/DataLinkReplaceString.cpp, строка 112 · function

```
EDataLinkExecutionReply UDataLinkReplaceString::OnExecute(FDataLinkExecutor & InExecutor) const
```

AST · строки 112–131

```
114 Объявляет — const FDataLinkNodeInstance& NodeInstance = InExecutor.GetNodeInstance(this);
116 Объявляет — const FDataLinkInputDataViewer& InputDataViewer = NodeInstance.GetInputDataViewer();
117 Объявляет — const FDataLinkOutputDataViewer& OutputDataViewer = NodeInstance.GetOutputDataViewer();
119 Объявляет — const FDataLinkReplaceStringSettings& ReplaceSettings = InputDataViewer.Get<FDataLinkReplaceStringSettings>(UE::DataLink::InputReplaceSettings);
121 Объявляет — FString& Result = OutputDataViewer.Get<FDataLinkString>(UE::DataLink::OutputDefault).Value;
122 Записывает в Result значение InputDataViewer.Get<FDataLinkString>(UE::DataLink::InputDefault).Value
124 Перебор — for (const FDataLinkReplaceStringEntry& ReplaceEntry : ReplaceSettings.ReplaceEntries)
126   Записывает в Result значение UE::DataLink::Private::RegexReplace(Result, ReplaceEntry)
129 Вызывает InExecutor.Next(this)
130 Возвращает EDataLinkExecutionReply::Handled
```

<a id="sym-874889"></a>

## UE::DataLink::Private::TryGetTokenName

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/Nodes/String/DataLinkStringBuilder.cpp, строка 11 · function

```
FStringView UE::DataLink::Private::TryGetTokenName(const FStringView InString)
```

AST · строки 11–22

```
14 Если (InString.Len() > 2 && InString.StartsWith(TEXT("{")) && InString.EndsWith(TEXT("}")))
19   Возвращает InString.Mid(1, InString.Len() - 2)
21 Возвращает FStringView()
```

<a id="sym-874890"></a>

## FDataLinkStringBuilder::BuildString

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/Nodes/String/DataLinkStringBuilder.cpp, строка 25 · function

```
bool FDataLinkStringBuilder::BuildString(const FDataLinkInputDataViewer & InTokenValues,FString & InOutResult) const
```

AST · строки 25–48

```
27 Если (InTokenValues.Num() != Tokens.Num())
29   Возвращает false
32 Объявляет — int32 ResultStringLength = 0;
33 Вызывает ForEachResolvedSegment(InTokenValues, [&ResultStringLength](FStringView InResolvedSegment) { ResultStringLength += InResolvedSegment.Len(); })
39 Вызывает InOutResult.Reset(ResultStringLength)
41 Вызывает ForEachResolvedSegment(InTokenValues, [&InOutResult](FStringView InResolvedSegment) { InOutResult += InResolvedSegment; })
47 Возвращает true
```

<a id="sym-874891"></a>

## FDataLinkStringBuilder::BuildString::__anon3ac042100102

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/Nodes/String/DataLinkStringBuilder.cpp, строка 35 · function

```
FDataLinkStringBuilder::BuildString::__anon3ac042100102(FStringView InResolvedSegment)
```

Лямбда AST · строки 35–37

```
34 Захват лямбды — [&ResultStringLength]
36 Обновляет ResultStringLength операцией += с InResolvedSegment.Len()
```

<a id="sym-874892"></a>

## FDataLinkStringBuilder::BuildString::__anon3ac042100202

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/Nodes/String/DataLinkStringBuilder.cpp, строка 43 · function

```
FDataLinkStringBuilder::BuildString::__anon3ac042100202(FStringView InResolvedSegment)
```

Лямбда AST · строки 43–45

```
42 Захват лямбды — [&InOutResult]
44 Обновляет InOutResult операцией += с InResolvedSegment
```

<a id="sym-874893"></a>

## FDataLinkStringBuilder::BuildInputPins

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/Nodes/String/DataLinkStringBuilder.cpp, строка 50 · function

```
void FDataLinkStringBuilder::BuildInputPins(FDataLinkPinBuilder & Inputs) const
```

AST · строки 50–59

```
52 Вызывает Inputs.AddCapacity(Tokens.Num())
54 Перебор — for (const FDataLinkStringBuilderToken& Token : Tokens)
56   Вызывает Inputs.Add(Token.Name) .SetStruct<FDataLinkString>()
```

<a id="sym-874894"></a>

## FDataLinkStringBuilder::GatherTokens

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/Nodes/String/DataLinkStringBuilder.cpp, строка 61 · function

```
void FDataLinkStringBuilder::GatherTokens(TConstArrayView<FString> InSegments,TArray<FDataLinkStringBuilderToken> & OutTokens)
```

AST · строки 61–93

```
64 Объявляет — TMap<FStringView, int32> TokenIndexMap;
65 Вызывает TokenIndexMap.Reserve(OutTokens.Num())
67 Вызывает OutTokens.Reset()
69 Цикл — for (int32 SegmentIndex = 0; SegmentIndex < InSegments.Num(); ++SegmentIndex)
71   Объявляет — const FStringView TokenName = UE::DataLink::Private::TryGetTokenName(InSegments[SegmentIndex]);
72   Если (TokenName.IsEmpty())
74     Переходит к следующей итерации — continue;
77   Если (int32* ExistingTokenIndex = TokenIndexMap.Find(TokenName))
79     Объявляет — FDataLinkStringBuilderToken& Token = OutTokens[*ExistingTokenIndex];
80     Вызывает checkSlow(Token.Name == TokenName)
81     Вызывает Token.Indices.Add(SegmentIndex)
83   Иначе
85     Объявляет — const int32 TokenIndex = OutTokens.AddDefaulted();
86     Вызывает TokenIndexMap.Add(TokenName, TokenIndex)
88     Объявляет — FDataLinkStringBuilderToken& Token = OutTokens[TokenIndex];
89     Записывает в Token.Name значение FName(TokenName)
90     Вызывает Token.Indices.Add(SegmentIndex)
```

<a id="sym-874895"></a>

## FDataLinkStringBuilder::ForEachResolvedSegment

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/Nodes/String/DataLinkStringBuilder.cpp, строка 95 · function

```
void FDataLinkStringBuilder::ForEachResolvedSegment(const FDataLinkInputDataViewer & InTokenValues,TFunctionRef<void (FStringView InResolvedSegment)> InFunction) const
```

AST · строки 95–117

```
98 Вызывает check(Tokens.Num() == InTokenValues.Num())
100 Цикл — for (int32 SegmentIndex = 0; SegmentIndex < Segments.Num(); ++SegmentIndex)
102   Объявляет — const FDataLinkStringBuilderToken* Token = Tokens.FindByPredicate( [SegmentIndex](const FDataLinkStringBuilderToken& InToken)->bool { return InToken.Indices.Contains(SegmentIndex); });
108   Если (Token)
110     Вызывает InFunction(InTokenValues.Get<FDataLinkString>(Token->Name).Value)
112   Иначе
114     Вызывает InFunction(Segments[SegmentIndex])
```

<a id="sym-874896"></a>

## FDataLinkStringBuilder::ForEachResolvedSegment::__anon3ac042100302

Plugins/VirtualProduction/DataLink/Source/DataLink/Private/Nodes/String/DataLinkStringBuilder.cpp, строка 104 · function

```
bool FDataLinkStringBuilder::ForEachResolvedSegment::__anon3ac042100302(const FDataLinkStringBuilderToken& InToken)
```

Лямбда AST · строки 104–106

```
103 Захват лямбды — [SegmentIndex]
105 Возвращает InToken.Indices.Contains(SegmentIndex)
```

<a id="sym-874897"></a>

## GetTypeHash

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkCoreTypes.h, строка 13 · function

```
uint32 GetTypeHash(const FDataLinkString & InString)
```

Возвращает результат GetTypeHash с аргументами InString.Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–16

```
15 Возвращает GetTypeHash(InString.Value)
```

<a id="sym-874898"></a>

## FDataLinkString::operator ==

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkCoreTypes.h, строка 18 · function

```
bool FDataLinkString::operator ==(const FDataLinkString & InString) const
```

Результат определяет оператор == для левого операнда Value и правого операнда InString.Value.

AST · строки 18–21

```
20 Возвращает Value == InString.Value
```

<a id="sym-874899"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkDelegates.h, строка 20 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnDataLinkOutputData,const FDataLinkExecutor &,FConstStructView)
```

Явное объявление · строки 20–20

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnDataLinkOutputData,const FDataLinkExecutor &,FConstStructView). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-874900"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkDelegates.h, строка 21 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnDataLinkExecutionFinished,const FDataLinkExecutor &,EDataLinkExecutionResult)
```

Явное объявление · строки 21–21

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnDataLinkExecutionFinished,const FDataLinkExecutor &,EDataLinkExecutionResult). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-874901"></a>

## UE::DataLink::DECLARE_DELEGATE_RetVal_OneParam

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkDelegates.h, строка 25 · prototype

```
UE::DataLink::DECLARE_DELEGATE_RetVal_OneParam(EGraphCompileStatus,FOnRequestGraphCompilation,UDataLinkGraph *)
```

Явное объявление · строки 25–25

```
Объявляет одноадресный делегат. Аргументы объявления — (EGraphCompileStatus,FOnRequestGraphCompilation,UDataLinkGraph *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-874902"></a>

## FDataLinkExecutor::FPrivateToken::FPrivateToken

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkExecutor.h, строка 27 · prototype

```
FDataLinkExecutor::FPrivateToken::FPrivateToken()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-874903"></a>

## FDataLinkExecutor::Create

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkExecutor.h, строка 30 · prototype

```
TSharedPtr<FDataLinkExecutor> FDataLinkExecutor::Create(FDataLinkExecutorArguments && InArgs)
```

[Разбор связанной реализации](symbols-0875.md#sym-874747)

<a id="sym-874904"></a>

## FDataLinkExecutor::FDataLinkExecutor

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkExecutor.h, строка 32 · prototype

```
FDataLinkExecutor::FDataLinkExecutor(FPrivateToken)
```

[Разбор связанной реализации](symbols-0875.md#sym-874749)

<a id="sym-874905"></a>

## FDataLinkExecutor::GetExecutorId

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkExecutor.h, строка 37 · prototype

```
const FGuid & FDataLinkExecutor::GetExecutorId() const
```

[Разбор связанной реализации](symbols-0875.md#sym-874751)

Комментарий исходника

```
Gets the unique identifier for this Executor
```

<a id="sym-874906"></a>

## FDataLinkExecutor::GetContextName

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkExecutor.h, строка 44 · prototype

```
FStringView FDataLinkExecutor::GetContextName() const
```

[Разбор связанной реализации](symbols-0875.md#sym-874752)

Комментарий исходника

```
Gets a brief description of the context for debugging purposes.
Returns a valid context name when WITH_DATALINK_CONTEXT is true.
Note: WITH_DATALINK_CONTEXT is true in builds with logging enabled.
```

<a id="sym-874907"></a>

## FDataLinkExecutor::GetContextObject

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkExecutor.h, строка 47 · prototype

```
UObject * FDataLinkExecutor::GetContextObject() const
```

[Разбор связанной реализации](symbols-0875.md#sym-874753)

Комментарий исходника

```
Gets the object that is responsible for this execution
```

<a id="sym-874908"></a>

## FDataLinkExecutor::IsRunning

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkExecutor.h, строка 49 · function

```
bool FDataLinkExecutor::IsRunning() const
```

AST · строки 49–52

```
51 Возвращает bRunning
```

<a id="sym-874909"></a>

## FDataLinkExecutor::Run

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkExecutor.h, строка 55 · prototype

```
void FDataLinkExecutor::Run()
```

[Разбор связанной реализации](symbols-0875.md#sym-874756)

Комментарий исходника

```
Called to start the graph execution
```

<a id="sym-874910"></a>

## FDataLinkExecutor::Stop

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkExecutor.h, строка 58 · prototype

```
void FDataLinkExecutor::Stop(EDataLinkExecutionResult InExecutionResult=EDataLinkExecutionResult::Succeeded)
```

[Разбор связанной реализации](symbols-0875.md#sym-874757)

Комментарий исходника

```
Called to stop graph execution
```

<a id="sym-874911"></a>

## FDataLinkExecutor::GetNodeInstance

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkExecutor.h, строка 61 · prototype

```
const FDataLinkNodeInstance & FDataLinkExecutor::GetNodeInstance(const UDataLinkNode * InNode) const
```

[Разбор связанной реализации](symbols-0875.md#sym-874758)

Комментарий исходника

```
Retrieves the node instance data of this execution for the given node
```

<a id="sym-874912"></a>

## FDataLinkExecutor::GetNodeInstanceMutable

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkExecutor.h, строка 64 · prototype

```
FDataLinkNodeInstance & FDataLinkExecutor::GetNodeInstanceMutable(const UDataLinkNode * InNode)
```

[Разбор связанной реализации](symbols-0875.md#sym-874759)

Комментарий исходника

```
Retrieves the node instance data (mutable) of this execution for the given node
```

<a id="sym-874913"></a>

## FDataLinkExecutor::FindNodeInstanceMutable

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkExecutor.h, строка 67 · prototype

```
FDataLinkNodeInstance * FDataLinkExecutor::FindNodeInstanceMutable(const UDataLinkNode * InNode)
```

[Разбор связанной реализации](symbols-0875.md#sym-874760)

Комментарий исходника

```
Finds the node instance data (mutable) of this execution for the given node, or null if already removed
```

<a id="sym-874914"></a>

## FDataLinkExecutor::Next

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkExecutor.h, строка 74 · prototype

```
void FDataLinkExecutor::Next(const UDataLinkNode * InNode)
```

[Разбор связанной реализации](symbols-0875.md#sym-874761)

Комментарий исходника

```
Called when a node has received data successfully and is ready to pass it to the next node
If this is called from the output node, it will broadcast this data to the listeners instead
@param InNode the node that received this data
```

<a id="sym-874915"></a>

## FDataLinkExecutor::NextPersist

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkExecutor.h, строка 82 · prototype

```
void FDataLinkExecutor::NextPersist(const UDataLinkNode * InNode)
```

[Разбор связанной реализации](symbols-0875.md#sym-874762)

Комментарий исходника

```
Used by Nodes that keep receiving data (instead of being a one-off) to keep execution active.
Called when a node has received data successfully and is ready to pass it to the next node
If this is called from the output node, it will broadcast this data to the listeners instead.
@param InNode the node that received this data
```

<a id="sym-874916"></a>

## FDataLinkExecutor::Fail

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkExecutor.h, строка 89 · prototype

```
void FDataLinkExecutor::Fail(const UDataLinkNode * InNode)
```

[Разбор связанной реализации](symbols-0875.md#sym-874763)

Комментарий исходника

```
Called when a node has failed to receive data and produce a valid output
This stops the entire graph execution
@param InNode the node that failed
```

<a id="sym-874917"></a>

## FDataLinkExecutor::ValidateRun

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkExecutor.h, строка 93 · prototype

```
bool FDataLinkExecutor::ValidateRun()
```

[Разбор связанной реализации](symbols-0875.md#sym-874764)

Комментарий исходника

```
Called when running to ensure all the parameters are properly set. Returns true if run can be done, false otherwise
```

<a id="sym-874918"></a>

## FDataLinkExecutor::ValidateGraphOutputNode

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkExecutor.h, строка 96 · prototype

```
bool FDataLinkExecutor::ValidateGraphOutputNode()
```

[Разбор связанной реализации](symbols-0875.md#sym-874766)

Комментарий исходника

```
Called to ensure the graph's output node is in a valid state. Returns true if run can be done, false otherwise
```

<a id="sym-874919"></a>

## FDataLinkExecutor::ValidateInputPins

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkExecutor.h, строка 99 · prototype

```
bool FDataLinkExecutor::ValidateInputPins(TConstArrayView<FDataLinkPinReference> InInputPins,TConstArrayView<FConstStructView> InInputDataViews) const
```

[Разбор связанной реализации](symbols-0875.md#sym-874767)

Комментарий исходника

```
Called in Pin execution to make sure the pins and data views match in compatibility
```

<a id="sym-874920"></a>

## FDataLinkExecutor::ExecuteEntryNodes

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkExecutor.h, строка 102 · prototype

```
bool FDataLinkExecutor::ExecuteEntryNodes()
```

[Разбор связанной реализации](symbols-0875.md#sym-874768)

Комментарий исходника

```
Called to execute the graph's input nodes
```

<a id="sym-874921"></a>

## FDataLinkExecutor::ExecuteInputPins

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkExecutor.h, строка 111 · prototype

```
bool FDataLinkExecutor::ExecuteInputPins(TConstArrayView<FDataLinkPinReference> InInputPins,TConstArrayView<FConstStructView> InInputDataViews,uint16 * OutNodesExecuted=nullptr)
```

[Разбор связанной реализации](symbols-0875.md#sym-874769)

Комментарий исходника

```
Called to execute the given input pins with the input data
@param InInputPins the input pins to execute (can belong to different nodes)
@param InInputDataViews the matching data views for each input pin
@param OutNodesExecuted the number of nodes that got executed
@return true if the input pins were processed without error
```

<a id="sym-874922"></a>

## FDataLinkExecutor::ExecuteNode

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkExecutor.h, строка 113 · prototype

```
bool FDataLinkExecutor::ExecuteNode(const UDataLinkNode & InNode)
```

[Разбор связанной реализации](symbols-0875.md#sym-874771)

<a id="sym-874923"></a>

## FDataLinkExecutor::StopInternal

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkExecutor.h, строка 116 · prototype

```
void FDataLinkExecutor::StopInternal()
```

[Разбор связанной реализации](symbols-0875.md#sym-874772)

Комментарий исходника

```
Called to stop graph execution
```

<a id="sym-874924"></a>

## FDataLinkExecutor::FindOrAddNodeInstance

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkExecutor.h, строка 118 · prototype

```
FDataLinkNodeInstance & FDataLinkExecutor::FindOrAddNodeInstance(const UDataLinkNode * InNode)
```

[Разбор связанной реализации](symbols-0875.md#sym-874773)

<a id="sym-874925"></a>

## FDataLinkExecutor::ValidateNodeExecutionStatus

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkExecutor.h, строка 124 · prototype

```
bool FDataLinkExecutor::ValidateNodeExecutionStatus(const UDataLinkNode * InNode)
```

[Разбор связанной реализации](symbols-0875.md#sym-874774)

Комментарий исходника

```
Called when a node has executed and finished its logic.
Checks that the node instance is valid and executing
```

<a id="sym-874926"></a>

## FDataLinkExecutor::BroadcastFailure

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkExecutor.h, строка 127 · prototype

```
void FDataLinkExecutor::BroadcastFailure()
```

[Разбор связанной реализации](symbols-0875.md#sym-874775)

Комментарий исходника

```
Called when there was a failure in the graph execution
```

<a id="sym-874927"></a>

## FDataLinkExecutor::BroadcastOutputData

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkExecutor.h, строка 130 · prototype

```
void FDataLinkExecutor::BroadcastOutputData(FConstStructView InOutputData)
```

[Разбор связанной реализации](symbols-0875.md#sym-874776)

Комментарий исходника

```
Called when the entire graph execution has completed
```

<a id="sym-874928"></a>

## FDataLinkExecutor::GetReferencerName

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkExecutor.h, строка 133 · prototype

```
FString FDataLinkExecutor::GetReferencerName() const
```

[Разбор связанной реализации](symbols-0875.md#sym-874754)

Комментарий исходника

```
~ Begin FGCObject
```

<a id="sym-874929"></a>

## FDataLinkExecutor::AddReferencedObjects

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkExecutor.h, строка 134 · prototype

```
void FDataLinkExecutor::AddReferencedObjects(FReferenceCollector & InCollector)
```

[Разбор связанной реализации](symbols-0875.md#sym-874755)

<a id="sym-874930"></a>

## FDataLinkExecutorArguments::FDataLinkExecutorArguments

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkExecutorArguments.h, строка 19 · prototype

```
FDataLinkExecutorArguments::FDataLinkExecutorArguments(const FDataLinkInstance & InInstance)
```

[Разбор связанной реализации](symbols-0875.md#sym-874777)

<a id="sym-874931"></a>

## FDataLinkExecutorArguments::FDataLinkExecutorArguments

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkExecutorArguments.h, строка 21 · prototype

```
FDataLinkExecutorArguments::FDataLinkExecutorArguments(FDataLinkInstance && InInstance)
```

[Разбор связанной реализации](symbols-0875.md#sym-874778)

<a id="sym-874932"></a>

## FDataLinkExecutorArguments::SetContextName

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkExecutorArguments.h, строка 25 · prototype

```
FDataLinkExecutorArguments && FDataLinkExecutorArguments::SetContextName(const FString & InContextName)
```

[Разбор связанной реализации](symbols-0875.md#sym-874779)

Комментарий исходника

```
Added context information of the execution
```

<a id="sym-874933"></a>

## FDataLinkExecutorArguments::SetContextName

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkExecutorArguments.h, строка 27 · prototype

```
FDataLinkExecutorArguments && FDataLinkExecutorArguments::SetContextName(FString && InContextName)
```

[Разбор связанной реализации](symbols-0875.md#sym-874780)

Комментарий исходника

```
Added context information of the execution
```

<a id="sym-874934"></a>

## FDataLinkExecutorArguments::SetContextObject

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkExecutorArguments.h, строка 31 · prototype

```
FDataLinkExecutorArguments && FDataLinkExecutorArguments::SetContextObject(UObject * InContextObject)
```

[Разбор связанной реализации](symbols-0875.md#sym-874781)

Комментарий исходника

```
Sets the object responsible for this execution
```

<a id="sym-874935"></a>

## FDataLinkExecutorArguments::SetSink

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkExecutorArguments.h, строка 34 · prototype

```
FDataLinkExecutorArguments && FDataLinkExecutorArguments::SetSink(const TSharedPtr<FDataLinkSink> & InSink)
```

[Разбор связанной реализации](symbols-0875.md#sym-874782)

Комментарий исходника

```
Sets the Sink to use. If unset, the Executor will create its own temporary sink
```

<a id="sym-874936"></a>

## FDataLinkExecutorArguments::SetOutputProcessors

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkExecutorArguments.h, строка 37 · prototype

```
FDataLinkExecutorArguments && FDataLinkExecutorArguments::SetOutputProcessors(TConstArrayView<UDataLinkProcessor * > InOutputProcessors)
```

[Разбор связанной реализации](symbols-0875.md#sym-874783)

Комментарий исходника

```
Sets the output processors
```

<a id="sym-874937"></a>

## FDataLinkExecutorArguments::SetOnOutputData

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkExecutorArguments.h, строка 40 · prototype

```
FDataLinkExecutorArguments && FDataLinkExecutorArguments::SetOnOutputData(FOnDataLinkOutputData && InDelegate)
```

[Разбор связанной реализации](symbols-0875.md#sym-874784)

Комментарий исходника

```
The delegate to call when the execution outputs data
```

<a id="sym-874938"></a>

## FDataLinkExecutorArguments::SetOnFinished

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkExecutorArguments.h, строка 43 · prototype

```
FDataLinkExecutorArguments && FDataLinkExecutorArguments::SetOnFinished(FOnDataLinkExecutionFinished && InDelegate)
```

[Разбор связанной реализации](symbols-0875.md#sym-874785)

Комментарий исходника

```
The delegate to call when the execution finishes
```

<a id="sym-874939"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkExecutorObject.h, строка 14 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FReceiveDataLinkOutputData,FInstancedStruct,OutputData)
```

Явное объявление · строки 14–14

```
Объявляет многоадресный делегат. Аргументы объявления — (FReceiveDataLinkOutputData,FInstancedStruct,OutputData). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-874940"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkExecutorObject.h, строка 15 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FReceiveDataLinkExecutionFinished,EDataLinkExecutionResult,Result)
```

Явное объявление · строки 15–15

```
Объявляет многоадресный делегат. Аргументы объявления — (FReceiveDataLinkExecutionFinished,EDataLinkExecutionResult,Result). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-874941"></a>

## UDataLinkExecutorObject::IsRunning

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkExecutorObject.h, строка 25 · prototype

```
UE_API bool UDataLinkExecutorObject::IsRunning() const
```

[Разбор связанной реализации](symbols-0875.md#sym-874786)

Комментарий исходника

```
Returns whether there's an active data link execution happening
```

<a id="sym-874942"></a>

## UDataLinkExecutorObject::Run

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkExecutorObject.h, строка 29 · prototype

```
UE_API void UDataLinkExecutorObject::Run()
```

[Разбор связанной реализации](symbols-0875.md#sym-874787)

Комментарий исходника

```
Executes the Data Link Instance, stopping the existing active execution if any
```

<a id="sym-874943"></a>

## UDataLinkExecutorObject::Stop

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkExecutorObject.h, строка 33 · prototype

```
UE_API void UDataLinkExecutorObject::Stop()
```

[Разбор связанной реализации](symbols-0875.md#sym-874788)

Комментарий исходника

```
Stops an existing data link execution if active
```

<a id="sym-874944"></a>

## UDataLinkExecutorObject::NotifyOutputDataReceived

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkExecutorObject.h, строка 37 · prototype

```
void UDataLinkExecutorObject::NotifyOutputDataReceived(const FDataLinkExecutor & InExecutor,FConstStructView InOutputDataView)
```

[Разбор связанной реализации](symbols-0875.md#sym-874789)

Комментарий исходника

```
Called when data has been received. Calls the OnOutputData delegate
```

<a id="sym-874945"></a>

## UDataLinkExecutorObject::NotifyExecutionFinished

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkExecutorObject.h, строка 40 · prototype

```
void UDataLinkExecutorObject::NotifyExecutionFinished(const FDataLinkExecutor & InExecutor,EDataLinkExecutionResult InExecutionResult)
```

[Разбор связанной реализации](symbols-0875.md#sym-874790)

Комментарий исходника

```
Called when execution has finished. Calls the OnExecutionFinished delegate
```

<a id="sym-874946"></a>

## UDataLinkGraph::GetInputPinCount

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkGraph.h, строка 29 · prototype

```
UE_API int32 UDataLinkGraph::GetInputPinCount() const
```

[Разбор связанной реализации](symbols-0875.md#sym-874791)

Комментарий исходника

```
Counts the number of input pins within the input node list that are not linked to other nodes
```

<a id="sym-874947"></a>

## UDataLinkGraph::GetInputPins

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkGraph.h, строка 32 · prototype

```
UE_API TArray<FDataLinkPinReference> UDataLinkGraph::GetInputPins() const
```

[Разбор связанной реализации](symbols-0875.md#sym-874793)

Комментарий исходника

```
Retrieves the Input Pins from the input nodes that are not linked to other nodes
```

<a id="sym-874948"></a>

## UDataLinkGraph::ForEachInputPin

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkGraph.h, строка 35 · prototype

```
UE_API bool UDataLinkGraph::ForEachInputPin(TFunctionRef<bool (FDataLinkPinReference)> InFunction) const
```

[Разбор связанной реализации](symbols-0875.md#sym-874795)

Комментарий исходника

```
Iterates the input pins from the input nodes that are not linked to other nodes. These serve as the 'input pin' for the graph
```

<a id="sym-874949"></a>

## UDataLinkGraph::GetInputNodes

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkGraph.h, строка 37 · function

```
TConstArrayView<const UDataLinkNode * > UDataLinkGraph::GetInputNodes() const
```

AST · строки 37–40

```
39 Возвращает InputNodes
```

<a id="sym-874950"></a>

## UDataLinkGraph::GetOutputNode

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkGraph.h, строка 42 · function

```
const UDataLinkNode * UDataLinkGraph::GetOutputNode() const
```

AST · строки 42–45

```
44 Возвращает OutputNode
```

<a id="sym-874951"></a>

## UDataLinkGraph::GetOutputPinName

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkGraph.h, строка 47 · function

```
FName UDataLinkGraph::GetOutputPinName() const
```

AST · строки 47–50

```
49 Возвращает OutputPinName
```

<a id="sym-874952"></a>

## UDataLinkGraph::GetEdGraph

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkGraph.h, строка 53 · function

```
UEdGraph * UDataLinkGraph::GetEdGraph() const
```

AST · строки 53–56

```
55 Возвращает EdGraph
```

<a id="sym-874953"></a>

## UDataLinkGraph::OnGraphCompiled

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkGraph.h, строка 58 · function

```
TMulticastDelegateRegistration<void (UDataLinkGraph *)> & UDataLinkGraph::OnGraphCompiled()
```

Границы Ctags · строки 58–61

```
60 Возвращает OnGraphCompiledDelegate
```

<a id="sym-874954"></a>

## FDataLinkInputDataEntry::operator ==

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkInputDataViewer.h, строка 11 · function

```
bool FDataLinkInputDataEntry::operator ==(FName InInputName) const
```

Результат определяет оператор == для левого операнда Name и правого операнда InInputName.

AST · строки 11–14

```
13 Возвращает Name == InInputName
```

<a id="sym-874955"></a>

## FDataLinkInputDataEntry::ToDebugString

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkInputDataViewer.h, строка 17 · prototype

```
FString FDataLinkInputDataEntry::ToDebugString() const
```

[Разбор связанной реализации](symbols-0875.md#sym-874796)

Комментарий исходника

```
Converts the input data to a string for debugging purposes
```

<a id="sym-874956"></a>

## FDataLinkInputDataViewer::FDataLinkInputDataViewer

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkInputDataViewer.h, строка 33 · prototype

```
FDataLinkInputDataViewer::FDataLinkInputDataViewer(TConstArrayView<FDataLinkPin> InInputPins)
```

[Разбор связанной реализации](symbols-0875.md#sym-874797)

<a id="sym-874957"></a>

## FDataLinkInputDataViewer::Find

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkInputDataViewer.h, строка 35 · prototype

```
UE_API FConstStructView FDataLinkInputDataViewer::Find(FName InInputName) const
```

[Разбор связанной реализации](symbols-0875.md#sym-874798)

<a id="sym-874958"></a>

## FDataLinkInputDataViewer::Num

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkInputDataViewer.h, строка 37 · function

```
int32 FDataLinkInputDataViewer::Num() const
```

Возвращает результат DataEntries.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает DataEntries.Num()
```

<a id="sym-874959"></a>

## FDataLinkInputDataViewer::Get

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkInputDataViewer.h, строка 43 · function

```
const T & FDataLinkInputDataViewer::Get(FName InInputName) const
```

Границы Ctags · строки 43–46

```
45 Возвращает Find(InInputName).Get<const T>()
```

<a id="sym-874960"></a>

## FDataLinkInputDataViewer::GetDataEntries

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkInputDataViewer.h, строка 48 · prototype

```
TConstArrayView<FDataLinkInputDataEntry> FDataLinkInputDataViewer::GetDataEntries() const
```

[Разбор связанной реализации](symbols-0875.md#sym-874799)

<a id="sym-874961"></a>

## FDataLinkInputDataViewer::ToDebugString

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkInputDataViewer.h, строка 51 · prototype

```
UE_API FString FDataLinkInputDataViewer::ToDebugString() const
```

[Разбор связанной реализации](symbols-0875.md#sym-874800)

Комментарий исходника

```
Converts the output data to a string for debugging purposes
```

<a id="sym-874962"></a>

## FDataLinkInputDataViewer::HasInvalidDataEntry

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkInputDataViewer.h, строка 54 · prototype

```
bool FDataLinkInputDataViewer::HasInvalidDataEntry() const
```

[Разбор связанной реализации](symbols-0875.md#sym-874802)

<a id="sym-874963"></a>

## FDataLinkInputDataViewer::SetEntryData

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkInputDataViewer.h, строка 56 · prototype

```
void FDataLinkInputDataViewer::SetEntryData(const FDataLinkPin & InPin,FConstStructView InInputDataView)
```

[Разбор связанной реализации](symbols-0875.md#sym-874803)

<a id="sym-874964"></a>

## FDataLinkInputData::SerializeFromMismatchedTag

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkInstance.h, строка 19 · prototype

```
bool FDataLinkInputData::SerializeFromMismatchedTag(const FPropertyTag & InPropertyTag,FStructuredArchive::FSlot InSlot)
```

[Разбор связанной реализации](symbols-0875.md#sym-874804)

<a id="sym-874965"></a>

## FDataLinkInstance::GetInputDataViews

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkInstance.h, строка 46 · prototype

```
UE_API TArray<FConstStructView> FDataLinkInstance::GetInputDataViews() const
```

[Разбор связанной реализации](symbols-0875.md#sym-874805)

Комментарий исходника

```
Converts the Input Data into an array of Const Struct Views
```

<a id="sym-874966"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDataLink,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-874967"></a>

## UDataLinkNode::Execute

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkNode.h, строка 33 · prototype

```
void UDataLinkNode::Execute(FDataLinkExecutor & InExecutor) const
```

[Разбор связанной реализации](symbols-0875.md#sym-874807)

<a id="sym-874968"></a>

## UDataLinkNode::Stop

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkNode.h, строка 36 · prototype

```
void UDataLinkNode::Stop(const FDataLinkExecutor & InExecutor) const
```

[Разбор связанной реализации](symbols-0875.md#sym-874808)

Комментарий исходника

```
Called when the node is still executing and is forced to stop execution and clean up its resources
```

<a id="sym-874969"></a>

## UDataLinkNode::GetInputPins

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkNode.h, строка 38 · function

```
TConstArrayView<FDataLinkPin> UDataLinkNode::GetInputPins() const
```

AST · строки 38–41

```
40 Возвращает InputPins
```

<a id="sym-874970"></a>

## UDataLinkNode::GetOutputPins

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkNode.h, строка 43 · function

```
TConstArrayView<FDataLinkPin> UDataLinkNode::GetOutputPins() const
```

AST · строки 43–46

```
45 Возвращает OutputPins
```

<a id="sym-874971"></a>

## UDataLinkNode::GetInstanceStruct

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkNode.h, строка 48 · function

```
const UScriptStruct * UDataLinkNode::GetInstanceStruct() const
```

AST · строки 48–51

```
50 Возвращает InstanceStruct
```

<a id="sym-874972"></a>

## UDataLinkNode::FixupNode

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkNode.h, строка 55 · prototype

```
UE_API void UDataLinkNode::FixupNode()
```

[Разбор связанной реализации](symbols-0875.md#sym-874809)

Комментарий исходника

```
Called when the node has been compiled to fix data to be valid to use at runtime
```

<a id="sym-874973"></a>

## UDataLinkNode::BuildMetadata

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkNode.h, строка 56 · prototype

```
UE_API void UDataLinkNode::BuildMetadata(FDataLinkNodeMetadata & OutMetadata) const
```

[Разбор связанной реализации](symbols-0875.md#sym-874810)

<a id="sym-874974"></a>

## UDataLinkNode::BuildPins

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkNode.h, строка 59 · prototype

```
UE_API void UDataLinkNode::BuildPins(TArray<FDataLinkPin> & OutInputPins,TArray<FDataLinkPin> & OutOutputPins) const
```

[Разбор связанной реализации](symbols-0875.md#sym-874811)

<a id="sym-874975"></a>

## UDataLinkNode::OnFixupNode

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkNode.h, строка 63 · function

```
void UDataLinkNode::OnFixupNode()
```

AST · строки 63–65

```
64 Пустое тело функции.
```

<a id="sym-874976"></a>

## UDataLinkNode::OnBuildMetadata

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkNode.h, строка 68 · function

```
void UDataLinkNode::OnBuildMetadata(FDataLinkNodeMetadata & Metadata) const
```

AST · строки 68–70

```
69 Пустое тело функции.
```

<a id="sym-874977"></a>

## UDataLinkNode::OnBuildPins

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkNode.h, строка 74 · function

```
void UDataLinkNode::OnBuildPins(FDataLinkPinBuilder & Inputs,FDataLinkPinBuilder & Outputs) const
```

AST · строки 74–76

```
75 Пустое тело функции.
```

<a id="sym-874978"></a>

## UDataLinkNode::OnExecute

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkNode.h, строка 82 · function

```
EDataLinkExecutionReply UDataLinkNode::OnExecute(FDataLinkExecutor & InExecutor) const
```

AST · строки 82–85

```
84 Возвращает EDataLinkExecutionReply::Unhandled
```

<a id="sym-874979"></a>

## UDataLinkNode::OnStop

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkNode.h, строка 88 · function

```
void UDataLinkNode::OnStop(const FDataLinkExecutor & InExecutor) const
```

AST · строки 88–90

```
89 Пустое тело функции.
```

<a id="sym-874980"></a>

## FDataLinkNodeInstance::FDataLinkNodeInstance

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkNodeInstance.h, строка 23 · prototype

```
FDataLinkNodeInstance::FDataLinkNodeInstance(const UDataLinkNode & InNode)
```

[Разбор связанной реализации](symbols-0875.md#sym-874812)

<a id="sym-874981"></a>

## FDataLinkNodeInstance::AddReferencedObjects

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkNodeInstance.h, строка 25 · prototype

```
void FDataLinkNodeInstance::AddReferencedObjects(FReferenceCollector & InCollector)
```

[Разбор связанной реализации](symbols-0875.md#sym-874813)

<a id="sym-874982"></a>

## FDataLinkNodeInstance::GetInputDataViewer

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkNodeInstance.h, строка 27 · function

```
const FDataLinkInputDataViewer & FDataLinkNodeInstance::GetInputDataViewer() const
```

Границы Ctags · строки 27–30

```
29 Возвращает InputDataViewer
```

<a id="sym-874983"></a>

## FDataLinkNodeInstance::GetOutputDataViewer

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkNodeInstance.h, строка 32 · function

```
const FDataLinkOutputDataViewer & FDataLinkNodeInstance::GetOutputDataViewer() const
```

Границы Ctags · строки 32–35

```
34 Возвращает OutputDataViewer
```

<a id="sym-874984"></a>

## FDataLinkNodeInstance::GetInstanceData

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkNodeInstance.h, строка 37 · function

```
FConstStructView FDataLinkNodeInstance::GetInstanceData() const
```

AST · строки 37–40

```
39 Возвращает InstanceData
```

<a id="sym-874985"></a>

## FDataLinkNodeInstance::GetInstanceDataMutable

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkNodeInstance.h, строка 42 · function

```
FStructView FDataLinkNodeInstance::GetInstanceDataMutable()
```

AST · строки 42–45

```
44 Возвращает InstanceData
```

<a id="sym-874986"></a>

## FDataLinkNodeInstance::GetSinkKey

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkNodeInstance.h, строка 47 · function

```
const FDataLinkSinkKey & FDataLinkNodeInstance::GetSinkKey() const
```

Границы Ctags · строки 47–50

```
49 Возвращает SinkKey
```

<a id="sym-874987"></a>

## FDataLinkNodeMetadata::SetDisplayName

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkNodeMetadata.h, строка 13 · function

```
FDataLinkNodeMetadata & FDataLinkNodeMetadata::SetDisplayName(const FText & InDisplayName)
```

Границы Ctags · строки 13–17

```
15 Записывает в DisplayName значение InDisplayName
16 Возвращает *this
```

<a id="sym-874988"></a>

## FDataLinkNodeMetadata::SetTooltipText

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkNodeMetadata.h, строка 19 · function

```
FDataLinkNodeMetadata & FDataLinkNodeMetadata::SetTooltipText(const FText & InDescription)
```

Границы Ctags · строки 19–23

```
21 Записывает в TooltipText значение InDescription
22 Возвращает *this
```

<a id="sym-874989"></a>

## FDataLinkNodeMetadata::GetDisplayName

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkNodeMetadata.h, строка 25 · function

```
const FText & FDataLinkNodeMetadata::GetDisplayName() const
```

Границы Ctags · строки 25–28

```
27 Возвращает DisplayName
```

<a id="sym-874990"></a>

## FDataLinkNodeMetadata::GetTooltipText

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkNodeMetadata.h, строка 30 · function

```
const FText & FDataLinkNodeMetadata::GetTooltipText() const
```

Границы Ctags · строки 30–33

```
32 Возвращает TooltipText
```

<a id="sym-874991"></a>

## FDataLinkOutputDataEntry::operator ==

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkOutputDataViewer.h, строка 13 · function

```
bool FDataLinkOutputDataEntry::operator ==(FName InOutputName) const
```

Результат определяет оператор == для левого операнда Name и правого операнда InOutputName.

AST · строки 13–16

```
15 Возвращает Name == InOutputName
```

<a id="sym-874992"></a>

## FDataLinkOutputDataEntry::GetDataView

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkOutputDataViewer.h, строка 21 · prototype

```
FStructView FDataLinkOutputDataEntry::GetDataView(const UScriptStruct * InDesiredStruct) const
```

[Разбор связанной реализации](symbols-0875.md#sym-874814)

<a id="sym-874993"></a>

## FDataLinkOutputDataEntry::ToDebugString

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkOutputDataViewer.h, строка 24 · prototype

```
FString FDataLinkOutputDataEntry::ToDebugString() const
```

[Разбор связанной реализации](symbols-0875.md#sym-874815)

Комментарий исходника

```
Converts the output data to a string for debugging purposes
```

<a id="sym-874994"></a>

## FDataLinkOutputDataViewer::FDataLinkOutputDataViewer

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkOutputDataViewer.h, строка 34 · prototype

```
FDataLinkOutputDataViewer::FDataLinkOutputDataViewer(TConstArrayView<FDataLinkPin> InOutputPins)
```

[Разбор связанной реализации](symbols-0875.md#sym-874816)

<a id="sym-874995"></a>

## FDataLinkOutputDataViewer::Find

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkOutputDataViewer.h, строка 36 · prototype

```
UE_API FStructView FDataLinkOutputDataViewer::Find(FName InOutputName,const UScriptStruct * InDesiredStruct=nullptr) const
```

[Разбор связанной реализации](symbols-0875.md#sym-874817)

<a id="sym-874996"></a>

## FDataLinkOutputDataViewer::Num

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkOutputDataViewer.h, строка 38 · function

```
int32 FDataLinkOutputDataViewer::Num() const
```

Возвращает результат DataEntries.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает DataEntries.Num()
```

<a id="sym-874997"></a>

## FDataLinkOutputDataViewer::Get

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkOutputDataViewer.h, строка 44 · function

```
T & FDataLinkOutputDataViewer::Get(FName InOutputName) const
```

Границы Ctags · строки 44–47

```
46 Возвращает this->Find(InOutputName, T::StaticStruct()).template Get<T>()
```

<a id="sym-874998"></a>

## FDataLinkOutputDataViewer::ToDebugString

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkOutputDataViewer.h, строка 49 · prototype

```
UE_API FString FDataLinkOutputDataViewer::ToDebugString() const
```

[Разбор связанной реализации](symbols-0875.md#sym-874818)

<a id="sym-874999"></a>

## FDataLinkPin::FDataLinkPin

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkPin.h, строка 16 · prototype

```
FDataLinkPin::FDataLinkPin()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-875000"></a>

## FDataLinkPin::FDataLinkPin

Plugins/VirtualProduction/DataLink/Source/DataLink/Public/DataLinkPin.h, строка 18 · prototype

```
FDataLinkPin::FDataLinkPin(FName InPinName)
```

[Разбор связанной реализации](symbols-0875.md#sym-874820)

