# Записи 253001–254000

[По модулям](README.md) · [Предыдущий том](symbols-0253.md) · [Следующий том](symbols-0255.md)

<a id="sym-253001"></a>

## ULearningAgentsManager::AddAgent

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsManager.h, строка 64 · prototype

```
UE_API int32 ULearningAgentsManager::AddAgent(UObject * Agent)
```

[Разбор связанной реализации](symbols-0253.md#sym-252455)

Комментарий исходника

```
Adds the given object as an agent to the manager.
@param Agent The object to be added.
@return The agent's newly assigned id.
```

<a id="sym-253002"></a>

## ULearningAgentsManager::AddAgents

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsManager.h, строка 72 · prototype

```
UE_API void ULearningAgentsManager::AddAgents(TArray<int32> & OutAgentIds,const TArray<UObject * > & InAgents)
```

[Разбор связанной реализации](symbols-0253.md#sym-252456)

Комментарий исходника

```
Adds the given objects as an agents to the manager.
@param OutAgentIds The output newly assigned agent ids
@param InAgents The objects to be added.
```

<a id="sym-253003"></a>

## ULearningAgentsManager::RequestAddAgent

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsManager.h, строка 80 · prototype

```
UE_API void ULearningAgentsManager::RequestAddAgent(UObject * Agent)
```

[Разбор связанной реализации](symbols-0253.md#sym-252457)

Комментарий исходника

```
Schedules a task to add the given object as an agent to the manager, preventing synchronous mutations of agent arrays on the game thread.
@param Agent The object to be added.
@return The agent's newly assigned id.
```

<a id="sym-253004"></a>

## ULearningAgentsManager::RemoveAgent

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsManager.h, строка 89 · prototype

```
UE_API void ULearningAgentsManager::RemoveAgent(const int32 AgentId)
```

[Разбор связанной реализации](symbols-0253.md#sym-252459)

Комментарий исходника

```
Removes the agent with the given id from the manager.
@param AgentId The id of the agent to remove.
```

<a id="sym-253005"></a>

## ULearningAgentsManager::RemoveAgents

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsManager.h, строка 96 · prototype

```
UE_API void ULearningAgentsManager::RemoveAgents(const TArray<int32> & AgentIds)
```

[Разбор связанной реализации](symbols-0253.md#sym-252460)

Комментарий исходника

```
Removes the agents with the given ids from the manager.
@param AgentIds The ids of the agents to remove.
```

<a id="sym-253006"></a>

## ULearningAgentsManager::RemoveAllAgents

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsManager.h, строка 100 · prototype

```
UE_API void ULearningAgentsManager::RemoveAllAgents()
```

[Разбор связанной реализации](symbols-0253.md#sym-252461)

Комментарий исходника

```
Removes all agents from the manager.
```

<a id="sym-253007"></a>

## ULearningAgentsManager::RequestRemoveAgent

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsManager.h, строка 107 · prototype

```
UE_API void ULearningAgentsManager::RequestRemoveAgent(const int32 AgentId)
```

[Разбор связанной реализации](symbols-0253.md#sym-252462)

Комментарий исходника

```
Schedules a task to remove the agent with the given ID from the manager, preventing synchronous mutations of agent arrays on the game thread.
@param AgentId The id of the agent to remove.
```

<a id="sym-253008"></a>

## ULearningAgentsManager::ResetAgent

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsManager.h, строка 116 · prototype

```
UE_API void ULearningAgentsManager::ResetAgent(const int32 AgentId)
```

[Разбор связанной реализации](symbols-0253.md#sym-252464)

Комментарий исходника

```
Resets the agent with the given id on the manager. Used to tell components to reset any state associated with this agent.
@param AgentId The id of the agent to reset.
```

<a id="sym-253009"></a>

## ULearningAgentsManager::ResetAgents

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsManager.h, строка 123 · prototype

```
UE_API void ULearningAgentsManager::ResetAgents(const TArray<int32> & AgentIds)
```

[Разбор связанной реализации](symbols-0253.md#sym-252465)

Комментарий исходника

```
Resets the agents with the given ids on the manager. Used to tell components to reset any state associated with this agent.
@param AgentIds The ids of the agents to reset.
```

<a id="sym-253010"></a>

## ULearningAgentsManager::ResetAllAgents

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsManager.h, строка 127 · prototype

```
UE_API void ULearningAgentsManager::ResetAllAgents()
```

[Разбор связанной реализации](symbols-0253.md#sym-252466)

Комментарий исходника

```
Resets all the agents on the manager.
```

<a id="sym-253011"></a>

## ULearningAgentsManager::GetAgent

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsManager.h, строка 140 · prototype

```
UE_API UObject * ULearningAgentsManager::GetAgent(const int32 AgentId,const TSubclassOf<UObject> AgentClass) const
```

[Разбор связанной реализации](symbols-0253.md#sym-252467)

Комментарий исходника

```
Gets the agent with the given id. Calling this from blueprint with the appropriate AgentClass will automatically
cast the object to the given type. If not in a blueprint, you should use one of the other GetAgent overloads.

@param AgentId The id of the agent to get.
@param AgentClass The class to cast the agent object to (in blueprint).
@return The agent object.
```

<a id="sym-253012"></a>

## ULearningAgentsManager::GetAgents

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsManager.h, строка 151 · prototype

```
UE_API void ULearningAgentsManager::GetAgents(TArray<UObject * > & OutAgents,const TArray<int32> & AgentIds,const TSubclassOf<UObject> AgentClass) const
```

[Разбор связанной реализации](symbols-0253.md#sym-252468)

Комментарий исходника

```
Gets the agents associated with a set of ids. Calling this from blueprint with the appropriate AgentClass will 
automatically cast the object to the given type.

@param AgentIds The ids of the agents to get.
@param AgentClass The class to cast the agent objects to (in blueprint).
@param OutAgents The output array of agent objects.
```

<a id="sym-253013"></a>

## ULearningAgentsManager::GetAllAgents

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsManager.h, строка 162 · prototype

```
UE_API void ULearningAgentsManager::GetAllAgents(TArray<UObject * > & OutAgents,TArray<int32> & OutAgentIds,const TSubclassOf<UObject> AgentClass) const
```

[Разбор связанной реализации](symbols-0253.md#sym-252469)

Комментарий исходника

```
Gets all added agents. Calling this from blueprint with the appropriate AgentClass will automatically
cast the object to the given type.

@param AgentClass The class to cast the agent objects to (in blueprint).
@param OutAgents The output array of agent objects.
@param OutAgentIds The output array of agent ids.
```

<a id="sym-253014"></a>

## ULearningAgentsManager::GetAgentId

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsManager.h, строка 171 · prototype

```
UE_API int32 ULearningAgentsManager::GetAgentId(UObject * Agent) const
```

[Разбор связанной реализации](symbols-0253.md#sym-252470)

Комментарий исходника

```
Gets the agent id associated with a given agent.

@param Agent The agent object.
@return The agent id.
```

<a id="sym-253015"></a>

## ULearningAgentsManager::GetAgentIds

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsManager.h, строка 180 · prototype

```
UE_API void ULearningAgentsManager::GetAgentIds(TArray<int32> & OutAgentIds,const TArray<UObject * > & InAgents) const
```

[Разбор связанной реализации](symbols-0253.md#sym-252471)

Комментарий исходника

```
Gets the agent ids associated with a set of agents.

@param OutAgentIds The ids of the agents.
@param InAgents The agent objects.
```

<a id="sym-253016"></a>

## ULearningAgentsManager::GetAgentNum

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsManager.h, строка 188 · prototype

```
UE_API int32 ULearningAgentsManager::GetAgentNum() const
```

[Разбор связанной реализации](symbols-0253.md#sym-252472)

Комментарий исходника

```
Gets the number of agents added

@return The number of agents added.
```

<a id="sym-253017"></a>

## ULearningAgentsManager::HasAgentObject

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsManager.h, строка 194 · prototype

```
UE_API bool ULearningAgentsManager::HasAgentObject(UObject * Agent) const
```

[Разбор связанной реализации](symbols-0253.md#sym-252473)

Комментарий исходника

```
Returns true if the given object is an agent used by the manager; Otherwise, false.
```

<a id="sym-253018"></a>

## ULearningAgentsManager::HasAgent

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsManager.h, строка 198 · prototype

```
UE_API bool ULearningAgentsManager::HasAgent(const int32 AgentId) const
```

[Разбор связанной реализации](symbols-0253.md#sym-252474)

Комментарий исходника

```
Returns true if the given id is an agent used by the manager; Otherwise, false.
```

<a id="sym-253019"></a>

## ULearningAgentsManager::AddListener

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsManager.h, строка 204 · prototype

```
UE_API void ULearningAgentsManager::AddListener(ULearningAgentsManagerListener * Listener)
```

[Разбор связанной реализации](symbols-0253.md#sym-252480)

Комментарий исходника

```
Adds a listener to be tracked by this manager.
```

<a id="sym-253020"></a>

## ULearningAgentsManager::RemoveListener

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsManager.h, строка 208 · prototype

```
UE_API void ULearningAgentsManager::RemoveListener(ULearningAgentsManagerListener * Listener)
```

[Разбор связанной реализации](symbols-0253.md#sym-252481)

Комментарий исходника

```
Removes a listener from being tracked by this manager.
```

<a id="sym-253021"></a>

## ULearningAgentsManager::GetAgent

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsManager.h, строка 215 · prototype

```
UE_API const UObject * ULearningAgentsManager::GetAgent(const int32 AgentId) const
```

[Разбор связанной реализации](symbols-0253.md#sym-252475)

Комментарий исходника

```
Gets the agent corresponding to the given id.
```

<a id="sym-253022"></a>

## ULearningAgentsManager::GetAgent

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsManager.h, строка 218 · prototype

```
UE_API UObject * ULearningAgentsManager::GetAgent(const int32 AgentId)
```

[Разбор связанной реализации](symbols-0253.md#sym-252476)

Комментарий исходника

```
Gets the agent corresponding to the given id.
```

<a id="sym-253023"></a>

## ULearningAgentsManager::GetAllAgentIds

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsManager.h, строка 221 · prototype

```
UE_API const TArray<int32> & ULearningAgentsManager::GetAllAgentIds() const
```

[Разбор связанной реализации](symbols-0253.md#sym-252477)

Комментарий исходника

```
Gets the set of agent ids currently added
```

<a id="sym-253024"></a>

## ULearningAgentsManager::GetAllAgentSet

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsManager.h, строка 224 · prototype

```
UE_API UE::Learning::FIndexSet ULearningAgentsManager::GetAllAgentSet() const
```

[Разбор связанной реализации](symbols-0253.md#sym-252478)

Комментарий исходника

```
Gets the set of agent ids currently added as an FIndexSet
```

<a id="sym-253025"></a>

## ULearningAgentsManager::GetAgents

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsManager.h, строка 227 · prototype

```
UE_API TConstArrayView<TObjectPtr<UObject>> ULearningAgentsManager::GetAgents() const
```

[Разбор связанной реализации](symbols-0253.md#sym-252479)

Комментарий исходника

```
Get a const array view of this manager's agent objects.
```

<a id="sym-253026"></a>

## ULearningAgentsManager::UpdateAgentSets

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsManager.h, строка 248 · prototype

```
UE_API void ULearningAgentsManager::UpdateAgentSets()
```

[Разбор связанной реализации](symbols-0253.md#sym-252482)

Комментарий исходника

```
Update the agent sets to keep them in sync with the id lists.
```

<a id="sym-253027"></a>

## ULearningAgentsManagerListener::ULearningAgentsManagerListener

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsManagerListener.h, строка 36 · prototype

```
UE_API ULearningAgentsManagerListener::ULearningAgentsManagerListener(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-0253.md#sym-252484)

Комментарий исходника

```
These constructors/destructors are needed to make forward declarations happy
```

<a id="sym-253028"></a>

## ULearningAgentsManagerListener::ULearningAgentsManagerListener

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsManagerListener.h, строка 37 · prototype

```
UE_API ULearningAgentsManagerListener::ULearningAgentsManagerListener(FVTableHelper & Helper)
```

[Разбор связанной реализации](symbols-0253.md#sym-252485)

<a id="sym-253029"></a>

## ULearningAgentsManagerListener::~ULearningAgentsManagerListener

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsManagerListener.h, строка 38 · prototype

```
UE_API ULearningAgentsManagerListener::~ULearningAgentsManagerListener()
```

[Разбор связанной реализации](symbols-0253.md#sym-252486)

<a id="sym-253030"></a>

## ULearningAgentsManagerListener::OnAgentsAdded

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsManagerListener.h, строка 46 · prototype

```
UE_API void ULearningAgentsManagerListener::OnAgentsAdded(const TArray<int32> & AgentIds)
```

Явное объявление · строки 46–46

```
46 Событие ULearningAgentsManagerListener::OnAgentsAdded допускает переопределение в Blueprint. Нативная точка реализации — OnAgentsAdded_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0253.md#sym-252487)

<a id="sym-253031"></a>

## ULearningAgentsManagerListener::OnAgentsRemoved

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsManagerListener.h, строка 54 · prototype

```
UE_API void ULearningAgentsManagerListener::OnAgentsRemoved(const TArray<int32> & AgentIds)
```

Явное объявление · строки 54–54

```
54 Событие ULearningAgentsManagerListener::OnAgentsRemoved допускает переопределение в Blueprint. Нативная точка реализации — OnAgentsRemoved_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0253.md#sym-252488)

<a id="sym-253032"></a>

## ULearningAgentsManagerListener::OnAgentsReset

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsManagerListener.h, строка 62 · prototype

```
UE_API void ULearningAgentsManagerListener::OnAgentsReset(const TArray<int32> & AgentIds)
```

Явное объявление · строки 62–62

```
62 Событие ULearningAgentsManagerListener::OnAgentsReset допускает переопределение в Blueprint. Нативная точка реализации — OnAgentsReset_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0253.md#sym-252489)

<a id="sym-253033"></a>

## ULearningAgentsManagerListener::OnAgentsManagerTick

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsManagerListener.h, строка 71 · prototype

```
UE_API void ULearningAgentsManagerListener::OnAgentsManagerTick(const TArray<int32> & AgentIds,const float DeltaTime)
```

Явное объявление · строки 71–71

```
71 Событие ULearningAgentsManagerListener::OnAgentsManagerTick допускает переопределение в Blueprint. Нативная точка реализации — OnAgentsManagerTick_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0253.md#sym-252490)

<a id="sym-253034"></a>

## ULearningAgentsManagerListener::IsSetup

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsManagerListener.h, строка 75 · prototype

```
UE_API bool ULearningAgentsManagerListener::IsSetup() const
```

[Разбор связанной реализации](symbols-0253.md#sym-252499)

Комментарий исходника

```
Returns true if this object has been setup. Otherwise, false.
```

<a id="sym-253035"></a>

## ULearningAgentsManagerListener::GetAgent

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsManagerListener.h, строка 90 · prototype

```
UE_API UObject * ULearningAgentsManagerListener::GetAgent(const int32 AgentId,const TSubclassOf<UObject> AgentClass) const
```

[Разбор связанной реализации](symbols-0253.md#sym-252491)

Комментарий исходника

```
Gets the agent with the given id from the manager. Calling this from blueprint with the appropriate AgentClass
will automatically cast the object to the given type. If not in a blueprint, you should call the manager's
GetAgent methods directly.

@param AgentId			The id of the agent to get.
@param AgentClass		The class to cast the agent object to (in blueprint).
@return					The agent object.
```

<a id="sym-253036"></a>

## ULearningAgentsManagerListener::GetAgents

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsManagerListener.h, строка 102 · prototype

```
UE_API void ULearningAgentsManagerListener::GetAgents(const TArray<int32> & AgentIds,const TSubclassOf<UObject> AgentClass,TArray<UObject * > & OutAgents) const
```

[Разбор связанной реализации](symbols-0253.md#sym-252492)

Комментарий исходника

```
Gets the agents associated with a set of ids from the manager. Calling this from blueprint with the appropriate 
AgentClass will automatically cast the object to the given type. If not in a blueprint, you should call the 
manager's GetAgents method directly.

@param AgentIds			The ids of the agents to get.
@param AgentClass		The class to cast the agent objects to (in blueprint).
@param OutAgents			The output array of agent objects.
```

<a id="sym-253037"></a>

## ULearningAgentsManagerListener::GetAllAgents

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsManagerListener.h, строка 113 · prototype

```
UE_API void ULearningAgentsManagerListener::GetAllAgents(TArray<UObject * > & OutAgents,TArray<int32> & OutAgentIds,const TSubclassOf<UObject> AgentClass) const
```

[Разбор связанной реализации](symbols-0253.md#sym-252493)

Комментарий исходника

```
Gets all added agents from the manager. Calling this from blueprint with the appropriate AgentClass will 
automatically cast the object to the given type.

@param AgentClass		The class to cast the agent objects to (in blueprint).
@param OutAgents			The output array of agent objects.
@param OutAgentIds		The output array of agent ids.
```

<a id="sym-253038"></a>

## ULearningAgentsManagerListener::GetAgentManager

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsManagerListener.h, строка 117 · prototype

```
UE_API ULearningAgentsManager * ULearningAgentsManagerListener::GetAgentManager() const
```

[Разбор связанной реализации](symbols-0253.md#sym-252494)

Комментарий исходника

```
Gets the agent manager associated with this object.
```

<a id="sym-253039"></a>

## ULearningAgentsManagerListener::GetAgent

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsManagerListener.h, строка 123 · prototype

```
UE_API const UObject * ULearningAgentsManagerListener::GetAgent(const int32 AgentId) const
```

[Разбор связанной реализации](symbols-0253.md#sym-252495)

Комментарий исходника

```
Gets the agent corresponding to the given id.
```

<a id="sym-253040"></a>

## ULearningAgentsManagerListener::GetAgent

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsManagerListener.h, строка 126 · prototype

```
UE_API UObject * ULearningAgentsManagerListener::GetAgent(const int32 AgentId)
```

[Разбор связанной реализации](symbols-0253.md#sym-252496)

Комментарий исходника

```
Gets the agent corresponding to the given id.
```

<a id="sym-253041"></a>

## ULearningAgentsManagerListener::HasAgent

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsManagerListener.h, строка 129 · prototype

```
UE_API bool ULearningAgentsManagerListener::HasAgent(const int32 AgentId) const
```

[Разбор связанной реализации](symbols-0253.md#sym-252497)

Комментарий исходника

```
Checks if the manager has an agent with the given agent id
```

<a id="sym-253042"></a>

## ULearningAgentsManagerListener::HasAgentManager

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsManagerListener.h, строка 132 · prototype

```
UE_API bool ULearningAgentsManagerListener::HasAgentManager() const
```

[Разбор связанной реализации](symbols-0253.md#sym-252498)

Комментарий исходника

```
Checks if the object has an associated agent manager.
```

<a id="sym-253043"></a>

## ULearningAgentsManagerListener::GetOrAddVisualLoggerObject

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsManagerListener.h, строка 135 · prototype

```
UE_API const ULearningAgentsVisualLoggerObject * ULearningAgentsManagerListener::GetOrAddVisualLoggerObject(const FName Name)
```

[Разбор связанной реализации](symbols-0253.md#sym-252500)

Комментарий исходника

```
Either gets or adds a visual logger object for the given name
```

<a id="sym-253044"></a>

## UE::Learning::Agents::NeuralNetwork::GetBuilderActivationFunction

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsNeuralNetwork.h, строка 31 · function

```
UE::NNE::RuntimeBasic::FModelBuilder::EActivationFunction UE::Learning::Agents::NeuralNetwork::GetBuilderActivationFunction(const ELearningAgentsActivationFunction ActivationFunction)
```

AST · строки 31–43

```
33 Выбор ветви — switch (ActivationFunction)
35   Ветка ELearningAgentsActivationFunction::ReLU
35     Возвращает UE::NNE::RuntimeBasic::FModelBuilder::EActivationFunction::ReLU
36   Ветка ELearningAgentsActivationFunction::ELU
36     Возвращает UE::NNE::RuntimeBasic::FModelBuilder::EActivationFunction::ELU
37   Ветка ELearningAgentsActivationFunction::TanH
37     Возвращает UE::NNE::RuntimeBasic::FModelBuilder::EActivationFunction::TanH
38   Ветка ELearningAgentsActivationFunction::GELU
38     Возвращает UE::NNE::RuntimeBasic::FModelBuilder::EActivationFunction::GELU
39   Ветка default
40     Вызывает UE_LOGF(LogLearning, Error, "Unknown Activation Function")
41     Возвращает UE::NNE::RuntimeBasic::FModelBuilder::EActivationFunction::ReLU
```

<a id="sym-253045"></a>

## ULearningAgentsNeuralNetwork::ULearningAgentsNeuralNetwork

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsNeuralNetwork.h, строка 81 · prototype

```
UE_API ULearningAgentsNeuralNetwork::ULearningAgentsNeuralNetwork()
```

[Разбор связанной реализации](symbols-0253.md#sym-252501)

Комментарий исходника

```
These constructors/destructors are needed to make forward declarations happy
```

<a id="sym-253046"></a>

## ULearningAgentsNeuralNetwork::ULearningAgentsNeuralNetwork

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsNeuralNetwork.h, строка 82 · prototype

```
UE_API ULearningAgentsNeuralNetwork::ULearningAgentsNeuralNetwork(FVTableHelper & Helper)
```

[Разбор связанной реализации](symbols-0253.md#sym-252502)

<a id="sym-253047"></a>

## ULearningAgentsNeuralNetwork::~ULearningAgentsNeuralNetwork

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsNeuralNetwork.h, строка 83 · prototype

```
UE_API ULearningAgentsNeuralNetwork::~ULearningAgentsNeuralNetwork()
```

[Разбор связанной реализации](symbols-0253.md#sym-252503)

<a id="sym-253048"></a>

## ULearningAgentsNeuralNetwork::ResetNetwork

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsNeuralNetwork.h, строка 87 · prototype

```
UE_API void ULearningAgentsNeuralNetwork::ResetNetwork()
```

[Разбор связанной реализации](symbols-0253.md#sym-252504)

Комментарий исходника

```
Resets this network asset to be empty.
```

<a id="sym-253049"></a>

## ULearningAgentsNeuralNetwork::LoadNetworkFromSnapshot

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsNeuralNetwork.h, строка 95 · prototype

```
UE_API void ULearningAgentsNeuralNetwork::LoadNetworkFromSnapshot(const FFilePath & File)
```

[Разбор связанной реализации](symbols-0253.md#sym-252505)

Комментарий исходника

```
Load this network from a snapshot.

@param File The snapshot file.
```

<a id="sym-253050"></a>

## ULearningAgentsNeuralNetwork::SaveNetworkToSnapshot

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsNeuralNetwork.h, строка 103 · prototype

```
UE_API void ULearningAgentsNeuralNetwork::SaveNetworkToSnapshot(const FFilePath & File)
```

[Разбор связанной реализации](symbols-0253.md#sym-252506)

Комментарий исходника

```
Save this network into a snapshot.

@param File The snapshot file.
```

<a id="sym-253051"></a>

## ULearningAgentsNeuralNetwork::LoadNetworkFromAsset

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsNeuralNetwork.h, строка 111 · prototype

```
UE_API void ULearningAgentsNeuralNetwork::LoadNetworkFromAsset(ULearningAgentsNeuralNetwork * NeuralNetworkAsset)
```

[Разбор связанной реализации](symbols-0253.md#sym-252507)

Комментарий исходника

```
Copy another asset into this network.

@param NeuralNetworkAsset The asset to load from.
```

<a id="sym-253052"></a>

## ULearningAgentsNeuralNetwork::SaveNetworkToAsset

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsNeuralNetwork.h, строка 119 · prototype

```
UE_API void ULearningAgentsNeuralNetwork::SaveNetworkToAsset(ULearningAgentsNeuralNetwork * NeuralNetworkAsset)
```

[Разбор связанной реализации](symbols-0253.md#sym-252508)

Комментарий исходника

```
Copy this network into another asset.

@param NeuralNetworkAsset The asset to save to.
```

<a id="sym-253053"></a>

## ULearningAgentsNeuralNetwork::ForceMarkDirty

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsNeuralNetwork.h, строка 124 · prototype

```
UE_API void ULearningAgentsNeuralNetwork::ForceMarkDirty()
```

[Разбор связанной реализации](symbols-0253.md#sym-252509)

Комментарий исходника

```
Marks this asset as modified even during PIE
```

<a id="sym-253054"></a>

## operator ==

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 138 · prototype

```
bool operator ==(const FLearningAgentsObservationSchemaElement & Lhs,const FLearningAgentsObservationSchemaElement & Rhs)
```

[Разбор связанной реализации](symbols-0253.md#sym-252510)

<a id="sym-253055"></a>

## operator ==

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 139 · prototype

```
bool operator ==(const FLearningAgentsObservationObjectElement & Lhs,const FLearningAgentsObservationObjectElement & Rhs)
```

[Разбор связанной реализации](symbols-0253.md#sym-252511)

<a id="sym-253056"></a>

## GetTypeHash

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 141 · prototype

```
uint32 GetTypeHash(const FLearningAgentsObservationSchemaElement & Element)
```

[Разбор связанной реализации](symbols-0253.md#sym-252512)

<a id="sym-253057"></a>

## GetTypeHash

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 142 · prototype

```
uint32 GetTypeHash(const FLearningAgentsObservationObjectElement & Element)
```

[Разбор связанной реализации](symbols-0253.md#sym-252513)

<a id="sym-253058"></a>

## FConv1dObservationParams::FConv1dObservationParams

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 251 · prototype

```
FConv1dObservationParams::FConv1dObservationParams()
```

Явное объявление · строки 251–251

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-253059"></a>

## FConv1dObservationParams::FConv1dObservationParams

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 253 · function

```
FConv1dObservationParams::FConv1dObservationParams(int32 InInputLength,int32 InInChannels,int32 InOutChannels,int32 InKernelSize,int32 InPadding,ELearningAgentsPaddingMode InPaddingMode,ELearningAgentsActivationFunction InActivationFunction=ELearningAgentsActivationFunction::ReLU)
```

AST · строки 253–269

```
261 Инициализирует — : InputLength(InInputLength), InChannels(InInChannels), OutChannels(InOutChannels), KernelSize(InKernelSize), Padding(InPadding), PaddingMode(InPaddingMode), ActivationFunction(InActivationFunction)
269 Пустое тело функции.
```

<a id="sym-253060"></a>

## FConv2dObservationParams::FConv2dObservationParams

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 310 · prototype

```
FConv2dObservationParams::FConv2dObservationParams()
```

Явное объявление · строки 310–310

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-253061"></a>

## FConv2dObservationParams::FConv2dObservationParams

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 312 · function

```
FConv2dObservationParams::FConv2dObservationParams(int32 InInputHeight,int32 InInputWidth,int32 InInChannels,int32 InOutChannels,int32 InKernelSize,int32 InStride,int32 InPadding,ELearningAgentsActivationFunction InActivationFunction=ELearningAgentsActivationFunction::ReLU)
```

AST · строки 312–330

```
321 Инициализирует — : InputHeight(InInputHeight), InputWidth(InInputWidth), InChannels(InInChannels), OutChannels(InOutChannels), KernelSize(InKernelSize), Stride(InStride), Padding(InPadding), ActivationFunction(InActivationFunction)
330 Пустое тело функции.
```

<a id="sym-253062"></a>

## ULearningAgentsObservations::ProjectTransformOntoGroundPlane

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 342 · prototype

```
UE_API FTransform ULearningAgentsObservations::ProjectTransformOntoGroundPlane(const FTransform Transform,const FVector LocalForwardVector=FVector::ForwardVector,const float GroundPlaneHeight=0.0f)
```

[Разбор связанной реализации](symbols-0253.md#sym-252526)

Комментарий исходника

```
Project a transform onto the ground plane, leaving just rotation around the vertical axis
```

<a id="sym-253063"></a>

## ULearningAgentsObservations::FindEnumByName

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 347 · prototype

```
UE_API UEnum * ULearningAgentsObservations::FindEnumByName(const FString & Name)
```

[Разбор связанной реализации](symbols-0253.md#sym-252527)

Комментарий исходника

```
Find an Enum type by Name. This can be used to find Enum types defined in C++. This call can be expensive so the result should be cached.
```

<a id="sym-253064"></a>

## ULearningAgentsObservations::ValidateObservationObjectMatchesSchema

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 359 · prototype

```
UE_API bool ULearningAgentsObservations::ValidateObservationObjectMatchesSchema(const ULearningAgentsObservationSchema * Schema,const FLearningAgentsObservationSchemaElement SchemaElement,const ULearningAgentsObservationObject * Object,const FLearningAgentsObservationObjectElement ObjectElement)
```

[Разбор связанной реализации](symbols-0253.md#sym-252528)

Комментарий исходника

```
Validates that the given observation object matches the schema. Will log errors on objects that don't match.

@param Schema				Observation Schema
@param SchemaElement			Observation Schema Element
@param Object				Observation Object
@param ObjectElement			Observation Object Element
@returns						true if the object matches the schema
```

<a id="sym-253065"></a>

## ULearningAgentsObservations::LogObservation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 372 · prototype

```
UE_API void ULearningAgentsObservations::LogObservation(const ULearningAgentsObservationObject * Object,const FLearningAgentsObservationObjectElement Element)
```

[Разбор связанной реализации](symbols-0253.md#sym-252576)

Комментарий исходника

```
Logs an Observation Object Element. Useful for debugging.

@param Object				Observation Object
@param ObjectElement			Observation Object Element
```

<a id="sym-253066"></a>

## ULearningAgentsObservations::SpecifyNullObservation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 384 · prototype

```
UE_API FLearningAgentsObservationSchemaElement ULearningAgentsObservations::SpecifyNullObservation(ULearningAgentsObservationSchema * Schema,const FName Tag=TEXT ("NullObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252529)

Комментарий исходника

```
Specifies a new null observation. This represents an empty observation and can be useful when an observation is needed which has no value.

@param Schema The Observation Schema
@param Tag The tag of this new observation. Used during observation object validation and debugging.
@return The newly created observation schema element.
```

<a id="sym-253067"></a>

## ULearningAgentsObservations::SpecifyContinuousObservation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 398 · prototype

```
UE_API FLearningAgentsObservationSchemaElement ULearningAgentsObservations::SpecifyContinuousObservation(ULearningAgentsObservationSchema * Schema,const int32 Size,const FLearningAgentsObservationNormalizationSettings & NormalizationSettings=FLearningAgentsObservationNormalizationSettings (),const bool bActive=true,const FName Tag=TEXT ("ContinuousObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252530)

Комментарий исходника

```
Specifies a new continuous observation. This represents an observation made up of several float values.

@param Schema The Observation Schema
@param Size The number of float values in the observation.
@param Scale The scale used to normalize this observation.
@param bActive Whether to enable the observation as a valid network input. If set to inactive, this observation will be considered an empty observation. This flag allows easy toggles of specified observation.
@param Tag The tag of this new observation. Used during observation object validation and debugging.
@param NormalizationSettings Optional normalization settings containing per-element Scale, Bias, and whether to apply normalization.
@return The newly created observation schema element.
```

<a id="sym-253068"></a>

## ULearningAgentsObservations::SpecifyExclusiveDiscreteObservation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 410 · prototype

```
UE_API FLearningAgentsObservationSchemaElement ULearningAgentsObservations::SpecifyExclusiveDiscreteObservation(ULearningAgentsObservationSchema * Schema,const int32 Size,const bool bActive=true,const FName Tag=TEXT ("ExclusiveDiscreteObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252531)

Комментарий исходника

```
Specifies a new exclusive discrete observation. This represents a discrete observation which is an exclusive selection from multiple choices.

@param Schema The Observation Schema
@param Size The number of discrete options in the observation.
@param bActive Whether to enable the observation as a valid network input. If set to inactive, this observation will be considered an empty observation. This flag allows easy toggles of specified observation.
@param Tag The tag of this new observation. Used during observation object validation and debugging.
@return The newly created observation schema element.
```

<a id="sym-253069"></a>

## ULearningAgentsObservations::SpecifyInclusiveDiscreteObservation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 422 · prototype

```
UE_API FLearningAgentsObservationSchemaElement ULearningAgentsObservations::SpecifyInclusiveDiscreteObservation(ULearningAgentsObservationSchema * Schema,const int32 Size,const bool bActive=true,const FName Tag=TEXT ("InclusiveDiscreteObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252532)

Комментарий исходника

```
Specifies a new inclusive discrete observation. This represents a discrete observation which is an inclusive selection from multiple choices.

@param Schema The Observation Schema
@param Size The number of discrete options in the observation.
@param bActive Whether to enable the observation as a valid network input. If set to inactive, this observation will be considered an empty observation. This flag allows easy toggles of specified observation.
@param Tag The tag of this new observation. Used during observation object validation and debugging.
@return The newly created observation schema element.
```

<a id="sym-253070"></a>

## ULearningAgentsObservations::SpecifyNamedExclusiveDiscreteObservation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 434 · prototype

```
UE_API FLearningAgentsObservationSchemaElement ULearningAgentsObservations::SpecifyNamedExclusiveDiscreteObservation(ULearningAgentsObservationSchema * Schema,const TArray<FName> & ElementNames,const bool bActive=true,const FName Tag=TEXT ("NamedExclusiveDiscreteObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252533)

Комментарий исходника

```
Specifies a new named exclusive discrete observation. This represents a discrete observation which is an exclusive selection from multiple choices.

@param Schema The Observation Schema
@param ElementNames The names of the discrete options in the observation.
@param bActive Whether to enable the observation as a valid network input. If set to inactive, this observation will be considered an empty observation. This flag allows easy toggles of specified observation.
@param Tag The tag of this new observation. Used during observation object validation and debugging.
@return The newly created observation schema element.
```

<a id="sym-253071"></a>

## ULearningAgentsObservations::SpecifyNamedExclusiveDiscreteObservationFromArrayView

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 445 · prototype

```
UE_API FLearningAgentsObservationSchemaElement ULearningAgentsObservations::SpecifyNamedExclusiveDiscreteObservationFromArrayView(ULearningAgentsObservationSchema * Schema,const TArrayView<const FName> ElementNames,const bool bActive=true,const FName Tag=TEXT ("NamedExclusiveDiscreteObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252534)

Комментарий исходника

```
Specifies a new named exclusive discrete observation. This represents a discrete observation which is an exclusive selection from multiple choices.

@param Schema The Observation Schema
@param ElementNames The names of the discrete options in the observation.
@param bActive Whether to enable the observation as a valid network input. If set to inactive, this observation will be considered an empty observation. This flag allows easy toggles of specified observation.
@param Tag The tag of this new observation. Used during observation object validation and debugging.
@return The newly created observation schema element.
```

<a id="sym-253072"></a>

## ULearningAgentsObservations::SpecifyNamedInclusiveDiscreteObservation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 457 · prototype

```
UE_API FLearningAgentsObservationSchemaElement ULearningAgentsObservations::SpecifyNamedInclusiveDiscreteObservation(ULearningAgentsObservationSchema * Schema,const TArray<FName> & ElementNames,const bool bActive=true,const FName Tag=TEXT ("NamedInclusiveDiscreteObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252535)

Комментарий исходника

```
Specifies a new named inclusive discrete observation. This represents a discrete observation which is an inclusive selection from multiple choices.

@param Schema The Observation Schema
@param ElementNames The names of the discrete options in the observation.
@param bActive Whether to enable the observation as a valid network input. If set to inactive, this observation will be considered an empty observation. This flag allows easy toggles of specified observation.
@param Tag The tag of this new observation. Used during observation object validation and debugging.
@return The newly created observation schema element.
```

<a id="sym-253073"></a>

## ULearningAgentsObservations::SpecifyNamedInclusiveDiscreteObservationFromArrayView

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 468 · prototype

```
UE_API FLearningAgentsObservationSchemaElement ULearningAgentsObservations::SpecifyNamedInclusiveDiscreteObservationFromArrayView(ULearningAgentsObservationSchema * Schema,const TArrayView<const FName> ElementNames,const bool bActive=true,const FName Tag=TEXT ("NamedInclusiveDiscreteObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252536)

Комментарий исходника

```
Specifies a new named inclusive discrete observation. This represents a discrete observation which is an inclusive selection from multiple choices.

@param Schema The Observation Schema
@param ElementNames The names of the discrete options in the observation.
@param bActive Whether to enable the observation as a valid network input. If set to inactive, this observation will be considered an empty observation. This flag allows easy toggles of specified observation.
@param Tag The tag of this new observation. Used during observation object validation and debugging.
@return The newly created observation schema element.
```

<a id="sym-253074"></a>

## ULearningAgentsObservations::SpecifyCountObservation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 479 · prototype

```
UE_API FLearningAgentsObservationSchemaElement ULearningAgentsObservations::SpecifyCountObservation(ULearningAgentsObservationSchema * Schema,const bool bActive=true,const FName Tag=TEXT ("CountObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252537)

Комментарий исходника

```
Specifies a new count observation. This represents a count of something such as the size of, or index into, an array.

@param Schema The Observation Schema
@param bActive Whether to enable the observation as a valid network input. If set to inactive, this observation will be considered an empty observation. This flag allows easy toggles of specified observation.
@param Tag The tag of this new observation. Used during observation object validation and debugging.
@return The newly created observation schema element.
```

<a id="sym-253075"></a>

## ULearningAgentsObservations::SpecifyStructObservation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 491 · prototype

```
UE_API FLearningAgentsObservationSchemaElement ULearningAgentsObservations::SpecifyStructObservation(ULearningAgentsObservationSchema * Schema,const TMap<FName,FLearningAgentsObservationSchemaElement> & Elements,const bool bActive=true,const FName Tag=TEXT ("StructObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252538)

Комментарий исходника

```
Specifies a new struct observation. This represents a group of named sub-observations.

@param Schema The Observation Schema
@param Elements The sub-observations that make up this struct.
@param bActive Whether to enable the observation as a valid network input. If set to inactive, this observation will be considered an empty observation. This flag allows easy toggles of specified observation.
@param Tag The tag of this new observation. Used during observation object validation and debugging.
@return The newly created observation schema element.
```

<a id="sym-253076"></a>

## ULearningAgentsObservations::SpecifyStructObservationFromArrays

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 504 · prototype

```
UE_API FLearningAgentsObservationSchemaElement ULearningAgentsObservations::SpecifyStructObservationFromArrays(ULearningAgentsObservationSchema * Schema,const TArray<FName> & ElementNames,const TArray<FLearningAgentsObservationSchemaElement> & Elements,const bool bActive=true,const FName Tag=TEXT ("StructObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252540)

Комментарий исходника

```
Specifies a new struct observation. This represents a group of named sub-observations.

@param Schema The Observation Schema
@param ElementNames The names of the sub-observations that make up this struct.
@param Elements The corresponding sub-observations that make up this struct. Must be the same size as ElementNames.
@param bActive Whether to enable the observation as a valid network input. If set to inactive, this observation will be considered an empty observation. This flag allows easy toggles of specified observation.
@param Tag The tag of this new observation. Used during observation object validation and debugging.
@return The newly created observation schema element.
```

<a id="sym-253077"></a>

## ULearningAgentsObservations::SpecifyStructObservationFromArrayViews

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 516 · prototype

```
UE_API FLearningAgentsObservationSchemaElement ULearningAgentsObservations::SpecifyStructObservationFromArrayViews(ULearningAgentsObservationSchema * Schema,const TArrayView<const FName> ElementNames,const TArrayView<const FLearningAgentsObservationSchemaElement> Elements,const bool bActive=true,const FName Tag=TEXT ("StructObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252541)

Комментарий исходника

```
Specifies a new struct observation. This represents a group of named sub-observations.

@param Schema The Observation Schema
@param ElementNames The names of the sub-observations that make up this struct.
@param Elements The corresponding sub-observations that make up this struct. Must be the same size as ElementNames.
@param bActive Whether to enable the observation as a valid network input. If set to inactive, this observation will be considered an empty observation. This flag allows easy toggles of specified observation.
@param Tag The tag of this new observation. Used during observation object validation and debugging.
@return The newly created observation schema element.
```

<a id="sym-253078"></a>

## ULearningAgentsObservations::SpecifyExclusiveUnionObservation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 530 · prototype

```
UE_API FLearningAgentsObservationSchemaElement ULearningAgentsObservations::SpecifyExclusiveUnionObservation(ULearningAgentsObservationSchema * Schema,const TMap<FName,FLearningAgentsObservationSchemaElement> & Elements,const int32 EncodingSize=128,const bool bActive=true,const FName Tag=TEXT ("ExclusiveUnionObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252542)

Комментарий исходника

```
Specifies a new exclusive union observation. This represents an observation which is exclusively chosen from a set of named sub-observations.
In other words, when this observation is created, you only need to provide one observation from the given sub-observations.

@param Schema The Observation Schema
@param Elements The sub-observations that make up this union.
@param EncodingSize The encoding size used to encode each sub-observation.
@param bActive Whether to enable the observation as a valid network input. If set to inactive, this observation will be considered an empty observation. This flag allows easy toggles of specified observation.
@param Tag The tag of this new observation. Used during observation object validation and debugging.
@return The newly created observation schema element.
```

<a id="sym-253079"></a>

## ULearningAgentsObservations::SpecifyExclusiveUnionObservationFromArrays

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 545 · prototype

```
UE_API FLearningAgentsObservationSchemaElement ULearningAgentsObservations::SpecifyExclusiveUnionObservationFromArrays(ULearningAgentsObservationSchema * Schema,const TArray<FName> & ElementNames,const TArray<FLearningAgentsObservationSchemaElement> & Elements,const int32 EncodingSize=128,const bool bActive=true,const FName Tag=TEXT ("ExclusiveUnionObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252544)

Комментарий исходника

```
Specifies a new exclusive union observation. This represents an observation which is exclusively chosen from a set of named sub-observations.
In other words, when this observation is created, you only need to provide one observation from the given sub-observations.

@param Schema The Observation Schema
@param ElementNames The names of the sub-observations that make up this union.
@param Elements The corresponding sub-observations that make up this union. Must be the same size as ElementNames.
@param EncodingSize The encoding size used to encode each sub-observation.
@param bActive Whether to enable the observation as a valid network input. If set to inactive, this observation will be considered an empty observation. This flag allows easy toggles of specified observation.
@param Tag The tag of this new observation. Used during observation object validation and debugging.
@return The newly created observation schema element.
```

<a id="sym-253080"></a>

## ULearningAgentsObservations::SpecifyExclusiveUnionObservationFromArrayViews

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 559 · prototype

```
UE_API FLearningAgentsObservationSchemaElement ULearningAgentsObservations::SpecifyExclusiveUnionObservationFromArrayViews(ULearningAgentsObservationSchema * Schema,const TArrayView<const FName> ElementNames,const TArrayView<const FLearningAgentsObservationSchemaElement> Elements,const int32 EncodingSize=128,const bool bActive=true,const FName Tag=TEXT ("ExclusiveUnionObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252545)

Комментарий исходника

```
Specifies a new exclusive union observation. This represents an observation which is exclusively chosen from a set of named sub-observations.
In other words, when this observation is created, you only need to provide one observation from the given sub-observations.

@param Schema The Observation Schema
@param ElementNames The names of the sub-observations that make up this union.
@param Elements The corresponding sub-observations that make up this union. Must be the same size as ElementNames.
@param EncodingSize The encoding size used to encode each sub-observation.
@param bActive Whether to enable the observation as a valid network input. If set to inactive, this observation will be considered an empty observation. This flag allows easy toggles of specified observation.
@param Tag The tag of this new observation. Used during observation object validation and debugging.
@return The newly created observation schema element.
```

<a id="sym-253081"></a>

## ULearningAgentsObservations::SpecifyInclusiveUnionObservation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 577 · prototype

```
UE_API FLearningAgentsObservationSchemaElement ULearningAgentsObservations::SpecifyInclusiveUnionObservation(ULearningAgentsObservationSchema * Schema,const TMap<FName,FLearningAgentsObservationSchemaElement> & Elements,const int32 AttentionEncodingSize=32,const int32 AttentionHeadNum=4,const int32 ValueEncodingSize=32,const bool bActive=true,const FName Tag=TEXT ("InclusiveUnionObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252546)

Комментарий исходника

```
Specifies a new inclusive union observation. This represents an observation which is inclusively chosen from a set of named sub-observations.
In other words, when this observation is created, you can provide any combination of observations from the given sub-observations. Internally
this observation uses Attention so can be slower to evaluate and more difficult to train than other observation types. For this reason it 
should be used sparingly.

@param Schema The Observation Schema
@param Elements The sub-observations that make up this union.
@param AttentionEncodingSize The encoding size used by the attention mechanism.
@param AttentionHeadNum The number of heads used by the attention mechanism.
@param ValueEncodingSize The output encoding size used by the attention mechanism.
@param bActive Whether to enable the observation as a valid network input. If set to inactive, this observation will be considered an empty observation. This flag allows easy toggles of specified observation.
@param Tag The tag of this new observation. Used during observation object validation and debugging.
@return The newly created observation schema element.
```

<a id="sym-253082"></a>

## ULearningAgentsObservations::SpecifyInclusiveUnionObservationFromArrays

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 596 · prototype

```
UE_API FLearningAgentsObservationSchemaElement ULearningAgentsObservations::SpecifyInclusiveUnionObservationFromArrays(ULearningAgentsObservationSchema * Schema,const TArray<FName> & ElementNames,const TArray<FLearningAgentsObservationSchemaElement> & Elements,const int32 AttentionEncodingSize=32,const int32 AttentionHeadNum=4,const int32 ValueEncodingSize=32,const bool bActive=true,const FName Tag=TEXT ("InclusiveUnionObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252548)

Комментарий исходника

```
Specifies a new inclusive union observation. This represents an observation which is inclusively chosen from a set of named sub-observations.
In other words, when this observation is created, you can provide any combination of observations from the given sub-observations. Internally
this observation uses Attention so can be slower to evaluate and more difficult to train than other observation types. For this reason it
should be used sparingly.

@param Schema The Observation Schema
@param ElementNames The names of the sub-observations that make up this union.
@param Elements The corresponding sub-observations that make up this union. Must be the same size as ElementNames.
@param AttentionEncodingSize The encoding size used by the attention mechanism.
@param AttentionHeadNum The number of heads used by the attention mechanism.
@param ValueEncodingSize The output encoding size used by the attention mechanism.
@param bActive Whether to enable the observation as a valid network input. If set to inactive, this observation will be considered an empty observation. This flag allows easy toggles of specified observation.
@param Tag The tag of this new observation. Used during observation object validation and debugging.
@return The newly created observation schema element.
```

<a id="sym-253083"></a>

## ULearningAgentsObservations::SpecifyInclusiveUnionObservationFromArrayViews

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 614 · prototype

```
UE_API FLearningAgentsObservationSchemaElement ULearningAgentsObservations::SpecifyInclusiveUnionObservationFromArrayViews(ULearningAgentsObservationSchema * Schema,const TArrayView<const FName> ElementNames,const TArrayView<const FLearningAgentsObservationSchemaElement> Elements,const int32 AttentionEncodingSize=32,const int32 AttentionHeadNum=4,const int32 ValueEncodingSize=32,const bool bActive=true,const FName Tag=TEXT ("InclusiveUnionObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252549)

Комментарий исходника

```
Specifies a new inclusive union observation. This represents an observation which is inclusively chosen from a set of named sub-observations.
In other words, when this observation is created, you can provide any combination of observations from the given sub-observations. Internally
this observation uses Attention so can be slower to evaluate and more difficult to train than other observation types. For this reason it
should be used sparingly.

@param Schema The Observation Schema
@param ElementNames The names of the sub-observations that make up this union.
@param Elements The corresponding sub-observations that make up this union. Must be the same size as ElementNames.
@param AttentionEncodingSize The encoding size used by the attention mechanism.
@param AttentionHeadNum The number of heads used by the attention mechanism.
@param ValueEncodingSize The output encoding size used by the attention mechanism.
@param bActive Whether to enable the observation as a valid network input. If set to inactive, this observation will be considered an empty observation. This flag allows easy toggles of specified observation.
@param Tag The tag of this new observation. Used during observation object validation and debugging.
@return The newly created observation schema element.
```

<a id="sym-253084"></a>

## ULearningAgentsObservations::SpecifyStaticArrayObservation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 627 · prototype

```
UE_API FLearningAgentsObservationSchemaElement ULearningAgentsObservations::SpecifyStaticArrayObservation(ULearningAgentsObservationSchema * Schema,const FLearningAgentsObservationSchemaElement Element,const int32 Num,const bool bActive=true,const FName Tag=TEXT ("StaticArrayObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252550)

Комментарий исходника

```
Specifies a new static array observation. This represents an observation made up of a fixed-size array of some other observation.

@param Schema The Observation Schema
@param Element The sub-observation that represents elements of this array.
@param Num The number of elements in the fixed size array.
@param bActive Whether to enable the observation as a valid network input. If set to inactive, this observation will be considered an empty observation. This flag allows easy toggles of specified observation.
@param Tag The tag of this new observation. Used during observation object validation and debugging.
@return The newly created observation schema element.
```

<a id="sym-253085"></a>

## ULearningAgentsObservations::SpecifySetObservation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 645 · prototype

```
UE_API FLearningAgentsObservationSchemaElement ULearningAgentsObservations::SpecifySetObservation(ULearningAgentsObservationSchema * Schema,const FLearningAgentsObservationSchemaElement Element,const int32 MaxNum,const int32 AttentionEncodingSize=32,const int32 AttentionHeadNum=4,const int32 ValueEncodingSize=32,const bool bActive=true,const FName Tag=TEXT ("SetObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252551)

Комментарий исходника

```
Specifies a new set observation. This represents an observation made up of a Set of some other observation. This Set can be variable in size 
(up to some fixed maximum size) and elements are considered unordered. Internally this observation uses Attention so can be slower to evaluate 
and more difficult to train than other observation types. For this reason it should be used sparingly.

@param Schema The Observation Schema
@param Element The sub-observation that represents elements of this array.
@param MaxNum The maximum number of elements that can be included in the set.
@param AttentionEncodingSize The encoding size used by the attention mechanism.
@param AttentionHeadNum The number of heads used by the attention mechanism.
@param ValueEncodingSize The output encoding size used by the attention mechanism.
@param bActive Whether to enable the observation as a valid network input. If set to inactive, this observation will be considered an empty observation. This flag allows easy toggles of specified observation.
@param Tag The tag of this new observation. Used during observation object validation and debugging.
@return The newly created observation schema element.
```

<a id="sym-253086"></a>

## ULearningAgentsObservations::SpecifyPairObservation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 658 · prototype

```
UE_API FLearningAgentsObservationSchemaElement ULearningAgentsObservations::SpecifyPairObservation(ULearningAgentsObservationSchema * Schema,const FLearningAgentsObservationSchemaElement Key,const FLearningAgentsObservationSchemaElement Value,const bool bActive=true,const FName Tag=TEXT ("PairObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252552)

Комментарий исходника

```
Specifies a new pair observation. This represents an observation made up of two sub-observations.

@param Schema The Observation Schema
@param Key The first sub-observation.
@param Value The second sub-observation.
@param bActive Whether to enable the observation as a valid network input. If set to inactive, this observation will be considered an empty observation. This flag allows easy toggles of specified observation.
@param Tag The tag of this new observation. Used during observation object validation and debugging.
@return The newly created observation schema element.
```

<a id="sym-253087"></a>

## ULearningAgentsObservations::SpecifyArrayObservation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 676 · prototype

```
UE_API FLearningAgentsObservationSchemaElement ULearningAgentsObservations::SpecifyArrayObservation(ULearningAgentsObservationSchema * Schema,const FLearningAgentsObservationSchemaElement Element,const int32 MaxNum,const int32 AttentionEncodingSize=32,const int32 AttentionHeadNum=4,const int32 ValueEncodingSize=32,const bool bActive=true,const FName Tag=TEXT ("ArrayObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252553)

Комментарий исходника

```
Specifies a new array observation. This represents an observation made up of an Array of some other observation. This Array can be variable in 
size (up to some fixed maximum size) and the order of elements is taken into consideration. Internally this observation uses Attention so can 
be slower to evaluate and more difficult to train than other observation types. For this reason it should be used sparingly.

@param Schema The Observation Schema
@param Element The sub-observation that represents elements of this array.
@param MaxNum The maximum number of elements that can be included in the array.
@param AttentionEncodingSize The encoding size used by the attention mechanism.
@param AttentionHeadNum The number of heads used by the attention mechanism.
@param ValueEncodingSize The output encoding size used by the attention mechanism.
@param bActive Whether to enable the observation as a valid network input. If set to inactive, this observation will be considered an empty observation. This flag allows easy toggles of specified observation.
@param Tag The tag of this new observation. Used during observation object validation and debugging.
@return The newly created observation schema element.
```

<a id="sym-253088"></a>

## ULearningAgentsObservations::SpecifyMapObservation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 695 · prototype

```
UE_API FLearningAgentsObservationSchemaElement ULearningAgentsObservations::SpecifyMapObservation(ULearningAgentsObservationSchema * Schema,const FLearningAgentsObservationSchemaElement KeyElement,const FLearningAgentsObservationSchemaElement ValueElement,const int32 MaxNum,const int32 AttentionEncodingSize=32,const int32 AttentionHeadNum=4,const int32 ValueEncodingSize=32,const bool bActive=true,const FName Tag=TEXT ("MapObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252554)

Комментарий исходника

```
Specifies a new map observation. This represents an observation made up of a Map of some other key and pair observations. This Map can be 
variable in size (up to some fixed maximum size) and elements are considered unordered. Internally this observation uses Attention so can
be slower to evaluate and more difficult to train than other observation types. For this reason it should be used sparingly.

@param Schema The Observation Schema
@param KeyElement The sub-observation that represents keys in this map.
@param ValueElement The sub-observation that represents values in this map.
@param MaxNum The maximum number of elements that can be included in the map.
@param AttentionEncodingSize The encoding size used by the attention mechanism.
@param AttentionHeadNum The number of heads used by the attention mechanism.
@param ValueEncodingSize The output encoding size used by the attention mechanism.
@param bActive Whether to enable the observation as a valid network input. If set to inactive, this observation will be considered an empty observation. This flag allows easy toggles of specified observation.
@param Tag The tag of this new observation. Used during observation object validation and debugging.
@return The newly created observation schema element.
```

<a id="sym-253089"></a>

## ULearningAgentsObservations::SpecifyEnumObservation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 708 · prototype

```
UE_API FLearningAgentsObservationSchemaElement ULearningAgentsObservations::SpecifyEnumObservation(ULearningAgentsObservationSchema * Schema,const UEnum * Enum,const bool bActive=true,const FName Tag=TEXT ("EnumObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252555)

Комментарий исходника

```
Specifies a new enum observation. This represents an exclusive choice from elements of the given Enum. To use this with an Enum defined in C++
use the FindEnumByName convenience function.

@param Schema The Observation Schema
@param Enum The enum type to use.
@param bActive Whether to enable the observation as a valid network input. If set to inactive, this observation will be considered an empty observation. This flag allows easy toggles of specified observation.
@param Tag The tag of this new observation. Used during observation object validation and debugging.
@return The newly created observation schema element.
```

<a id="sym-253090"></a>

## ULearningAgentsObservations::SpecifyBitmaskObservation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 721 · prototype

```
UE_API FLearningAgentsObservationSchemaElement ULearningAgentsObservations::SpecifyBitmaskObservation(ULearningAgentsObservationSchema * Schema,const UEnum * Enum,const bool bActive=true,const FName Tag=TEXT ("BitmaskObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252556)

Комментарий исходника

```
Specifies a new bitmask observation. This represents an inclusive choice from elements of the given Enum. To use this with an Enum defined in
C++ use the FindEnumByName convenience function.

@param Schema The Observation Schema
@param Enum The enum type to use.
@param bActive Whether to enable the observation as a valid network input. If set to inactive, this observation will be considered an empty observation. This flag allows easy toggles of specified observation.
@param Tag The tag of this new observation. Used during observation object validation and debugging.
@return The newly created observation schema element.
```

<a id="sym-253091"></a>

## ULearningAgentsObservations::SpecifyOptionalObservation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 734 · prototype

```
UE_API FLearningAgentsObservationSchemaElement ULearningAgentsObservations::SpecifyOptionalObservation(ULearningAgentsObservationSchema * Schema,const FLearningAgentsObservationSchemaElement Element,const int32 EncodingSize=128,const bool bActive=true,const FName Tag=TEXT ("OptionalObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252557)

Комментарий исходника

```
Specifies a new optional observation. This represents an observation which may or may not be provided.

@param Schema The Observation Schema
@param Elements The sub-observation that may or may not be provided.
@param EncodingSize The encoding size used to encode this sub-observation.
@param bActive Whether to enable the observation as a valid network input. If set to inactive, this observation will be considered an empty observation. This flag allows easy toggles of specified observation.
@param Tag The tag of this new observation. Used during observation object validation and debugging.
@return The newly created observation schema element.
```

<a id="sym-253092"></a>

## ULearningAgentsObservations::SpecifyEitherObservation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 748 · prototype

```
UE_API FLearningAgentsObservationSchemaElement ULearningAgentsObservations::SpecifyEitherObservation(ULearningAgentsObservationSchema * Schema,const FLearningAgentsObservationSchemaElement A,const FLearningAgentsObservationSchemaElement B,const int32 EncodingSize=128,const bool bActive=true,const FName Tag=TEXT ("EitherObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252558)

Комментарий исходника

```
Specifies a new either observation. This represents an observation which will be either sub-observation A or sub-observation B.

@param Schema The Observation Schema
@param A The first sub-observation.
@param A The second sub-observation.
@param EncodingSize The encoding size used to encode each sub-observation.
@param bActive Whether to enable the observation as a valid network input. If set to inactive, this observation will be considered an empty observation. This flag allows easy toggles of specified observation.
@param Tag The tag of this new observation. Used during observation object validation and debugging.
@return The newly created observation schema element.
```

<a id="sym-253093"></a>

## ULearningAgentsObservations::SpecifyEncodingObservation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 764 · prototype

```
UE_API FLearningAgentsObservationSchemaElement ULearningAgentsObservations::SpecifyEncodingObservation(ULearningAgentsObservationSchema * Schema,const FLearningAgentsObservationSchemaElement Element,const int32 EncodingSize=128,const int32 HiddenLayerNum=1,const ELearningAgentsActivationFunction ActivationFunction=ELearningAgentsActivationFunction::ELU,const bool bActive=true,const FName Tag=TEXT ("EncodingObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252559)

Комментарий исходника

```
Specifies a new encoding observation. This represents an observation which will be an encoding of another sub-observation using a small neural
network.

@param Schema The Observation Schema
@param Element The sub-observation to be encoded.
@param EncodingSize The encoding size used to encode this sub-observation.
@param HiddenLayerNum The number of hidden layers used to encode this sub-observation.
@param ActivationFunction The activation function used to encode this sub-observation.
@param bActive Whether to enable the observation as a valid network input. If set to inactive, this observation will be considered an empty observation. This flag allows easy toggles of specified observation.
@param Tag The tag of this new observation. Used during observation object validation and debugging.
@return The newly created observation schema element.
```

<a id="sym-253094"></a>

## ULearningAgentsObservations::SpecifyBoolObservation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 775 · prototype

```
UE_API FLearningAgentsObservationSchemaElement ULearningAgentsObservations::SpecifyBoolObservation(ULearningAgentsObservationSchema * Schema,const bool bActive=true,const FName Tag=TEXT ("BoolObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252560)

Комментарий исходника

```
Specifies a new bool observation. A true or false observation.

@param Schema The Observation Schema
@param bActive Whether to enable the observation as a valid network input. If set to inactive, this observation will be considered an empty observation. This flag allows easy toggles of specified observation.
@param Tag The tag of this new observation. Used during observation object validation and debugging.
@return The newly created observation schema element.
```

<a id="sym-253095"></a>

## ULearningAgentsObservations::SpecifyConv1dObservation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 788 · prototype

```
UE_API FLearningAgentsObservationSchemaElement ULearningAgentsObservations::SpecifyConv1dObservation(ULearningAgentsObservationSchema * Schema,const FLearningAgentsObservationSchemaElement Element,const FConv1dObservationParams & Conv1dParams,const bool bActive=true,const FName Tag=TEXT ("Conv1dObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252561)

Комментарий исходника

```
Specifies a new 1d convolution observation of another observation (Flat buffer input, Channel x Length).

@param Schema The Observation Schema
@param Element The sub-observation to be convolved.
@param FConv1dObservationParams The convolution parameters.
@param bActive Whether to enable the observation as a valid network input. If set to inactive, this observation will be considered an empty observation. This flag allows easy toggles of specified observation.
@param Tag The tag of this new observation. Used during observation object validation and debugging.
@return The newly created observation schema element.
```

<a id="sym-253096"></a>

## ULearningAgentsObservations::SpecifyConv2dObservation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 801 · prototype

```
UE_API FLearningAgentsObservationSchemaElement ULearningAgentsObservations::SpecifyConv2dObservation(ULearningAgentsObservationSchema * Schema,const FLearningAgentsObservationSchemaElement Element,const FConv2dObservationParams & Conv2dParams,const bool bActive=true,const FName Tag=TEXT ("Conv2dObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252562)

Комментарий исходника

```
Specifies a new 2d convolution observation of another observation (Flat buffer input, Channels x Input Height x Input Width), Zeros Padding.

@param Schema The Observation Schema
@param Element The sub-observation to be convolved.
@param FConv2dObservationParams The convolution parameters.
@param bActive Whether to enable the observation as a valid network input. If set to inactive, this observation will be considered an empty observation. This flag allows easy toggles of specified observation.
@param Tag The tag of this new observation. Used during observation object validation and debugging.
@return The newly created observation schema element.
```

<a id="sym-253097"></a>

## ULearningAgentsObservations::SpecifyFloatObservation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 814 · prototype

```
UE_API FLearningAgentsObservationSchemaElement ULearningAgentsObservations::SpecifyFloatObservation(ULearningAgentsObservationSchema * Schema,const FLearningAgentsFloatObservationNormalizationSettings & NormalizationSettings=FLearningAgentsFloatObservationNormalizationSettings (),const bool bActive=true,const FName Tag=TEXT ("FloatObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252563)

Комментарий исходника

```
Specifies a new float observation. A simple observation which can be used as a catch-all for situations where a
type-specific observation does not exist.

@param Schema The Observation Schema
@param NormalizationSettings The normalization used to normalize this observation.
@param bActive Whether to enable the observation as a valid network input. If set to inactive, this observation will be considered an empty observation. This flag allows easy toggles of specified observation.
@param Tag The tag of this new observation. Used during observation object validation and debugging.
@return The newly created observation schema element.
```

<a id="sym-253098"></a>

## ULearningAgentsObservations::SpecifyLocationObservation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 826 · prototype

```
UE_API FLearningAgentsObservationSchemaElement ULearningAgentsObservations::SpecifyLocationObservation(ULearningAgentsObservationSchema * Schema,const FLearningAgentsVectorObservationNormalizationSettings & NormalizationSettings=FLearningAgentsVectorObservationNormalizationSettings (),const bool bActive=true,const FName Tag=TEXT ("LocationObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252564)

Комментарий исходника

```
Specifies a new location observation. Allows an agent to observe the location of some entity.

@param Schema The Observation Schema
@param NormalizationSettings The normalization used to normalize this observation in cm.
@param bActive Whether to enable the observation as a valid network input. If set to inactive, this observation will be considered an empty observation. This flag allows easy toggles of specified observation.
@param Tag The tag of this new observation. Used during observation object validation and debugging.
@return The newly created observation schema element.
```

<a id="sym-253099"></a>

## ULearningAgentsObservations::SpecifyRotationObservation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 838 · prototype

```
UE_API FLearningAgentsObservationSchemaElement ULearningAgentsObservations::SpecifyRotationObservation(ULearningAgentsObservationSchema * Schema,const bool bActive=true,const FName Tag=TEXT ("RotationObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252565)

Комментарий исходника

```
Specifies a new rotation observation. Allows an agent to observe the rotation of some entity. Rotations are encoded as two columns of the
rotation matrix to ensure there is no discontinuity in the encoding.

@param Schema The Observation Schema
@param bActive Whether to enable the observation as a valid network input. If set to inactive, this observation will be considered an empty observation. This flag allows easy toggles of specified observation.
@param Tag The tag of this new observation. Used during observation object validation and debugging.
@return The newly created observation schema element.
```

<a id="sym-253100"></a>

## ULearningAgentsObservations::SpecifyScaleObservation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 850 · prototype

```
UE_API FLearningAgentsObservationSchemaElement ULearningAgentsObservations::SpecifyScaleObservation(ULearningAgentsObservationSchema * Schema,const bool bActive=true,const FName Tag=TEXT ("ScaleObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252566)

Комментарий исходника

```
Specifies a new scale observation. Allows an agent to observe the scale of some entity. Negative scales are not supported by this observation
type.

@param Schema The Observation Schema
@param bActive Whether to enable the observation as a valid network input. If set to inactive, this observation will be considered an empty observation. This flag allows easy toggles of specified observation.
@param Tag The tag of this new observation. Used during observation object validation and debugging.
@return The newly created observation schema element.
```

<a id="sym-253101"></a>

## ULearningAgentsObservations::SpecifyTransformObservation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 862 · prototype

```
UE_API FLearningAgentsObservationSchemaElement ULearningAgentsObservations::SpecifyTransformObservation(ULearningAgentsObservationSchema * Schema,const FLearningAgentsVectorObservationNormalizationSettings & NormalizationSettings=FLearningAgentsVectorObservationNormalizationSettings (),const bool bActive=true,const FName Tag=TEXT ("TransformObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252567)

Комментарий исходника

```
Specifies a new transform observation. Allows an agent to observe the transform of some entity.

@param Schema The Observation Schema
@param NormalizationSettings The normalization used to normalize the Location part of this transform observation in cm.
@param bActive Whether to enable the observation as a valid network input. If set to inactive, this observation will be considered an empty observation. This flag allows easy toggles of specified observation.
@param Tag The tag of this new observation. Used during observation object validation and debugging.
@return The newly created observation schema element.
```

<a id="sym-253102"></a>

## ULearningAgentsObservations::SpecifyAngleObservation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 874 · prototype

```
UE_API FLearningAgentsObservationSchemaElement ULearningAgentsObservations::SpecifyAngleObservation(ULearningAgentsObservationSchema * Schema,const bool bActive=true,const FName Tag=TEXT ("AngleObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252568)

Комментарий исходника

```
Specifies a new angle observation. This will be encoded as a 2-dimension Cartesian vector so that 0 and 350 are close to each other in the
encoded space.

@param Schema The Observation Schema
@param bActive Whether to enable the observation as a valid network input. If set to inactive, this observation will be considered an empty observation. This flag allows easy toggles of specified observation.
@param Tag The tag of this new observation. Used during observation object validation and debugging.
@return The newly created observation schema element.SpecifyAngleObservation
```

<a id="sym-253103"></a>

## ULearningAgentsObservations::SpecifyVelocityObservation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 886 · prototype

```
UE_API FLearningAgentsObservationSchemaElement ULearningAgentsObservations::SpecifyVelocityObservation(ULearningAgentsObservationSchema * Schema,const FLearningAgentsVectorObservationNormalizationSettings & NormalizationSettings=FLearningAgentsVectorObservationNormalizationSettings (),const bool bActive=true,const FName Tag=TEXT ("VelocityObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252569)

Комментарий исходника

```
Specifies a new velocity observation. Allows an agent to observe the velocity of some entity.

@param Schema The Observation Schema
@param VelocityScale The scale used to normalize this observation in cm/s.
@param bActive Whether to enable the observation as a valid network input. If set to inactive, this observation will be considered an empty observation. This flag allows easy toggles of specified observation.
@param Tag The tag of this new observation. Used during observation object validation and debugging.
@return The newly created observation schema element.
```

<a id="sym-253104"></a>

## ULearningAgentsObservations::SpecifyDirectionObservation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 897 · prototype

```
UE_API FLearningAgentsObservationSchemaElement ULearningAgentsObservations::SpecifyDirectionObservation(ULearningAgentsObservationSchema * Schema,const bool bActive=true,const FName Tag=TEXT ("DirectionObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252570)

Комментарий исходника

```
Specifies a new direction observation. Allows an agent to observe the direction of some entity.

@param Schema The Observation Schema
@param bActive Whether to enable the observation as a valid network input. If set to inactive, this observation will be considered an empty observation. This flag allows easy toggles of specified observation.
@param Tag The tag of this new observation. Used during observation object validation and debugging.
@return The newly created observation schema element.
```

<a id="sym-253105"></a>

## ULearningAgentsObservations::SpecifyLocationAlongSplineObservation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 910 · prototype

```
UE_API FLearningAgentsObservationSchemaElement ULearningAgentsObservations::SpecifyLocationAlongSplineObservation(ULearningAgentsObservationSchema * Schema,const FLearningAgentsVectorObservationNormalizationSettings & NormalizationSettings=FLearningAgentsVectorObservationNormalizationSettings (),const bool bActive=true,const FName Tag=TEXT ("LocationAlongSplineObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252571)

Комментарий исходника

```
Specifies a new location along spline observation. This observes the location of the spline at the given distance along that spline.

@param Schema The Observation Schema
@param LocationScale The scale used to normalize this observation in cm.
@param bActive Whether to enable the observation as a valid network input. If set to inactive, this observation will be considered an empty observation. This flag allows easy toggles of specified observation.
@param Tag The tag of this new observation. Used during observation object validation and debugging.
@param NormalizationSettings Optional normalization settings containing per-element Scales, Biases, and whether to apply normalization.
@return The newly created observation schema element.
```

<a id="sym-253106"></a>

## ULearningAgentsObservations::SpecifyProportionAlongSplineObservation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 923 · prototype

```
UE_API FLearningAgentsObservationSchemaElement ULearningAgentsObservations::SpecifyProportionAlongSplineObservation(ULearningAgentsObservationSchema * Schema,const bool bActive=true,const FName Tag=TEXT ("ProportionAlongSplineObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252572)

Комментарий исходника

```
Specifies a new proportion along spline observation. This observes the proportion along a spline at the given distance. For looped splines
this will be treated effectively like an angle between 0 and 360 degrees and encoded appropriately so that 0 and 350 are close to each other in the
encoded space, while for non-looped splines this will be treated as a value between 0 and 1.

@param Schema The Observation Schema
@param bActive Whether to enable the observation as a valid network input. If set to inactive, this observation will be considered an empty observation. This flag allows easy toggles of specified observation.
@param Tag The tag of this new observation. Used during observation object validation and debugging.
@return The newly created observation schema element.
```

<a id="sym-253107"></a>

## ULearningAgentsObservations::SpecifyDirectionAlongSplineObservation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 934 · prototype

```
UE_API FLearningAgentsObservationSchemaElement ULearningAgentsObservations::SpecifyDirectionAlongSplineObservation(ULearningAgentsObservationSchema * Schema,const bool bActive=true,const FName Tag=TEXT ("DirectionAlongSplineObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252573)

Комментарий исходника

```
Specifies a new direction along spline observation. This observes the direction of the spline at the given distance along that spline.

@param Schema The Observation Schema
@param bActive Whether to enable the observation as a valid network input. If set to inactive, this observation will be considered an empty observation. This flag allows easy toggles of specified observation.
@param Tag The tag of this new observation. Used during observation object validation and debugging.
@return The newly created observation schema element.
```

<a id="sym-253108"></a>

## ULearningAgentsObservations::SpecifyProportionAlongRayObservation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 946 · prototype

```
UE_API FLearningAgentsObservationSchemaElement ULearningAgentsObservations::SpecifyProportionAlongRayObservation(ULearningAgentsObservationSchema * Schema,const bool bActive=true,const FName Tag=TEXT ("ProportionAlongRayObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252574)

Комментарий исходника

```
Specifies a new proportion along ray observation. This observes how far a you can travel along a ray before collision. Rays that can travel
the full distance are encoded as zero, while rays that collide instantly are encoded as one.

@param Schema The Observation Schema
@param bActive Whether to enable the observation as a valid network input. If set to inactive, this observation will be considered an empty observation. This flag allows easy toggles of specified observation.
@param Tag The tag of this new observation. Used during observation object validation and debugging.
@return The newly created observation schema element.
```

<a id="sym-253109"></a>

## ULearningAgentsObservations::SpecifyLidarObservation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 958 · prototype

```
UE_API FLearningAgentsObservationSchemaElement ULearningAgentsObservations::SpecifyLidarObservation(ULearningAgentsObservationSchema * Schema,const bool bActive=true,const FName Tag=TEXT ("LidarObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252575)

Комментарий исходника

```
Specifies a new LiDAR observation. This observes how far a you can travel along a ray before collision. Rays that can travel
the full distance are encoded as one, while rays that collide instantly are encoded as zero.

@param Schema The Observation Schema
@param bActive Whether to enable the observation as a valid network input. If set to inactive, this observation will be considered an empty observation. This flag allows easy toggles of specified observation.
@param Tag The tag of this new observation. Used during observation object validation and debugging.
@return The newly created observation schema element.
```

<a id="sym-253110"></a>

## ULearningAgentsObservations::MakeNullObservation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 970 · prototype

```
UE_API FLearningAgentsObservationObjectElement ULearningAgentsObservations::MakeNullObservation(ULearningAgentsObservationObject * Object,const FName Tag=TEXT ("NullObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252577)

Комментарий исходника

```
Make a new null observation.

@param Object The Observation Object
@param Tag The tag of the corresponding observation. Must match the tag given during Specify.
@return The newly created observation object element.
```

<a id="sym-253111"></a>

## ULearningAgentsObservations::MakeContinuousObservation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 987 · prototype

```
UE_API FLearningAgentsObservationObjectElement ULearningAgentsObservations::MakeContinuousObservation(ULearningAgentsObservationObject * Object,const TArray<float> & Values,const bool bActive=true,const FName Tag=TEXT ("ContinuousObservation"),const FLearningAgentsObservationVisualLoggerSettings & VisualLoggerSettings=FLearningAgentsObservationVisualLoggerSettings ())
```

[Разбор связанной реализации](symbols-0253.md#sym-252578)

Комментарий исходника

```
Make a new continuous observation. The size of Values must match the Size given during Specify.

@param Object The Observation Object
@param Values The observation values.
@param bActive Whether the observation should be considered active. Must match the value given during Specify.
@param Tag The tag of the corresponding observation. Must match the tag given during Specify.
@param bVisualLoggerEnabled When true, debug data will be sent to the visual logger.
@param VisualLoggerListener The listener object which is making this observation. This must be set to use logging.
@param VisualLoggerAgentId The agent id associated with this observation.
@param VisualLoggerLocation A location for the visual logger information in the world.
@param VisualLoggerColor The color for the visual logger display.
@return The newly created observation object element.
```

<a id="sym-253112"></a>

## ULearningAgentsObservations::MakeContinuousObservationFromArrayView

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 1008 · prototype

```
UE_API FLearningAgentsObservationObjectElement ULearningAgentsObservations::MakeContinuousObservationFromArrayView(ULearningAgentsObservationObject * Object,const TArrayView<const float> Values,const bool bActive=true,const FName Tag=TEXT ("ContinuousObservation"),const FLearningAgentsObservationVisualLoggerSettings & VisualLoggerSettings=FLearningAgentsObservationVisualLoggerSettings ())
```

[Разбор связанной реализации](symbols-0253.md#sym-252579)

Комментарий исходника

```
Make a new continuous observation. The size of Values must match the Size given during Specify.

@param Object The Observation Object
@param Values The observation values.
@param bActive Whether the observation should be considered active. Must match the value given during Specify.
@param Tag The tag of the corresponding observation. Must match the tag given during Specify.
@param bVisualLoggerEnabled When true, debug data will be sent to the visual logger.
@param VisualLoggerListener The listener object which is making this observation. This must be set to use logging.
@param VisualLoggerAgentId The agent id associated with this observation.
@param VisualLoggerLocation A location for the visual logger information in the world.
@param VisualLoggerColor The color for the visual logger display.
@return The newly created observation object element.
```

<a id="sym-253113"></a>

## ULearningAgentsObservations::MakeExclusiveDiscreteObservation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 1030 · prototype

```
UE_API FLearningAgentsObservationObjectElement ULearningAgentsObservations::MakeExclusiveDiscreteObservation(ULearningAgentsObservationObject * Object,const int32 DiscreteIndex,const bool bActive=true,const FName Tag=TEXT ("ExclusiveDiscreteObservation"),const FLearningAgentsObservationVisualLoggerSettings & VisualLoggerSettings=FLearningAgentsObservationVisualLoggerSettings ())
```

[Разбор связанной реализации](symbols-0253.md#sym-252580)

Комментарий исходника

```
Make a new exclusive discrete observation.

@param Object The Observation Object
@param DiscreteIndex The index of the discrete observation.
@param bActive Whether the observation should be considered active. Must match the value given during Specify.
@param Tag The tag of the corresponding observation. Must match the tag given during Specify.
@param bVisualLoggerEnabled When true, debug data will be sent to the visual logger.
@param VisualLoggerListener The listener object which is making this observation. This must be set to use logging.
@param VisualLoggerAgentId The agent id associated with this observation.
@param VisualLoggerLocation A location for the visual logger information in the world.
@param VisualLoggerColor The color for the visual logger display.
@return The newly created observation object element.
```

<a id="sym-253114"></a>

## ULearningAgentsObservations::MakeInclusiveDiscreteObservation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 1052 · prototype

```
UE_API FLearningAgentsObservationObjectElement ULearningAgentsObservations::MakeInclusiveDiscreteObservation(ULearningAgentsObservationObject * Object,const TArray<int32> & DiscreteIndices,const bool bActive=true,const FName Tag=TEXT ("InclusiveDiscreteObservation"),const FLearningAgentsObservationVisualLoggerSettings & VisualLoggerSettings=FLearningAgentsObservationVisualLoggerSettings ())
```

[Разбор связанной реализации](symbols-0253.md#sym-252581)

Комментарий исходника

```
Make a new inclusive discrete observation.

@param Object The Observation Object
@param DiscreteIndices The indices of the discrete observations.
@param bActive Whether the observation should be considered active. Must match the value given during Specify.
@param Tag The tag of the corresponding observation. Must match the tag given during Specify.
@param bVisualLoggerEnabled When true, debug data will be sent to the visual logger.
@param VisualLoggerListener The listener object which is making this observation. This must be set to use logging.
@param VisualLoggerAgentId The agent id associated with this observation.
@param VisualLoggerLocation A location for the visual logger information in the world.
@param VisualLoggerColor The color for the visual logger display.
@return The newly created observation object element.
```

<a id="sym-253115"></a>

## ULearningAgentsObservations::MakeInclusiveDiscreteObservationFromArrayView

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 1073 · prototype

```
UE_API FLearningAgentsObservationObjectElement ULearningAgentsObservations::MakeInclusiveDiscreteObservationFromArrayView(ULearningAgentsObservationObject * Object,const TArrayView<const int32> DiscreteIndices,const bool bActive=true,const FName Tag=TEXT ("InclusiveDiscreteObservation"),const FLearningAgentsObservationVisualLoggerSettings & VisualLoggerSettings=FLearningAgentsObservationVisualLoggerSettings ())
```

[Разбор связанной реализации](symbols-0253.md#sym-252582)

Комментарий исходника

```
Make a new inclusive discrete observation.

@param Object The Observation Object
@param DiscreteIndices The indices of the discrete observations.
@param bActive Whether the observation should be considered active. Must match the value given during Specify.
@param Tag The tag of the corresponding observation. Must match the tag given during Specify.
@param bVisualLoggerEnabled When true, debug data will be sent to the visual logger.
@param VisualLoggerListener The listener object which is making this observation. This must be set to use logging.
@param VisualLoggerAgentId The agent id associated with this observation.
@param VisualLoggerLocation A location for the visual logger information in the world.
@param VisualLoggerColor The color for the visual logger display.
@return The newly created observation object element.
```

<a id="sym-253116"></a>

## ULearningAgentsObservations::MakeNamedExclusiveDiscreteObservation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 1095 · prototype

```
UE_API FLearningAgentsObservationObjectElement ULearningAgentsObservations::MakeNamedExclusiveDiscreteObservation(ULearningAgentsObservationObject * Object,const FName ElementName,const bool bActive=true,const FName Tag=TEXT ("NamedExclusiveDiscreteObservation"),const FLearningAgentsObservationVisualLoggerSettings & VisualLoggerSettings=FLearningAgentsObservationVisualLoggerSettings ())
```

[Разбор связанной реализации](symbols-0253.md#sym-252583)

Комментарий исходника

```
Make a new named exclusive discrete observation.

@param Object The Observation Object
@param ElementName The name of the discrete observation.
@param bActive Whether the observation should be considered active. Must match the value given during Specify.
@param Tag The tag of the corresponding observation. Must match the tag given during Specify.
@param bVisualLoggerEnabled When true, debug data will be sent to the visual logger.
@param VisualLoggerListener The listener object which is making this observation. This must be set to use logging.
@param VisualLoggerAgentId The agent id associated with this observation.
@param VisualLoggerLocation A location for the visual logger information in the world.
@param VisualLoggerColor The color for the visual logger display.
@return The newly created observation object element.
```

<a id="sym-253117"></a>

## ULearningAgentsObservations::MakeNamedInclusiveDiscreteObservation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 1117 · prototype

```
UE_API FLearningAgentsObservationObjectElement ULearningAgentsObservations::MakeNamedInclusiveDiscreteObservation(ULearningAgentsObservationObject * Object,const TArray<FName> & ElementNames,const bool bActive=true,const FName Tag=TEXT ("NamedInclusiveDiscreteObservation"),const FLearningAgentsObservationVisualLoggerSettings & VisualLoggerSettings=FLearningAgentsObservationVisualLoggerSettings ())
```

[Разбор связанной реализации](symbols-0253.md#sym-252584)

Комментарий исходника

```
Make a new named inclusive discrete observation.

@param Object The Observation Object
@param ElementNames The names of the discrete observations.
@param bActive Whether the observation should be considered active. Must match the value given during Specify.
@param Tag The tag of the corresponding observation. Must match the tag given during Specify.
@param bVisualLoggerEnabled When true, debug data will be sent to the visual logger.
@param VisualLoggerListener The listener object which is making this observation. This must be set to use logging.
@param VisualLoggerAgentId The agent id associated with this observation.
@param VisualLoggerLocation A location for the visual logger information in the world.
@param VisualLoggerColor The color for the visual logger display.
@return The newly created observation object element.
```

<a id="sym-253118"></a>

## ULearningAgentsObservations::MakeNamedInclusiveDiscreteObservationFromArrayView

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 1138 · prototype

```
UE_API FLearningAgentsObservationObjectElement ULearningAgentsObservations::MakeNamedInclusiveDiscreteObservationFromArrayView(ULearningAgentsObservationObject * Object,const TArrayView<const FName> ElementNames,const bool bActive=true,const FName Tag=TEXT ("NamedInclusiveDiscreteObservation"),const FLearningAgentsObservationVisualLoggerSettings & VisualLoggerSettings=FLearningAgentsObservationVisualLoggerSettings ())
```

[Разбор связанной реализации](symbols-0253.md#sym-252585)

Комментарий исходника

```
Make a new named inclusive discrete observation.

@param Object The Observation Object
@param ElementNames The names of the discrete observations.
@param bActive Whether the observation should be considered active. Must match the value given during Specify.
@param Tag The tag of the corresponding observation. Must match the tag given during Specify.
@param bVisualLoggerEnabled When true, debug data will be sent to the visual logger.
@param VisualLoggerListener The listener object which is making this observation. This must be set to use logging.
@param VisualLoggerAgentId The agent id associated with this observation.
@param VisualLoggerLocation A location for the visual logger information in the world.
@param VisualLoggerColor The color for the visual logger display.
@return The newly created observation object element.
```

<a id="sym-253119"></a>

## ULearningAgentsObservations::MakeCountObservation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 1161 · prototype

```
UE_API FLearningAgentsObservationObjectElement ULearningAgentsObservations::MakeCountObservation(ULearningAgentsObservationObject * Object,const int32 Num,const int32 MaxNum,const bool bActive=true,const FName Tag=TEXT ("CountObservation"),const FLearningAgentsObservationVisualLoggerSettings & VisualLoggerSettings=FLearningAgentsObservationVisualLoggerSettings ())
```

[Разбор связанной реализации](symbols-0253.md#sym-252586)

Комментарий исходника

```
Make a new count observation.

@param Object The Observation Object
@param Num The number of items. Must be less than or equal to MaxNum.
@param MaxNum The maximum number of items possible.
@param bActive Whether the observation should be considered active. Must match the value given during Specify.
@param Tag The tag of the corresponding observation. Must match the tag given during Specify.
@param bVisualLoggerEnabled When true, debug data will be sent to the visual logger.
@param VisualLoggerListener The listener object which is making this observation. This must be set to use logging.
@param VisualLoggerAgentId The agent id associated with this observation.
@param VisualLoggerLocation A location for the visual logger information in the world.
@param VisualLoggerColor The color for the visual logger display.
@return The newly created observation object element.
```

<a id="sym-253120"></a>

## ULearningAgentsObservations::MakeStructObservation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 1179 · prototype

```
UE_API FLearningAgentsObservationObjectElement ULearningAgentsObservations::MakeStructObservation(ULearningAgentsObservationObject * Object,const TMap<FName,FLearningAgentsObservationObjectElement> & Elements,const bool bActive=true,const FName Tag=TEXT ("StructObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252587)

Комментарий исходника

```
Make a new struct observation.

@param Object The Observation Object
@param Elements The named sub-observations. Must match what was given during Specify.
@param bActive Whether the observation should be considered active. Must match the value given during Specify.
@param Tag The tag of the corresponding observation. Must match the tag given during Specify.
@return The newly created observation object element.
```

<a id="sym-253121"></a>

## ULearningAgentsObservations::MakeStructObservationFromArrays

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 1192 · prototype

```
UE_API FLearningAgentsObservationObjectElement ULearningAgentsObservations::MakeStructObservationFromArrays(ULearningAgentsObservationObject * Object,const TArray<FName> & ElementNames,const TArray<FLearningAgentsObservationObjectElement> & Elements,const bool bActive=true,const FName Tag=TEXT ("StructObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252588)

Комментарий исходника

```
Make a new struct observation.

@param Object The Observation Object
@param ElementNames The names of the sub-observations. Must match what was given during Specify.
@param Elements The corresponding sub-observations. Must match what was given during Specify.
@param bActive Whether the observation should be considered active. Must match the value given during Specify.
@param Tag The tag of the corresponding observation. Must match the tag given during Specify.
@return The newly created observation object element.
```

<a id="sym-253122"></a>

## ULearningAgentsObservations::MakeStructObservationFromArrayViews

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 1204 · prototype

```
UE_API FLearningAgentsObservationObjectElement ULearningAgentsObservations::MakeStructObservationFromArrayViews(ULearningAgentsObservationObject * Object,const TArrayView<const FName> ElementNames,const TArrayView<const FLearningAgentsObservationObjectElement> Elements,const bool bActive=true,const FName Tag=TEXT ("StructObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252589)

Комментарий исходника

```
Make a new struct observation.

@param Object The Observation Object
@param ElementNames The names of the sub-observations. Must match what was given during Specify.
@param Elements The corresponding sub-observations. Must match what was given during Specify.
@param bActive Whether the observation should be considered active. Must match the value given during Specify.
@param Tag The tag of the corresponding observation. Must match the tag given during Specify.
@return The newly created observation object element.
```

<a id="sym-253123"></a>

## ULearningAgentsObservations::MakeExclusiveUnionObservation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 1217 · prototype

```
UE_API FLearningAgentsObservationObjectElement ULearningAgentsObservations::MakeExclusiveUnionObservation(ULearningAgentsObservationObject * Object,const FName ElementName,const FLearningAgentsObservationObjectElement Element,const bool bActive=true,const FName Tag=TEXT ("ExclusiveUnionObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252590)

Комментарий исходника

```
Make a new exclusive union observation.

@param Object The Observation Object
@param ElementName The name of the chosen sub-observation.
@param Element The corresponding chosen sub-observation.
@param bActive Whether the observation should be considered active. Must match the value given during Specify.
@param Tag The tag of the corresponding observation. Must match the tag given during Specify.
@return The newly created observation object element.
```

<a id="sym-253124"></a>

## ULearningAgentsObservations::MakeInclusiveUnionObservation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 1229 · prototype

```
UE_API FLearningAgentsObservationObjectElement ULearningAgentsObservations::MakeInclusiveUnionObservation(ULearningAgentsObservationObject * Object,const TMap<FName,FLearningAgentsObservationObjectElement> & Elements,const bool bActive=true,const FName Tag=TEXT ("InclusiveUnionObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252591)

Комментарий исходника

```
Make a new inclusive union observation.

@param Object The Observation Object
@param Elements The chosen sub-observations.
@param bActive Whether the observation should be considered active. Must match the value given during Specify.
@param Tag The tag of the corresponding observation. Must match the tag given during Specify.
@return The newly created observation object element.
```

<a id="sym-253125"></a>

## ULearningAgentsObservations::MakeInclusiveUnionObservationFromArrays

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 1242 · prototype

```
UE_API FLearningAgentsObservationObjectElement ULearningAgentsObservations::MakeInclusiveUnionObservationFromArrays(ULearningAgentsObservationObject * Object,const TArray<FName> & ElementNames,const TArray<FLearningAgentsObservationObjectElement> & Elements,const bool bActive=true,const FName Tag=TEXT ("InclusiveUnionObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252592)

Комментарий исходника

```
Make a new inclusive union observation.

@param Object The Observation Object
@param ElementNames The names of the chosen sub-observations.
@param Elements The corresponding chosen sub-observations.
@param bActive Whether the observation should be considered active. Must match the value given during Specify.
@param Tag The tag of the corresponding observation. Must match the tag given during Specify.
@return The newly created observation object element.
```

<a id="sym-253126"></a>

## ULearningAgentsObservations::MakeInclusiveUnionObservationFromArrayViews

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 1254 · prototype

```
UE_API FLearningAgentsObservationObjectElement ULearningAgentsObservations::MakeInclusiveUnionObservationFromArrayViews(ULearningAgentsObservationObject * Object,const TArrayView<const FName> ElementNames,const TArrayView<const FLearningAgentsObservationObjectElement> Elements,const bool bActive=true,const FName Tag=TEXT ("InclusiveUnionObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252593)

Комментарий исходника

```
Make a new inclusive union observation.

@param Object The Observation Object
@param ElementNames The names of the chosen sub-observations.
@param Elements The corresponding chosen sub-observations.
@param bActive Whether the observation should be considered active. Must match the value given during Specify.
@param Tag The tag of the corresponding observation. Must match the tag given during Specify.
@return The newly created observation object element.
```

<a id="sym-253127"></a>

## ULearningAgentsObservations::MakeStaticArrayObservation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 1266 · prototype

```
UE_API FLearningAgentsObservationObjectElement ULearningAgentsObservations::MakeStaticArrayObservation(ULearningAgentsObservationObject * Object,const TArray<FLearningAgentsObservationObjectElement> & Elements,const bool bActive=true,const FName Tag=TEXT ("StaticArrayObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252594)

Комментарий исходника

```
Make a new static array observation.

@param Object The Observation Object
@param Elements The sub-observations. The number of elements here must match what was given during Specify.
@param bActive Whether the observation should be considered active. Must match the value given during Specify.
@param Tag The tag of the corresponding observation. Must match the tag given during Specify.
@return The newly created observation object element.
```

<a id="sym-253128"></a>

## ULearningAgentsObservations::MakeStaticArrayObservationFromArrayView

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 1277 · prototype

```
UE_API FLearningAgentsObservationObjectElement ULearningAgentsObservations::MakeStaticArrayObservationFromArrayView(ULearningAgentsObservationObject * Object,const TArrayView<const FLearningAgentsObservationObjectElement> Elements,const bool bActive=true,const FName Tag=TEXT ("StaticArrayObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252595)

Комментарий исходника

```
Make a new static array observation.

@param Object The Observation Object
@param Elements The sub-observations. The number of elements here must match what was given during Specify.
@param bActive Whether the observation should be considered active. Must match the value given during Specify.
@param Tag The tag of the corresponding observation. Must match the tag given during Specify.
@return The newly created observation object element.
```

<a id="sym-253129"></a>

## ULearningAgentsObservations::MakeSetObservation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 1289 · prototype

```
UE_API FLearningAgentsObservationObjectElement ULearningAgentsObservations::MakeSetObservation(ULearningAgentsObservationObject * Object,const TSet<FLearningAgentsObservationObjectElement> & Elements,const bool bActive=true,const FName Tag=TEXT ("SetObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252596)

Комментарий исходника

```
Make a new set observation.

@param Object The Observation Object
@param Elements The sub-observations. The number of elements here must be less than or equal to the maximum that was given during Specify.
@param bActive Whether the observation should be considered active. Must match the value given during Specify.
@param Tag The tag of the corresponding observation. Must match the tag given during Specify.
@return The newly created observation object element.
```

<a id="sym-253130"></a>

## ULearningAgentsObservations::MakeSetObservationFromArray

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 1301 · prototype

```
UE_API FLearningAgentsObservationObjectElement ULearningAgentsObservations::MakeSetObservationFromArray(ULearningAgentsObservationObject * Object,const TArray<FLearningAgentsObservationObjectElement> & Elements,const bool bActive=true,const FName Tag=TEXT ("SetObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252597)

Комментарий исходника

```
Make a new set observation.

@param Object The Observation Object
@param Elements The sub-observations. The number of elements here must be less than or equal to the maximum that was given during Specify.
@param bActive Whether the observation should be considered active. Must match the value given during Specify.
@param Tag The tag of the corresponding observation. Must match the tag given during Specify.
@return The newly created observation object element.
```

<a id="sym-253131"></a>

## ULearningAgentsObservations::MakeSetObservationFromArrayView

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 1312 · prototype

```
UE_API FLearningAgentsObservationObjectElement ULearningAgentsObservations::MakeSetObservationFromArrayView(ULearningAgentsObservationObject * Object,const TArrayView<const FLearningAgentsObservationObjectElement> Elements,const bool bActive=true,const FName Tag=TEXT ("SetObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252598)

Комментарий исходника

```
Make a new set observation.

@param Object The Observation Object
@param Elements The sub-observations. The number of elements here must be less than or equal to the maximum that was given during Specify.
@param bActive Whether the observation should be considered active. Must match the value given during Specify.
@param Tag The tag of the corresponding observation. Must match the tag given during Specify.
@return The newly created observation object element.
```

<a id="sym-253132"></a>

## ULearningAgentsObservations::MakePairObservation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 1325 · prototype

```
UE_API FLearningAgentsObservationObjectElement ULearningAgentsObservations::MakePairObservation(ULearningAgentsObservationObject * Object,const FLearningAgentsObservationObjectElement Key,const FLearningAgentsObservationObjectElement Value,const bool bActive=true,const FName Tag=TEXT ("PairObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252599)

Комментарий исходника

```
Make a new pair observation.

@param Object The Observation Object
@param Key The key sub-observation.
@param Key The value sub-observation.
@param bActive Whether the observation should be considered active. Must match the value given during Specify.
@param Tag The tag of the corresponding observation. Must match the tag given during Specify.
@return The newly created observation object element.
```

<a id="sym-253133"></a>

## ULearningAgentsObservations::MakeArrayObservation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 1338 · prototype

```
UE_API FLearningAgentsObservationObjectElement ULearningAgentsObservations::MakeArrayObservation(ULearningAgentsObservationObject * Object,const TArray<FLearningAgentsObservationObjectElement> & Elements,const int32 MaxNum,const bool bActive=true,const FName Tag=TEXT ("ArrayObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252600)

Комментарий исходника

```
Make a new array observation.

@param Object The Observation Object
@param Elements The sub-observations. The number of elements here must be less than or equal to the maximum that was given during Specify.
@param MaxNum The maximum number of elements possible for this observation. Must match what was given during Specify.
@param bActive Whether the observation should be considered active. Must match the value given during Specify.
@param Tag The tag of the corresponding observation. Must match the tag given during Specify.
@return The newly created observation object element.
```

<a id="sym-253134"></a>

## ULearningAgentsObservations::MakeArrayObservationFromArrayView

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 1350 · prototype

```
UE_API FLearningAgentsObservationObjectElement ULearningAgentsObservations::MakeArrayObservationFromArrayView(ULearningAgentsObservationObject * Object,const TArrayView<const FLearningAgentsObservationObjectElement> Elements,const int32 MaxNum,const bool bActive=true,const FName Tag=TEXT ("ArrayObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252601)

Комментарий исходника

```
Make a new array observation.

@param Object The Observation Object
@param Elements The sub-observations. The number of elements here must be less than or equal to the maximum that was given during Specify.
@param MaxNum The maximum number of elements possible for this observation. Must match what was given during Specify.
@param bActive Whether the observation should be considered active. Must match the value given during Specify.
@param Tag The tag of the corresponding observation. Must match the tag given during Specify.
@return The newly created observation object element.
```

<a id="sym-253135"></a>

## ULearningAgentsObservations::MakeMapObservation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 1362 · prototype

```
UE_API FLearningAgentsObservationObjectElement ULearningAgentsObservations::MakeMapObservation(ULearningAgentsObservationObject * Object,const TMap<FLearningAgentsObservationObjectElement,FLearningAgentsObservationObjectElement> & Map,const bool bActive=true,const FName Tag=TEXT ("MapObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252602)

Комментарий исходника

```
Make a new map observation.

@param Object The Observation Object
@param Elements The sub-observations. The number of elements here must be less than or equal to the maximum that was given during Specify.
@param bActive Whether the observation should be considered active. Must match the value given during Specify.
@param Tag The tag of the corresponding observation. Must match the tag given during Specify.
@return The newly created observation object element.
```

<a id="sym-253136"></a>

## ULearningAgentsObservations::MakeMapObservationFromArrays

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 1374 · prototype

```
UE_API FLearningAgentsObservationObjectElement ULearningAgentsObservations::MakeMapObservationFromArrays(ULearningAgentsObservationObject * Object,const TArray<FLearningAgentsObservationObjectElement> & Keys,const TArray<FLearningAgentsObservationObjectElement> & Values,const bool bActive=true,const FName Tag=TEXT ("MapObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252603)

Комментарий исходника

```
Make a new map observation.

@param Object The Observation Object
@param Elements The sub-observations. The number of elements here must be less than or equal to the maximum that was given during Specify.
@param bActive Whether the observation should be considered active. Must match the value given during Specify.
@param Tag The tag of the corresponding observation. Must match the tag given during Specify.
@return The newly created observation object element.
```

<a id="sym-253137"></a>

## ULearningAgentsObservations::MakeMapObservationFromArrayViews

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 1385 · prototype

```
UE_API FLearningAgentsObservationObjectElement ULearningAgentsObservations::MakeMapObservationFromArrayViews(ULearningAgentsObservationObject * Object,const TArrayView<const FLearningAgentsObservationObjectElement> Keys,const TArrayView<const FLearningAgentsObservationObjectElement> Values,const bool bActive=true,const FName Tag=TEXT ("MapObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252604)

Комментарий исходника

```
Make a new map observation.

@param Object The Observation Object
@param Elements The sub-observations. The number of elements here must be less than or equal to the maximum that was given during Specify.
@param bActive Whether the observation should be considered active. Must match the value given during Specify.
@param Tag The tag of the corresponding observation. Must match the tag given during Specify.
@return The newly created observation object element.
```

<a id="sym-253138"></a>

## ULearningAgentsObservations::MakeEnumObservation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 1403 · prototype

```
UE_API FLearningAgentsObservationObjectElement ULearningAgentsObservations::MakeEnumObservation(ULearningAgentsObservationObject * Object,const UEnum * Enum,const uint8 EnumValue,const bool bActive=true,const FName Tag=TEXT ("EnumObservation"),const FLearningAgentsObservationVisualLoggerSettings & VisualLoggerSettings=FLearningAgentsObservationVisualLoggerSettings ())
```

[Разбор связанной реализации](symbols-0253.md#sym-252605)

Комментарий исходника

```
Make a new enum observation.

@param Object The Observation Object
@param Enum The enum type for this observation. Must match what was given during Specify.
@param EnumValue The enum value.
@param bActive Whether the observation should be considered active. Must match the value given during Specify.
@param Tag The tag of the corresponding observation. Must match the tag given during Specify.
@param bVisualLoggerEnabled When true, debug data will be sent to the visual logger.
@param VisualLoggerListener The listener object which is making this observation. This must be set to use logging.
@param VisualLoggerAgentId The agent id associated with this observation.
@param VisualLoggerLocation A location for the visual logger information in the world.
@param VisualLoggerColor The color for the visual logger display.
@return The newly created observation object element.
```

<a id="sym-253139"></a>

## ULearningAgentsObservations::MakeBitmaskObservation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 1427 · prototype

```
UE_API FLearningAgentsObservationObjectElement ULearningAgentsObservations::MakeBitmaskObservation(ULearningAgentsObservationObject * Object,const UEnum * Enum,const int32 BitmaskValue,const bool bActive=true,const FName Tag=TEXT ("BitmaskObservation"),const FLearningAgentsObservationVisualLoggerSettings & VisualLoggerSettings=FLearningAgentsObservationVisualLoggerSettings ())
```

[Разбор связанной реализации](symbols-0253.md#sym-252606)

Комментарий исходника

```
Make a new bitmask observation.

@param Object The Observation Object
@param Enum The enum type for this observation. Must match what was given during Specify.
@param BitmaskValue The bitmask value.
@param bActive Whether the observation should be considered active. Must match the value given during Specify.
@param Tag The tag of the corresponding observation. Must match the tag given during Specify.
@param bVisualLoggerEnabled When true, debug data will be sent to the visual logger.
@param VisualLoggerListener The listener object which is making this observation. This must be set to use logging.
@param VisualLoggerAgentId The agent id associated with this observation.
@param VisualLoggerLocation A location for the visual logger information in the world.
@param VisualLoggerColor The color for the visual logger display.
@return The newly created observation object element.
```

<a id="sym-253140"></a>

## ULearningAgentsObservations::MakeOptionalObservation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 1446 · prototype

```
UE_API FLearningAgentsObservationObjectElement ULearningAgentsObservations::MakeOptionalObservation(ULearningAgentsObservationObject * Object,const FLearningAgentsObservationObjectElement Element,const ELearningAgentsOptionalObservation Option,const bool bActive=true,const FName Tag=TEXT ("OptionalObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252607)

Комментарий исходника

```
Make a new optional observation.

@param Object The Observation Object
@param Element The sub-observation given.
@param Option The indicator as to if this is observation should be used.
@param bActive Whether the observation should be considered active. Must match the value given during Specify.
@param Tag The tag of the corresponding observation. Must match the tag given during Specify.
@return The newly created observation object element.
```

<a id="sym-253141"></a>

## ULearningAgentsObservations::MakeOptionalNullObservation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 1457 · prototype

```
UE_API FLearningAgentsObservationObjectElement ULearningAgentsObservations::MakeOptionalNullObservation(ULearningAgentsObservationObject * Object,const bool bActive=true,const FName Tag=TEXT ("OptionalObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252608)

Комментарий исходника

```
Make a new null optional observation. Use this to provide a null optional observation.

@param Object The Observation Object
@param bActive Whether the observation should be considered active. Must match the value given during Specify.
@param Tag The tag of the corresponding observation. Must match the tag given during Specify.
@return The newly created observation object element.
```

<a id="sym-253142"></a>

## ULearningAgentsObservations::MakeOptionalValidObservation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 1469 · prototype

```
UE_API FLearningAgentsObservationObjectElement ULearningAgentsObservations::MakeOptionalValidObservation(ULearningAgentsObservationObject * Object,const FLearningAgentsObservationObjectElement Element,const bool bActive=true,const FName Tag=TEXT ("OptionalObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252609)

Комментарий исходника

```
Make a new valid optional observation. Use this to provide a valid optional observation.

@param Object The Observation Object
@param Element The sub-observation given.
@param bActive Whether the observation should be considered active. Must match the value given during Specify.
@param Tag The tag of the corresponding observation. Must match the tag given during Specify.
@return The newly created observation object element.
```

<a id="sym-253143"></a>

## ULearningAgentsObservations::MakeEitherObservation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 1482 · prototype

```
UE_API FLearningAgentsObservationObjectElement ULearningAgentsObservations::MakeEitherObservation(ULearningAgentsObservationObject * Object,const FLearningAgentsObservationObjectElement Element,const ELearningAgentsEitherObservation Either,const bool bActive=true,const FName Tag=TEXT ("EitherObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252610)

Комментарий исходника

```
Make a new either observation.

@param Object The Observation Object
@param Element The sub-observation given.
@param Option The indicator as to if this is observation A or B.
@param bActive Whether the observation should be considered active. Must match the value given during Specify.
@param Tag The tag of the corresponding observation. Must match the tag given during Specify.
@return The newly created observation object element.
```

<a id="sym-253144"></a>

## ULearningAgentsObservations::MakeEitherAObservation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 1494 · prototype

```
UE_API FLearningAgentsObservationObjectElement ULearningAgentsObservations::MakeEitherAObservation(ULearningAgentsObservationObject * Object,const FLearningAgentsObservationObjectElement A,const bool bActive=true,const FName Tag=TEXT ("EitherObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252611)

Комментарий исходника

```
Make a new either A observation. Use this to provide option A.

@param Object The Observation Object
@param Element The sub-observation given.
@param bActive Whether the observation should be considered active. Must match the value given during Specify.
@param Tag The tag of the corresponding observation. Must match the tag given during Specify.
@return The newly created observation object element.
```

<a id="sym-253145"></a>

## ULearningAgentsObservations::MakeEitherBObservation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 1506 · prototype

```
UE_API FLearningAgentsObservationObjectElement ULearningAgentsObservations::MakeEitherBObservation(ULearningAgentsObservationObject * Object,const FLearningAgentsObservationObjectElement B,const bool bActive=true,const FName Tag=TEXT ("EitherObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252612)

Комментарий исходника

```
Make a new either B observation. Use this to provide option B.

@param Object The Observation Object
@param Element The sub-observation given.
@param bActive Whether the observation should be considered active. Must match the value given during Specify.
@param Tag The tag of the corresponding observation. Must match the tag given during Specify.
@return The newly created observation object element.
```

<a id="sym-253146"></a>

## ULearningAgentsObservations::MakeEncodingObservation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 1518 · prototype

```
UE_API FLearningAgentsObservationObjectElement ULearningAgentsObservations::MakeEncodingObservation(ULearningAgentsObservationObject * Object,const FLearningAgentsObservationObjectElement Element,const bool bActive=true,const FName Tag=TEXT ("EncodingObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252613)

Комментарий исходника

```
Make a new encoding observation. This must be used in conjunction with SpecifyEncodingObservation.

@param Object The Observation Object
@param Element The Observation Element to be encoded.
@param bActive Whether the observation should be considered active. Must match the value given during Specify.
@param Tag The tag of the corresponding observation. Must match the tag given during Specify.
@return The newly created observation object element.
```

<a id="sym-253147"></a>

## ULearningAgentsObservations::MakeBoolObservation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 1535 · prototype

```
UE_API FLearningAgentsObservationObjectElement ULearningAgentsObservations::MakeBoolObservation(ULearningAgentsObservationObject * Object,const bool bValue,const bool bActive=true,const FName Tag=TEXT ("BoolObservation"),const FLearningAgentsObservationVisualLoggerSettings & VisualLoggerSettings=FLearningAgentsObservationVisualLoggerSettings ())
```

[Разбор связанной реализации](symbols-0253.md#sym-252614)

Комментарий исходника

```
Make a new bool observation.

@param Object The Observation Object
@param Value The new value of this observation.
@param bActive Whether the observation should be considered active. Must match the value given during Specify.
@param Tag The tag of the corresponding observation. Must match the tag given during Specify.
@param bVisualLoggerEnabled When true, debug data will be sent to the visual logger.
@param VisualLoggerListener The listener object which is making this observation. This must be set to use logging.
@param VisualLoggerAgentId The agent id associated with this observation.
@param VisualLoggerLocation A location for the visual logger information in the world.
@param VisualLoggerColor The color for the visual logger display.
@return The newly created observation object element.
```

<a id="sym-253148"></a>

## ULearningAgentsObservations::MakeConv1dObservation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 1552 · prototype

```
UE_API FLearningAgentsObservationObjectElement ULearningAgentsObservations::MakeConv1dObservation(ULearningAgentsObservationObject * Object,const FLearningAgentsObservationObjectElement Element,const bool bActive=true,const FName Tag=TEXT ("Conv1dObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252615)

Комментарий исходника

```
Make a new 1d convolution observation.

@param Object The Observation Object
@param Element The Observation Element to be encoded.
@param bActive Whether the observation should be considered active. Must match the value given during Specify.
@param Tag The tag of the corresponding observation. Must match the tag given during Specify.
@return The newly created observation object element.
```

<a id="sym-253149"></a>

## ULearningAgentsObservations::MakeConv2dObservation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 1564 · prototype

```
UE_API FLearningAgentsObservationObjectElement ULearningAgentsObservations::MakeConv2dObservation(ULearningAgentsObservationObject * Object,const FLearningAgentsObservationObjectElement Element,const bool bActive=true,const FName Tag=TEXT ("Conv2dObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252616)

Комментарий исходника

```
Make a new 2d convolution observation.

@param Object The Observation Object
@param Element The Observation Element to be encoded.
@param bActive Whether the observation should be considered active. Must match the value given during Specify.
@param Tag The tag of the corresponding observation. Must match the tag given during Specify.
@return The newly created observation object element.
```

<a id="sym-253150"></a>

## ULearningAgentsObservations::MakeFloatObservation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 1581 · prototype

```
UE_API FLearningAgentsObservationObjectElement ULearningAgentsObservations::MakeFloatObservation(ULearningAgentsObservationObject * Object,const float Value,const bool bActive=true,const FName Tag=TEXT ("FloatObservation"),const FLearningAgentsObservationVisualLoggerSettings & VisualLoggerSettings=FLearningAgentsObservationVisualLoggerSettings ())
```

[Разбор связанной реализации](symbols-0253.md#sym-252617)

Комментарий исходника

```
Make a new float observation.

@param Object The Observation Object
@param Value The new value of this observation.
@param bActive Whether the observation should be considered active. Must match the value given during Specify.
@param Tag The tag of the corresponding observation. Must match the tag given during Specify.
@param bVisualLoggerEnabled When true, debug data will be sent to the visual logger.
@param VisualLoggerListener The listener object which is making this observation. This must be set to use logging.
@param VisualLoggerAgentId The agent id associated with this observation.
@param VisualLoggerLocation A location for the visual logger information in the world.
@param VisualLoggerColor The color for the visual logger display.
@return The newly created observation object element.
```

<a id="sym-253151"></a>

## ULearningAgentsObservations::MakeLocationObservation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 1604 · prototype

```
UE_API FLearningAgentsObservationObjectElement ULearningAgentsObservations::MakeLocationObservation(ULearningAgentsObservationObject * Object,const FVector Location,const FTransform RelativeTransform=FTransform (),const bool bActive=true,const FName Tag=TEXT ("LocationObservation"),const FLearningAgentsObservationVisualLoggerSettings & VisualLoggerSettings=FLearningAgentsObservationVisualLoggerSettings ())
```

[Разбор связанной реализации](symbols-0253.md#sym-252618)

Комментарий исходника

```
Make a new location observation.

@param Object The Observation Object
@param Location The location of interest to the agent.
@param RelativeTransform The transform the provided location should be encoded relative to.
@param bActive Whether the observation should be considered active. Must match the value given during Specify.
@param Tag The tag of the corresponding observation. Must match the tag given during Specify.
@param bVisualLoggerEnabled When true, debug data will be sent to the visual logger.
@param VisualLoggerListener The listener object which is making this observation. This must be set to use logging.
@param VisualLoggerAgentId The agent id associated with this observation.
@param VisualLoggerLocation A location for the visual logger information in the world.
@param VisualLoggerColor The color for the visual logger display.
@return The newly created observation object element.
```

<a id="sym-253152"></a>

## ULearningAgentsObservations::MakeRotationObservation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 1629 · prototype

```
UE_API FLearningAgentsObservationObjectElement ULearningAgentsObservations::MakeRotationObservation(ULearningAgentsObservationObject * Object,const FRotator Rotation,const FRotator RelativeRotation=FRotator::ZeroRotator,const bool bActive=true,const FName Tag=TEXT ("RotationObservation"),const FLearningAgentsObservationVisualLoggerSettings & VisualLoggerSettings=FLearningAgentsObservationVisualLoggerSettings ())
```

[Разбор связанной реализации](symbols-0253.md#sym-252619)

Комментарий исходника

```
Make a new rotation observation.

@param Object The Observation Object
@param Rotation The rotation of interest to the agent.
@param RelativeRotation The rotation the provided rotation should be encoded relative to.
@param bActive Whether the observation should be considered active. Must match the value given during Specify.
@param Tag The tag of the corresponding observation. Must match the tag given during Specify.
@param bVisualLoggerEnabled When true, debug data will be sent to the visual logger.
@param VisualLoggerListener The listener object which is making this observation. This must be set to use logging.
@param VisualLoggerAgentId The agent id associated with this observation.
@param VisualLoggerRotationLocation A location for the visual logger to display the rotation in the world.
@param VisualLoggerLocation A location for the visual logger information in the world.
@param VisualLoggerColor The color for the visual logger display.
@return The newly created observation object element.
```

<a id="sym-253153"></a>

## ULearningAgentsObservations::MakeRotationObservationFromQuat

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 1654 · prototype

```
UE_API FLearningAgentsObservationObjectElement ULearningAgentsObservations::MakeRotationObservationFromQuat(ULearningAgentsObservationObject * Object,const FQuat Rotation,const FQuat RelativeRotation,const bool bActive=true,const FName Tag=TEXT ("RotationObservation"),const FLearningAgentsObservationVisualLoggerSettings & VisualLoggerSettings=FLearningAgentsObservationVisualLoggerSettings ())
```

[Разбор связанной реализации](symbols-0253.md#sym-252620)

Комментарий исходника

```
Make a new rotation observation from a quaternion.

@param Object The Observation Object
@param Rotation The rotation of interest to the agent.
@param RelativeRotation The rotation the provided rotation should be encoded relative to.
@param bActive Whether the observation should be considered active. Must match the value given during Specify.
@param Tag The tag of the corresponding observation. Must match the tag given during Specify.
@param bVisualLoggerEnabled When true, debug data will be sent to the visual logger.
@param VisualLoggerListener The listener object which is making this observation. This must be set to use logging.
@param VisualLoggerAgentId The agent id associated with this observation.
@param VisualLoggerRotationLocation A location for the visual logger to display the rotation in the world.
@param VisualLoggerLocation A location for the visual logger information in the world.
@param VisualLoggerColor The color for the visual logger display.
@return The newly created observation object element.
```

<a id="sym-253154"></a>

## ULearningAgentsObservations::MakeScaleObservation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 1679 · prototype

```
UE_API FLearningAgentsObservationObjectElement ULearningAgentsObservations::MakeScaleObservation(ULearningAgentsObservationObject * Object,const FVector Scale,const FVector RelativeScale=FVector (1,1,1),const bool bActive=true,const FName Tag=TEXT ("ScaleObservation"),const FLearningAgentsObservationVisualLoggerSettings & VisualLoggerSettings=FLearningAgentsObservationVisualLoggerSettings ())
```

[Разбор связанной реализации](symbols-0253.md#sym-252621)

Комментарий исходника

```
Make a new scale observation.

@param Object The Observation Object
@param Scale The scale of interest to the agent.
@param RelativeScale The scale the provided scale should be encoded relative to.
@param bActive Whether the observation should be considered active. Must match the value given during Specify.
@param Tag The tag of the corresponding observation. Must match the tag given during Specify.
@param bVisualLoggerEnabled When true, debug data will be sent to the visual logger.
@param VisualLoggerListener The listener object which is making this observation. This must be set to use logging.
@param VisualLoggerAgentId The agent id associated with this observation.
@param VisualLoggerScaleLocation A location for the visual logger to display the scale in the world.
@param VisualLoggerLocation A location for the visual logger information in the world.
@param VisualLoggerColor The color for the visual logger display.
@return The newly created observation object element.
```

<a id="sym-253155"></a>

## ULearningAgentsObservations::MakeTransformObservation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 1703 · prototype

```
UE_API FLearningAgentsObservationObjectElement ULearningAgentsObservations::MakeTransformObservation(ULearningAgentsObservationObject * Object,const FTransform Transform,const FTransform RelativeTransform=FTransform (),const bool bActive=true,const FName Tag=TEXT ("TransformObservation"),const FLearningAgentsObservationVisualLoggerSettings & VisualLoggerSettings=FLearningAgentsObservationVisualLoggerSettings ())
```

[Разбор связанной реализации](symbols-0253.md#sym-252622)

Комментарий исходника

```
Make a new transform observation.

@param Object The Observation Object
@param Transform The transform of interest to the agent.
@param RelativeTransform The transform the provided transform should be encoded relative to.
@param bActive Whether the observation should be considered active. Must match the value given during Specify.
@param Tag The tag of the corresponding observation. Must match the tag given during Specify.
@param bVisualLoggerEnabled When true, debug data will be sent to the visual logger.
@param VisualLoggerListener The listener object which is making this observation. This must be set to use logging.
@param VisualLoggerAgentId The agent id associated with this observation.
@param VisualLoggerLocation A location for the visual logger information in the world.
@param VisualLoggerColor The color for the visual logger display.
@return The newly created observation object element.
```

<a id="sym-253156"></a>

## ULearningAgentsObservations::MakeAngleObservation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 1727 · prototype

```
UE_API FLearningAgentsObservationObjectElement ULearningAgentsObservations::MakeAngleObservation(ULearningAgentsObservationObject * Object,const float Angle,const float RelativeAngle=0.0f,const bool bActive=true,const FName Tag=TEXT ("AngleObservation"),const FLearningAgentsObservationVisualLoggerSettings & VisualLoggerSettings=FLearningAgentsObservationVisualLoggerSettings ())
```

[Разбор связанной реализации](symbols-0253.md#sym-252623)

Комментарий исходника

```
Make a new angle observation. Angles should be given in degrees.

@param Object The Observation Object
@param Angle The angle of interest to the agent.
@param RelativeAngle The angle the provided angle should be encoded relative to.
@param bActive Whether the observation should be considered active. Must match the value given during Specify.
@param Tag The tag of the corresponding observation. Must match the tag given during Specify.
@param bVisualLoggerEnabled When true, debug data will be sent to the visual logger.
@param VisualLoggerListener The listener object which is making this observation. This must be set to use logging.
@param VisualLoggerAgentId The agent id associated with this observation.
@param VisualLoggerLocation A location for the visual logger information in the world.
@param VisualLoggerColor The color for the visual logger display.
@return The newly created observation object element.
```

<a id="sym-253157"></a>

## ULearningAgentsObservations::MakeAngleObservationRadians

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 1751 · prototype

```
UE_API FLearningAgentsObservationObjectElement ULearningAgentsObservations::MakeAngleObservationRadians(ULearningAgentsObservationObject * Object,const float Angle,const float RelativeAngle=0.0f,const bool bActive=true,const FName Tag=TEXT ("AngleObservation"),const FLearningAgentsObservationVisualLoggerSettings & VisualLoggerSettings=FLearningAgentsObservationVisualLoggerSettings ())
```

[Разбор связанной реализации](symbols-0253.md#sym-252624)

Комментарий исходника

```
Make a new angle observation. Angles should be given in radians.

@param Object The Observation Object
@param Angle The angle of interest to the agent.
@param RelativeAngle The angle the provided angle should be encoded relative to.
@param bActive Whether the observation should be considered active. Must match the value given during Specify.
@param Tag The tag of the corresponding observation. Must match the tag given during Specify.
@param bVisualLoggerEnabled When true, debug data will be sent to the visual logger.
@param VisualLoggerListener The listener object which is making this observation. This must be set to use logging.
@param VisualLoggerAgentId The agent id associated with this observation.
@param VisualLoggerLocation A location for the visual logger information in the world.
@param VisualLoggerColor The color for the visual logger display.
@return The newly created observation object element.
```

<a id="sym-253158"></a>

## ULearningAgentsObservations::MakeVelocityObservation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 1776 · prototype

```
UE_API FLearningAgentsObservationObjectElement ULearningAgentsObservations::MakeVelocityObservation(ULearningAgentsObservationObject * Object,const FVector Velocity,const FTransform RelativeTransform=FTransform (),const bool bActive=true,const FName Tag=TEXT ("VelocityObservation"),const FLearningAgentsObservationVisualLoggerSettings & VisualLoggerSettings=FLearningAgentsObservationVisualLoggerSettings ())
```

[Разбор связанной реализации](symbols-0253.md#sym-252625)

Комментарий исходника

```
Make a new velocity observation.

@param Object The Observation Object
@param Velocity The velocity of interest to the agent.
@param RelativeTransform The transform the provided velocity should be encoded relative to.
@param bActive Whether the observation should be considered active. Must match the value given during Specify.
@param Tag The tag of the corresponding observation. Must match the tag given during Specify.
@param bVisualLoggerEnabled When true, debug data will be sent to the visual logger.
@param VisualLoggerListener The listener object which is making this observation. This must be set to use logging.
@param VisualLoggerAgentId The agent id associated with this observation.
@param VisualLoggerVelocityLocation A location for the visual logger to display the velocity in the world.
@param VisualLoggerLocation A location for the visual logger information in the world.
@param VisualLoggerColor The color for the visual logger display.
@return The newly created observation object element.
```

<a id="sym-253159"></a>

## ULearningAgentsObservations::MakeDirectionObservation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 1802 · prototype

```
UE_API FLearningAgentsObservationObjectElement ULearningAgentsObservations::MakeDirectionObservation(ULearningAgentsObservationObject * Object,const FVector Direction,const FTransform RelativeTransform=FTransform (),const bool bActive=true,const FName Tag=TEXT ("DirectionObservation"),const FLearningAgentsObservationVisualLoggerSettings & VisualLoggerSettings=FLearningAgentsObservationVisualLoggerSettings ())
```

[Разбор связанной реализации](symbols-0253.md#sym-252626)

Комментарий исходника

```
Make a new direction observation.

@param Object The Observation Object
@param Direction The direction of interest to the agent.
@param RelativeTransform The transform the provided direction should be encoded relative to.
@param bActive Whether the observation should be considered active. Must match the value given during Specify.
@param Tag The tag of the corresponding observation. Must match the tag given during Specify.
@param bVisualLoggerEnabled When true, debug data will be sent to the visual logger.
@param VisualLoggerListener The listener object which is making this observation. This must be set to use logging.
@param VisualLoggerAgentId The agent id associated with this observation.
@param VisualLoggerDirectionLocation A location for the visual logger to display the direction in the world.
@param VisualLoggerLocation A location for the visual logger information in the world.
@param VisualLoggerArrowLength The length of the arrow to display to represent the direction.
@param VisualLoggerColor The color for the visual logger display.
@return The newly created observation object element.
```

<a id="sym-253160"></a>

## ULearningAgentsObservations::MakeLocationAlongSplineObservation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 1827 · prototype

```
UE_API FLearningAgentsObservationObjectElement ULearningAgentsObservations::MakeLocationAlongSplineObservation(ULearningAgentsObservationObject * Object,const USplineComponent * SplineComponent,const float DistanceAlongSpline,const FTransform RelativeTransform=FTransform (),const bool bActive=true,const FName Tag=TEXT ("LocationAlongSplineObservation"),const FLearningAgentsObservationVisualLoggerSettings & VisualLoggerSettings=FLearningAgentsObservationVisualLoggerSettings ())
```

[Разбор связанной реализации](symbols-0253.md#sym-252627)

Комментарий исходника

```
Make a new location along spline observation.

@param Object The Observation Object
@param SplineComponent The spline to observe.
@param DistanceAlongSpline The distance along that spline.
@param RelativeTransform The transform the provided location should be encoded relative to.
@param bActive Whether the observation should be considered active. Must match the value given during Specify.
@param Tag The tag of the corresponding observation. Must match the tag given during Specify.
@param bVisualLoggerEnabled When true, debug data will be sent to the visual logger.
@param VisualLoggerListener The listener object which is making this observation. This must be set to use logging.
@param VisualLoggerAgentId The agent id associated with this observation.
@param VisualLoggerLocation A location for the visual logger information in the world.
@param VisualLoggerColor The color for the visual logger display.
@return The newly created observation object element.
```

<a id="sym-253161"></a>

## ULearningAgentsObservations::MakeProportionAlongSplineObservation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 1852 · prototype

```
UE_API FLearningAgentsObservationObjectElement ULearningAgentsObservations::MakeProportionAlongSplineObservation(ULearningAgentsObservationObject * Object,const USplineComponent * SplineComponent,const float DistanceAlongSpline,const bool bActive=true,const FName Tag=TEXT ("ProportionAlongSplineObservation"),const FLearningAgentsObservationVisualLoggerSettings & VisualLoggerSettings=FLearningAgentsObservationVisualLoggerSettings ())
```

[Разбор связанной реализации](symbols-0253.md#sym-252628)

Комментарий исходника

```
Make a new proportion along spline observation.

@param Object The Observation Object
@param SplineComponent The spline to observe.
@param DistanceAlongSpline The distance along that spline.
@param bActive Whether the observation should be considered active. Must match the value given during Specify.
@param Tag The tag of the corresponding observation. Must match the tag given during Specify.
@param bVisualLoggerEnabled When true, debug data will be sent to the visual logger.
@param VisualLoggerListener The listener object which is making this observation. This must be set to use logging.
@param VisualLoggerAgentId The agent id associated with this observation.
@param VisualLoggerLocation A location for the visual logger information in the world.
@param VisualLoggerColor The color for the visual logger display.
@return The newly created observation object element.
```

<a id="sym-253162"></a>

## ULearningAgentsObservations::MakeDirectionAlongSplineObservation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 1878 · prototype

```
UE_API FLearningAgentsObservationObjectElement ULearningAgentsObservations::MakeDirectionAlongSplineObservation(ULearningAgentsObservationObject * Object,const USplineComponent * SplineComponent,const float DistanceAlongSpline,const FTransform RelativeTransform=FTransform (),const bool bActive=true,const FName Tag=TEXT ("DirectionAlongSplineObservation"),const FLearningAgentsObservationVisualLoggerSettings & VisualLoggerSettings=FLearningAgentsObservationVisualLoggerSettings ())
```

[Разбор связанной реализации](symbols-0253.md#sym-252629)

Комментарий исходника

```
Make a new direction along spline observation.

@param Object The Observation Object
@param SplineComponent The spline to observe.
@param DistanceAlongSpline The distance along that spline.
@param RelativeTransform The transform the provided direction should be encoded relative to.
@param bActive Whether the observation should be considered active. Must match the value given during Specify.
@param Tag The tag of the corresponding observation. Must match the tag given during Specify.
@param bVisualLoggerEnabled When true, debug data will be sent to the visual logger.
@param VisualLoggerListener The listener object which is making this observation. This must be set to use logging.
@param VisualLoggerAgentId The agent id associated with this observation.
@param VisualLoggerLocation A location for the visual logger information in the world.
@param VisualLoggerArrowLength The length of the arrow to display to represent the direction.
@param VisualLoggerColor The color for the visual logger display.
@return The newly created observation object element.
```

<a id="sym-253163"></a>

## ULearningAgentsObservations::MakeProportionAlongRayObservation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 1905 · prototype

```
UE_API FLearningAgentsObservationObjectElement ULearningAgentsObservations::MakeProportionAlongRayObservation(ULearningAgentsObservationObject * Object,const FVector RayStart,const FVector RayEnd,const FTransform RayTransform=FTransform (),const ECollisionChannel CollisionChannel=ECollisionChannel::ECC_WorldStatic,const bool bActive=true,const FName Tag=TEXT ("ProportionAlongRayObservation"),const FLearningAgentsObservationVisualLoggerSettings & VisualLoggerSettings=FLearningAgentsObservationVisualLoggerSettings ())
```

[Разбор связанной реализации](symbols-0253.md#sym-252630)

Комментарий исходника

```
Make a new proportion along ray observation.

@param Object The Observation Object
@param RayStart The local ray start location.
@param RayEnd The local ray end location.
@param RayTransform The transform to use to transform the local ray starts and ends into the world space.
@param CollisionChannel The collision channel to collide against.
@param bActive Whether the observation should be considered active. Must match the value given during Specify.
@param Tag The tag of the corresponding observation. Must match the tag given during Specify.
@param bVisualLoggerEnabled When true, debug data will be sent to the visual logger.
@param VisualLoggerListener The listener object which is making this observation. This must be set to use logging.
@param VisualLoggerAgentId The agent id associated with this observation.
@param VisualLoggerLocation A location for the visual logger information in the world.
@param VisualLoggerColor The color for the visual logger display.
@return The newly created observation object element.
```

<a id="sym-253164"></a>

## ULearningAgentsObservations::MakeLidarObservation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 1934 · prototype

```
UE_API FLearningAgentsObservationObjectElement ULearningAgentsObservations::MakeLidarObservation(ULearningAgentsObservationObject * Object,const FVector RayStart,const FVector RayEnd,const FTransform RayTransform=FTransform (),const ECollisionChannel CollisionChannel=ECollisionChannel::ECC_WorldStatic,const AActor * ActorToIgnore=nullptr,const bool bActive=true,const FName Tag=TEXT ("LidarObservation"),const FLearningAgentsObservationVisualLoggerSettings & VisualLoggerSettings=FLearningAgentsObservationVisualLoggerSettings ())
```

[Разбор связанной реализации](symbols-0253.md#sym-252631)

Комментарий исходника

```
Make a new LiDAR observation.

@param Object The Observation Object
@param RayStart The local ray start location.
@param RayEnd The local ray end location.
@param RayTransform The transform to use to transform the local ray starts and ends into the world space.
@param CollisionChannel The collision channel to collide against.
@param ActorToIgnore The actor to ignore in the raycast.
@param bActive Whether the observation should be considered active. Must match the value given during Specify.
@param Tag The tag of the corresponding observation. Must match the tag given during Specify.
@param bVisualLoggerEnabled When true, debug data will be sent to the visual logger.
@param VisualLoggerListener The listener object which is making this observation. This must be set to use logging.
@param VisualLoggerAgentId The agent id associated with this observation.
@param VisualLoggerLocation A location for the visual logger information in the world.
@param VisualLoggerColor The color for the visual logger display.
@return The newly created observation object element.
```

<a id="sym-253165"></a>

## ULearningAgentsObservations::GetNullObservation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 1950 · prototype

```
UE_API bool ULearningAgentsObservations::GetNullObservation(const ULearningAgentsObservationObject * Object,const FLearningAgentsObservationObjectElement Element,const FName Tag=TEXT ("NullObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252632)

<a id="sym-253166"></a>

## ULearningAgentsObservations::GetContinuousObservationNum

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 1953 · prototype

```
UE_API bool ULearningAgentsObservations::GetContinuousObservationNum(int32 & OutNum,const ULearningAgentsObservationObject * Object,const FLearningAgentsObservationObjectElement Element,const bool bActive=true,const FName Tag=TEXT ("ContinuousObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252633)

<a id="sym-253167"></a>

## ULearningAgentsObservations::GetContinuousObservation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 1956 · prototype

```
UE_API bool ULearningAgentsObservations::GetContinuousObservation(TArray<float> & OutValues,const ULearningAgentsObservationObject * Object,const FLearningAgentsObservationObjectElement Element,const bool bActive=true,const FName Tag=TEXT ("ContinuousObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252634)

<a id="sym-253168"></a>

## ULearningAgentsObservations::GetContinuousObservationToArrayView

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 1957 · prototype

```
UE_API bool ULearningAgentsObservations::GetContinuousObservationToArrayView(TArrayView<float> OutValues,const ULearningAgentsObservationObject * Object,const FLearningAgentsObservationObjectElement Element,const bool bActive=true,const FName Tag=TEXT ("ContinuousObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252635)

<a id="sym-253169"></a>

## ULearningAgentsObservations::GetExclusiveDiscreteObservation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 1960 · prototype

```
UE_API bool ULearningAgentsObservations::GetExclusiveDiscreteObservation(int32 & OutIndex,const ULearningAgentsObservationObject * Object,const FLearningAgentsObservationObjectElement Element,const bool bActive=true,const FName Tag=TEXT ("ExclusiveDiscreteObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252636)

<a id="sym-253170"></a>

## ULearningAgentsObservations::GetInclusiveDiscreteObservationNum

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 1963 · prototype

```
UE_API bool ULearningAgentsObservations::GetInclusiveDiscreteObservationNum(int32 & OutNum,const ULearningAgentsObservationObject * Object,const FLearningAgentsObservationObjectElement Element,const bool bActive=true,const FName Tag=TEXT ("InclusiveDiscreteObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252637)

<a id="sym-253171"></a>

## ULearningAgentsObservations::GetInclusiveDiscreteObservation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 1966 · prototype

```
UE_API bool ULearningAgentsObservations::GetInclusiveDiscreteObservation(TArray<int32> & OutIndices,const ULearningAgentsObservationObject * Object,const FLearningAgentsObservationObjectElement Element,const bool bActive=true,const FName Tag=TEXT ("InclusiveDiscreteObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252638)

<a id="sym-253172"></a>

## ULearningAgentsObservations::GetInclusiveDiscreteObservationToArrayView

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 1967 · prototype

```
UE_API bool ULearningAgentsObservations::GetInclusiveDiscreteObservationToArrayView(TArrayView<int32> OutIndices,const ULearningAgentsObservationObject * Object,const FLearningAgentsObservationObjectElement Element,const bool bActive=true,const FName Tag=TEXT ("InclusiveDiscreteObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252639)

<a id="sym-253173"></a>

## ULearningAgentsObservations::GetNamedExclusiveDiscreteObservation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 1970 · prototype

```
UE_API bool ULearningAgentsObservations::GetNamedExclusiveDiscreteObservation(FName & OutName,const ULearningAgentsObservationObject * Object,const FLearningAgentsObservationObjectElement Element,const bool bActive=true,const FName Tag=TEXT ("ExclusiveDiscreteObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252640)

<a id="sym-253174"></a>

## ULearningAgentsObservations::GetNamedInclusiveDiscreteObservationNum

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 1973 · prototype

```
UE_API bool ULearningAgentsObservations::GetNamedInclusiveDiscreteObservationNum(int32 & OutNum,const ULearningAgentsObservationObject * Object,const FLearningAgentsObservationObjectElement Element,const bool bActive=true,const FName Tag=TEXT ("InclusiveDiscreteObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252641)

<a id="sym-253175"></a>

## ULearningAgentsObservations::GetNamedInclusiveDiscreteObservation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 1976 · prototype

```
UE_API bool ULearningAgentsObservations::GetNamedInclusiveDiscreteObservation(TArray<FName> & OutNames,const ULearningAgentsObservationObject * Object,const FLearningAgentsObservationObjectElement Element,const bool bActive=true,const FName Tag=TEXT ("InclusiveDiscreteObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252642)

<a id="sym-253176"></a>

## ULearningAgentsObservations::GetNamedInclusiveDiscreteObservationToArrayView

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 1977 · prototype

```
UE_API bool ULearningAgentsObservations::GetNamedInclusiveDiscreteObservationToArrayView(TArrayView<FName> OutNames,const ULearningAgentsObservationObject * Object,const FLearningAgentsObservationObjectElement Element,const bool bActive=true,const FName Tag=TEXT ("InclusiveDiscreteObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252643)

<a id="sym-253177"></a>

## ULearningAgentsObservations::GetCountObservation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 1980 · prototype

```
UE_API bool ULearningAgentsObservations::GetCountObservation(int32 & OutNum,const ULearningAgentsObservationObject * Object,const FLearningAgentsObservationObjectElement Element,const int32 MaxNum,const bool bActive=true,const FName Tag=TEXT ("CountObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252644)

<a id="sym-253178"></a>

## ULearningAgentsObservations::GetStructObservationNum

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 1983 · prototype

```
UE_API bool ULearningAgentsObservations::GetStructObservationNum(int32 & OutNum,const ULearningAgentsObservationObject * Object,const FLearningAgentsObservationObjectElement Element,const bool bActive=true,const FName Tag=TEXT ("StructObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252645)

<a id="sym-253179"></a>

## ULearningAgentsObservations::GetStructObservation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 1986 · prototype

```
UE_API bool ULearningAgentsObservations::GetStructObservation(TMap<FName,FLearningAgentsObservationObjectElement> & OutElements,const ULearningAgentsObservationObject * Object,const FLearningAgentsObservationObjectElement Element,const bool bActive=true,const FName Tag=TEXT ("StructObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252646)

<a id="sym-253180"></a>

## ULearningAgentsObservations::GetStructObservationElement

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 1989 · prototype

```
UE_API bool ULearningAgentsObservations::GetStructObservationElement(FLearningAgentsObservationObjectElement & OutElement,const ULearningAgentsObservationObject * Object,const FLearningAgentsObservationObjectElement Element,const FName ElementName,const bool bActive=true,const FName Tag=TEXT ("StructObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252647)

<a id="sym-253181"></a>

## ULearningAgentsObservations::GetStructObservationToArrays

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 1992 · prototype

```
UE_API bool ULearningAgentsObservations::GetStructObservationToArrays(TArray<FName> & OutElementNames,TArray<FLearningAgentsObservationObjectElement> & OutElements,const ULearningAgentsObservationObject * Object,const FLearningAgentsObservationObjectElement Element,const bool bActive=true,const FName Tag=TEXT ("StructObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252648)

<a id="sym-253182"></a>

## ULearningAgentsObservations::GetStructObservationToArrayViews

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 1993 · prototype

```
UE_API bool ULearningAgentsObservations::GetStructObservationToArrayViews(TArrayView<FName> OutElementNames,TArrayView<FLearningAgentsObservationObjectElement> OutElements,const ULearningAgentsObservationObject * Object,const FLearningAgentsObservationObjectElement Element,const bool bActive=true,const FName Tag=TEXT ("StructObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252649)

<a id="sym-253183"></a>

## ULearningAgentsObservations::GetExclusiveUnionObservation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 1996 · prototype

```
UE_API bool ULearningAgentsObservations::GetExclusiveUnionObservation(FName & OutElementName,FLearningAgentsObservationObjectElement & OutElement,const ULearningAgentsObservationObject * Object,const FLearningAgentsObservationObjectElement Element,const bool bActive=true,const FName Tag=TEXT ("ExclusiveUnionObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252650)

<a id="sym-253184"></a>

## ULearningAgentsObservations::GetInclusiveUnionObservationNum

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 1999 · prototype

```
UE_API bool ULearningAgentsObservations::GetInclusiveUnionObservationNum(int32 & OutNum,const ULearningAgentsObservationObject * Object,const FLearningAgentsObservationObjectElement Element,const bool bActive=true,const FName Tag=TEXT ("InclusiveUnionObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252651)

<a id="sym-253185"></a>

## ULearningAgentsObservations::GetInclusiveUnionObservation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 2002 · prototype

```
UE_API bool ULearningAgentsObservations::GetInclusiveUnionObservation(TMap<FName,FLearningAgentsObservationObjectElement> & OutElements,const ULearningAgentsObservationObject * Object,const FLearningAgentsObservationObjectElement Element,const bool bActive=true,const FName Tag=TEXT ("InclusiveUnionObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252652)

<a id="sym-253186"></a>

## ULearningAgentsObservations::GetInclusiveUnionObservationToArrays

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 2005 · prototype

```
UE_API bool ULearningAgentsObservations::GetInclusiveUnionObservationToArrays(TArray<FName> & OutElementNames,TArray<FLearningAgentsObservationObjectElement> & OutElements,const ULearningAgentsObservationObject * Object,const FLearningAgentsObservationObjectElement Element,const bool bActive=true,const FName Tag=TEXT ("InclusiveUnionObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252653)

<a id="sym-253187"></a>

## ULearningAgentsObservations::GetInclusiveUnionObservationToArrayViews

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 2006 · prototype

```
UE_API bool ULearningAgentsObservations::GetInclusiveUnionObservationToArrayViews(TArrayView<FName> OutElementNames,TArrayView<FLearningAgentsObservationObjectElement> OutElements,const ULearningAgentsObservationObject * Object,const FLearningAgentsObservationObjectElement Element,const bool bActive=true,const FName Tag=TEXT ("InclusiveUnionObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252654)

<a id="sym-253188"></a>

## ULearningAgentsObservations::GetStaticArrayObservationNum

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 2009 · prototype

```
UE_API bool ULearningAgentsObservations::GetStaticArrayObservationNum(int32 & OutNum,const ULearningAgentsObservationObject * Object,const FLearningAgentsObservationObjectElement Element,const bool bActive=true,const FName Tag=TEXT ("StaticArrayObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252655)

<a id="sym-253189"></a>

## ULearningAgentsObservations::GetStaticArrayObservation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 2012 · prototype

```
UE_API bool ULearningAgentsObservations::GetStaticArrayObservation(TArray<FLearningAgentsObservationObjectElement> & OutElements,const ULearningAgentsObservationObject * Object,const FLearningAgentsObservationObjectElement Element,const bool bActive=true,const FName Tag=TEXT ("StaticArrayObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252656)

<a id="sym-253190"></a>

## ULearningAgentsObservations::GetStaticArrayObservationToArrayView

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 2013 · prototype

```
UE_API bool ULearningAgentsObservations::GetStaticArrayObservationToArrayView(TArrayView<FLearningAgentsObservationObjectElement> OutElements,const ULearningAgentsObservationObject * Object,const FLearningAgentsObservationObjectElement Element,const bool bActive=true,const FName Tag=TEXT ("StaticArrayObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252657)

<a id="sym-253191"></a>

## ULearningAgentsObservations::GetSetObservationNum

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 2016 · prototype

```
UE_API bool ULearningAgentsObservations::GetSetObservationNum(int32 & OutNum,const ULearningAgentsObservationObject * Object,const FLearningAgentsObservationObjectElement Element,const bool bActive=true,const FName Tag=TEXT ("SetObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252658)

<a id="sym-253192"></a>

## ULearningAgentsObservations::GetSetObservation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 2019 · prototype

```
UE_API bool ULearningAgentsObservations::GetSetObservation(TSet<FLearningAgentsObservationObjectElement> & OutElements,const ULearningAgentsObservationObject * Object,const FLearningAgentsObservationObjectElement Element,const bool bActive=true,const FName Tag=TEXT ("SetObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252659)

<a id="sym-253193"></a>

## ULearningAgentsObservations::GetSetObservationToArray

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 2022 · prototype

```
UE_API bool ULearningAgentsObservations::GetSetObservationToArray(TArray<FLearningAgentsObservationObjectElement> & OutElements,const ULearningAgentsObservationObject * Object,const FLearningAgentsObservationObjectElement Element,const bool bActive=true,const FName Tag=TEXT ("SetObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252660)

<a id="sym-253194"></a>

## ULearningAgentsObservations::GetSetObservationToArrayView

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 2023 · prototype

```
UE_API bool ULearningAgentsObservations::GetSetObservationToArrayView(TArrayView<FLearningAgentsObservationObjectElement> OutElements,const ULearningAgentsObservationObject * Object,const FLearningAgentsObservationObjectElement Element,const bool bActive=true,const FName Tag=TEXT ("SetObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252661)

<a id="sym-253195"></a>

## ULearningAgentsObservations::GetPairObservation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 2026 · prototype

```
UE_API bool ULearningAgentsObservations::GetPairObservation(FLearningAgentsObservationObjectElement & OutKey,FLearningAgentsObservationObjectElement & OutValue,const ULearningAgentsObservationObject * Object,const FLearningAgentsObservationObjectElement Element,const bool bActive=true,const FName Tag=TEXT ("PairObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252662)

<a id="sym-253196"></a>

## ULearningAgentsObservations::GetArrayObservationNum

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 2029 · prototype

```
UE_API bool ULearningAgentsObservations::GetArrayObservationNum(int32 & OutNum,const ULearningAgentsObservationObject * Object,const FLearningAgentsObservationObjectElement Element,const bool bActive=true,const FName Tag=TEXT ("ArrayObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252663)

<a id="sym-253197"></a>

## ULearningAgentsObservations::GetArrayObservation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 2032 · prototype

```
UE_API bool ULearningAgentsObservations::GetArrayObservation(TArray<FLearningAgentsObservationObjectElement> & OutElements,const ULearningAgentsObservationObject * Object,const FLearningAgentsObservationObjectElement Element,const int32 MaxNum,const bool bActive=true,const FName Tag=TEXT ("ArrayObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252664)

<a id="sym-253198"></a>

## ULearningAgentsObservations::GetArrayObservationToArrayView

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 2033 · prototype

```
UE_API bool ULearningAgentsObservations::GetArrayObservationToArrayView(TArrayView<FLearningAgentsObservationObjectElement> OutElements,const ULearningAgentsObservationObject * Object,const FLearningAgentsObservationObjectElement Element,const int32 MaxNum,const bool bActive=true,const FName Tag=TEXT ("ArrayObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252665)

<a id="sym-253199"></a>

## ULearningAgentsObservations::GetMapObservationNum

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 2036 · prototype

```
UE_API bool ULearningAgentsObservations::GetMapObservationNum(int32 & OutNum,const ULearningAgentsObservationObject * Object,const FLearningAgentsObservationObjectElement Element,const bool bActive=true,const FName Tag=TEXT ("MapObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252666)

<a id="sym-253200"></a>

## ULearningAgentsObservations::GetMapObservation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 2039 · prototype

```
UE_API bool ULearningAgentsObservations::GetMapObservation(TMap<FLearningAgentsObservationObjectElement,FLearningAgentsObservationObjectElement> & OutElements,const ULearningAgentsObservationObject * Object,const FLearningAgentsObservationObjectElement Element,const bool bActive=true,const FName Tag=TEXT ("MapObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252667)

<a id="sym-253201"></a>

## ULearningAgentsObservations::GetMapObservationToArrays

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 2042 · prototype

```
UE_API bool ULearningAgentsObservations::GetMapObservationToArrays(TArray<FLearningAgentsObservationObjectElement> & OutKeys,TArray<FLearningAgentsObservationObjectElement> & OutValues,const ULearningAgentsObservationObject * Object,const FLearningAgentsObservationObjectElement Element,const bool bActive=true,const FName Tag=TEXT ("MapObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252668)

<a id="sym-253202"></a>

## ULearningAgentsObservations::GetMapObservationToArrayViews

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 2043 · prototype

```
UE_API bool ULearningAgentsObservations::GetMapObservationToArrayViews(TArrayView<FLearningAgentsObservationObjectElement> OutKeys,TArrayView<FLearningAgentsObservationObjectElement> OutValues,const ULearningAgentsObservationObject * Object,const FLearningAgentsObservationObjectElement Element,const bool bActive=true,const FName Tag=TEXT ("MapObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252669)

<a id="sym-253203"></a>

## ULearningAgentsObservations::GetEnumObservation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 2046 · prototype

```
UE_API bool ULearningAgentsObservations::GetEnumObservation(uint8 & OutEnumValue,const ULearningAgentsObservationObject * Object,const FLearningAgentsObservationObjectElement Element,const UEnum * Enum,const bool bActive=true,const FName Tag=TEXT ("EnumObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252670)

<a id="sym-253204"></a>

## ULearningAgentsObservations::GetBitmaskObservation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 2049 · prototype

```
UE_API bool ULearningAgentsObservations::GetBitmaskObservation(int32 & OutBitmaskValue,const ULearningAgentsObservationObject * Object,const FLearningAgentsObservationObjectElement Element,const UEnum * Enum,const bool bActive=true,const FName Tag=TEXT ("BitmaskObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252671)

<a id="sym-253205"></a>

## ULearningAgentsObservations::GetOptionalObservation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 2052 · prototype

```
UE_API bool ULearningAgentsObservations::GetOptionalObservation(ELearningAgentsOptionalObservation & OutOption,FLearningAgentsObservationObjectElement & OutElement,const ULearningAgentsObservationObject * Object,const FLearningAgentsObservationObjectElement Element,const bool bActive=true,const FName Tag=TEXT ("OptionalObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252672)

<a id="sym-253206"></a>

## ULearningAgentsObservations::GetEitherObservation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 2055 · prototype

```
UE_API bool ULearningAgentsObservations::GetEitherObservation(ELearningAgentsEitherObservation & OutEither,FLearningAgentsObservationObjectElement & OutElement,const ULearningAgentsObservationObject * Object,const FLearningAgentsObservationObjectElement Element,const bool bActive=true,const FName Tag=TEXT ("EitherObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252673)

<a id="sym-253207"></a>

## ULearningAgentsObservations::GetEncodingObservation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 2058 · prototype

```
UE_API bool ULearningAgentsObservations::GetEncodingObservation(FLearningAgentsObservationObjectElement & OutElement,const ULearningAgentsObservationObject * Object,const FLearningAgentsObservationObjectElement Element,const bool bActive=true,const FName Tag=TEXT ("EncodingObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252674)

<a id="sym-253208"></a>

## ULearningAgentsObservations::GetBoolObservation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 2061 · prototype

```
UE_API bool ULearningAgentsObservations::GetBoolObservation(bool & bOutValue,const ULearningAgentsObservationObject * Object,const FLearningAgentsObservationObjectElement Element,const bool bActive=true,const FName Tag=TEXT ("BoolObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252675)

<a id="sym-253209"></a>

## ULearningAgentsObservations::GetFloatObservation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 2064 · prototype

```
UE_API bool ULearningAgentsObservations::GetFloatObservation(float & OutValue,const ULearningAgentsObservationObject * Object,const FLearningAgentsObservationObjectElement Element,const bool bActive=true,const FName Tag=TEXT ("FloatObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252676)

<a id="sym-253210"></a>

## ULearningAgentsObservations::GetLocationObservation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 2067 · prototype

```
UE_API bool ULearningAgentsObservations::GetLocationObservation(FVector & OutLocation,const ULearningAgentsObservationObject * Object,const FLearningAgentsObservationObjectElement Element,const FTransform RelativeTransform=FTransform (),const bool bActive=true,const FName Tag=TEXT ("LocationObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252677)

<a id="sym-253211"></a>

## ULearningAgentsObservations::GetRotationObservation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 2070 · prototype

```
UE_API bool ULearningAgentsObservations::GetRotationObservation(FRotator & OutRotation,const ULearningAgentsObservationObject * Object,const FLearningAgentsObservationObjectElement Element,const FRotator RelativeRotation=FRotator::ZeroRotator,const bool bActive=true,const FName Tag=TEXT ("RotationObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252678)

<a id="sym-253212"></a>

## ULearningAgentsObservations::GetRotationObservationAsQuat

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 2073 · prototype

```
UE_API bool ULearningAgentsObservations::GetRotationObservationAsQuat(FQuat & OutRotation,const ULearningAgentsObservationObject * Object,const FLearningAgentsObservationObjectElement Element,const FQuat RelativeRotation,const bool bActive=true,const FName Tag=TEXT ("RotationObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252679)

<a id="sym-253213"></a>

## ULearningAgentsObservations::GetScaleObservation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 2076 · prototype

```
UE_API bool ULearningAgentsObservations::GetScaleObservation(FVector & OutScale,const ULearningAgentsObservationObject * Object,const FLearningAgentsObservationObjectElement Element,const FVector RelativeScale=FVector (1,1,1),const bool bActive=true,const FName Tag=TEXT ("ScaleObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252680)

<a id="sym-253214"></a>

## ULearningAgentsObservations::GetTransformObservation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 2079 · prototype

```
UE_API bool ULearningAgentsObservations::GetTransformObservation(FTransform & OutTransform,const ULearningAgentsObservationObject * Object,const FLearningAgentsObservationObjectElement Element,const FTransform RelativeTransform=FTransform (),const bool bActive=true,const FName Tag=TEXT ("TransformObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252681)

<a id="sym-253215"></a>

## ULearningAgentsObservations::GetAngleObservation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 2082 · prototype

```
UE_API bool ULearningAgentsObservations::GetAngleObservation(float & OutAngle,const ULearningAgentsObservationObject * Object,const FLearningAgentsObservationObjectElement Element,const float RelativeAngle=0.0f,const bool bActive=true,const FName Tag=TEXT ("AngleObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252683)

<a id="sym-253216"></a>

## ULearningAgentsObservations::GetAngleObservationRadians

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 2085 · prototype

```
UE_API bool ULearningAgentsObservations::GetAngleObservationRadians(float & OutAngle,const ULearningAgentsObservationObject * Object,const FLearningAgentsObservationObjectElement Element,const float RelativeAngle=0.0f,const bool bActive=true,const FName Tag=TEXT ("AngleObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252682)

<a id="sym-253217"></a>

## ULearningAgentsObservations::GetVelocityObservation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 2088 · prototype

```
UE_API bool ULearningAgentsObservations::GetVelocityObservation(FVector & OutVelocity,const ULearningAgentsObservationObject * Object,const FLearningAgentsObservationObjectElement Element,const FTransform RelativeTransform=FTransform (),const bool bActive=true,const FName Tag=TEXT ("VelocityObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252684)

<a id="sym-253218"></a>

## ULearningAgentsObservations::GetDirectionObservation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 2091 · prototype

```
UE_API bool ULearningAgentsObservations::GetDirectionObservation(FVector & OutDirection,const ULearningAgentsObservationObject * Object,const FLearningAgentsObservationObjectElement Element,const FTransform RelativeTransform=FTransform (),const bool bActive=true,const FName Tag=TEXT ("DirectionObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252685)

<a id="sym-253219"></a>

## ULearningAgentsObservations::GetLocationAlongSplineObservation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 2096 · prototype

```
UE_API bool ULearningAgentsObservations::GetLocationAlongSplineObservation(FVector & OutLocation,const ULearningAgentsObservationObject * Object,const FLearningAgentsObservationObjectElement Element,const FTransform RelativeTransform=FTransform (),const bool bActive=true,const FName Tag=TEXT ("LocationAlongSplineObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252686)

<a id="sym-253220"></a>

## ULearningAgentsObservations::GetProportionAlongSplineObservation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 2099 · prototype

```
UE_API bool ULearningAgentsObservations::GetProportionAlongSplineObservation(bool & bOutIsClosedLoop,float & OutAngle,float & OutPropotion,const ULearningAgentsObservationObject * Object,const FLearningAgentsObservationObjectElement Element,const bool bActive=true,const FName Tag=TEXT ("ProportionAlongSplineObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252687)

<a id="sym-253221"></a>

## ULearningAgentsObservations::GetDirectionAlongSplineObservation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 2102 · prototype

```
UE_API bool ULearningAgentsObservations::GetDirectionAlongSplineObservation(FVector & OutDirection,const ULearningAgentsObservationObject * Object,const FLearningAgentsObservationObjectElement Element,const FTransform RelativeTransform=FTransform (),const bool bActive=true,const FName Tag=TEXT ("DirectionAlongSplineObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252688)

<a id="sym-253222"></a>

## ULearningAgentsObservations::GetProportionAlongRayObservation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 2107 · prototype

```
UE_API bool ULearningAgentsObservations::GetProportionAlongRayObservation(float & OutProportion,const ULearningAgentsObservationObject * Object,const FLearningAgentsObservationObjectElement Element,const bool bActive=true,const FName Tag=TEXT ("ProportionAlongRayObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252689)

<a id="sym-253223"></a>

## ULearningAgentsObservations::GetConv1dObservation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 2110 · prototype

```
UE_API bool ULearningAgentsObservations::GetConv1dObservation(FLearningAgentsObservationObjectElement & OutElement,const ULearningAgentsObservationObject * Object,const FLearningAgentsObservationObjectElement Element,const bool bActive=true,const FName Tag=TEXT ("Conv1dObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252690)

<a id="sym-253224"></a>

## ULearningAgentsObservations::GetConv2dObservation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsObservations.h, строка 2113 · prototype

```
UE_API bool ULearningAgentsObservations::GetConv2dObservation(FLearningAgentsObservationObjectElement & OutElement,const ULearningAgentsObservationObject * Object,const FLearningAgentsObservationObjectElement Element,const bool bActive=true,const FName Tag=TEXT ("Conv2dObservation"))
```

[Разбор связанной реализации](symbols-0253.md#sym-252691)

<a id="sym-253225"></a>

## ULearningAgentsPolicy::ULearningAgentsPolicy

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsPolicy.h, строка 78 · prototype

```
UE_API ULearningAgentsPolicy::ULearningAgentsPolicy()
```

[Разбор связанной реализации](symbols-0253.md#sym-252692)

Комментарий исходника

```
These constructors/destructors are needed to make forward declarations happy
```

<a id="sym-253226"></a>

## ULearningAgentsPolicy::ULearningAgentsPolicy

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsPolicy.h, строка 79 · prototype

```
UE_API ULearningAgentsPolicy::ULearningAgentsPolicy(FVTableHelper & Helper)
```

[Разбор связанной реализации](symbols-0253.md#sym-252693)

<a id="sym-253227"></a>

## ULearningAgentsPolicy::~ULearningAgentsPolicy

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsPolicy.h, строка 80 · prototype

```
UE_API ULearningAgentsPolicy::~ULearningAgentsPolicy()
```

[Разбор связанной реализации](symbols-0253.md#sym-252694)

<a id="sym-253228"></a>

## ULearningAgentsPolicy::MakePolicy

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsPolicy.h, строка 105 · prototype

```
UE_API ULearningAgentsPolicy * ULearningAgentsPolicy::MakePolicy(ULearningAgentsManager * & InManager,ULearningAgentsInteractor * & InInteractor,TSubclassOf<ULearningAgentsPolicy> Class,const FName Name=TEXT ("Policy"),ULearningAgentsNeuralNetwork * EncoderNeuralNetworkAsset=nullptr,ULearningAgentsNeuralNetwork * PolicyNeuralNetworkAsset=nullptr,ULearningAgentsNeuralNetwork * DecoderNeuralNetworkAsset=nullptr,const bool bReinitializeEncoderNetwork=true,const bool bReinitializePolicyNetwork=true,const bool bReinitializeDecoderNetwork=true,const FLearningAgentsPolicySettings & PolicySettings=FLearningAgentsPolicySettings (),const int32 Seed=1234)
```

[Разбор связанной реализации](symbols-0253.md#sym-252695)

Комментарий исходника

```
Constructs this object to be used with the given agent interactor and policy settings.

@param InManager						The input Manager
@param InInteractor					The input Interactor component
@param Class							The policy class
@param Name							The policy name
@param EncoderNeuralNetworkAsset		Optional Encoder Network Asset to use. If not provided, asset is empty, or
									bReinitializeEncoderNetwork is set then a new neural network object will be
									created.
@param PolicyNeuralNetworkAsset		Optional Policy Network Asset to use. If not provided, asset is empty, or
									bReinitializePolicyNetwork is set then a new neural network object will be 
									created according to the given PolicySettings.
@param DecoderNeuralNetworkAsset		Optional Decoder Network Asset to use. If not provided, asset is empty, or
									bReinitializeDecoderNetwork is set then a new neural network object will be
									created.
@param bReinitializeEncoderNetwork	If to reinitialize the encoder network
@param bReinitializePolicyNetwork	If to reinitialize the policy network
@param bReinitializeDecoderNetwork	If to reinitialize the decoder network
@param PolicySettings				The policy settings to use on creation of a new policy network
@param Seed							Random seed to use for initializing network weights and policy sampling
```

<a id="sym-253229"></a>

## ULearningAgentsPolicy::SetupPolicy

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsPolicy.h, строка 140 · prototype

```
UE_API void ULearningAgentsPolicy::SetupPolicy(ULearningAgentsManager * & InManager,ULearningAgentsInteractor * & InInteractor,ULearningAgentsNeuralNetwork * EncoderNeuralNetworkAsset=nullptr,ULearningAgentsNeuralNetwork * PolicyNeuralNetworkAsset=nullptr,ULearningAgentsNeuralNetwork * DecoderNeuralNetworkAsset=nullptr,const bool bReinitializeEncoderNetwork=true,const bool bReinitializePolicyNetwork=true,const bool bReinitializeDecoderNetwork=true,const FLearningAgentsPolicySettings & InPolicySettings=FLearningAgentsPolicySettings (),const int32 Seed=1234)
```

[Разбор связанной реализации](symbols-0253.md#sym-252696)

Комментарий исходника

```
Initializes this object to be used with the given agent interactor and policy settings.

@param InManager						The input Manager
@param InInteractor					The input Interactor component
@param EncoderNeuralNetworkAsset		Optional Encoder Network Asset to use. If not provided, asset is empty, or
									bReinitializeEncoderNetwork is set then a new neural network object will be
									created.
@param PolicyNeuralNetworkAsset		Optional Policy Network Asset to use. If not provided, asset is empty, or
									bReinitializePolicyNetwork is set then a new neural network object will be
									created according to the given PolicySettings.
@param DecoderNeuralNetworkAsset		Optional Decoder Network Asset to use. If not provided, asset is empty, or
									bReinitializeDecoderNetwork is set then a new neural network object will be
									created.
@param bReinitializeEncoderNetwork	If to reinitialize the encoder network
@param bReinitializePolicyNetwork	If to reinitialize the policy network
@param bReinitializeDecoderNetwork	If to reinitialize the decoder network
@param PolicySettings				The policy settings to use on creation of a new policy network
@param Seed							Random seed to use for initializing network weights and policy sampling
```

<a id="sym-253230"></a>

## ULearningAgentsPolicy::AsJsonConfig

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsPolicy.h, строка 152 · prototype

```
UE_API TSharedRef<FJsonObject> ULearningAgentsPolicy::AsJsonConfig() const
```

[Разбор связанной реализации](symbols-0253.md#sym-252697)

<a id="sym-253231"></a>

## ULearningAgentsPolicy::OnAgentsAdded_Implementation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsPolicy.h, строка 157 · prototype

```
UE_API void ULearningAgentsPolicy::OnAgentsAdded_Implementation(const TArray<int32> & AgentIds)
```

[Разбор связанной реализации](symbols-0253.md#sym-252698)

Комментарий исходника

```
~ Begin ULearningAgentsManagerListener Interface
```

<a id="sym-253232"></a>

## ULearningAgentsPolicy::OnAgentsRemoved_Implementation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsPolicy.h, строка 158 · prototype

```
UE_API void ULearningAgentsPolicy::OnAgentsRemoved_Implementation(const TArray<int32> & AgentIds)
```

[Разбор связанной реализации](symbols-0253.md#sym-252699)

<a id="sym-253233"></a>

## ULearningAgentsPolicy::OnAgentsReset_Implementation

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsPolicy.h, строка 159 · prototype

```
UE_API void ULearningAgentsPolicy::OnAgentsReset_Implementation(const TArray<int32> & AgentIds)
```

[Разбор связанной реализации](symbols-0253.md#sym-252700)

<a id="sym-253234"></a>

## ULearningAgentsPolicy::EncodeObservations

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsPolicy.h, строка 170 · prototype

```
UE_API void ULearningAgentsPolicy::EncodeObservations()
```

[Разбор связанной реализации](symbols-0253.md#sym-252711)

Комментарий исходника

```
Encodes the buffered observation vectors using the Encoder network. This should be called after GatherObservations and before EvaluatePolicy.
```

<a id="sym-253235"></a>

## ULearningAgentsPolicy::EvaluatePolicy

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsPolicy.h, строка 177 · prototype

```
UE_API void ULearningAgentsPolicy::EvaluatePolicy()
```

[Разбор связанной реализации](symbols-0253.md#sym-252712)

Комментарий исходника

```
Calling this function will run the underlying neural network on the previously encoded observations to populate
the encoded actions. This should be called after EncodeObservations and before DecodeAndSampleActions.
```

<a id="sym-253236"></a>

## ULearningAgentsPolicy::DecodeAndSampleActions

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsPolicy.h, строка 186 · prototype

```
UE_API void ULearningAgentsPolicy::DecodeAndSampleActions(const float ActionNoiseScale=1.0f)
```

[Разбор связанной реализации](symbols-0253.md#sym-252713)

Комментарий исходника

```
Decodes and samples action vectors using the Decoder network. This should be called after both MakeActionModifiers and EvaluatePolicy, but 
before PerformActions.

@param ActionNoiseScale		Scale of the action noise to use during sampling. Set this to zero to always sample the mean (expected) action.
```

<a id="sym-253237"></a>

## ULearningAgentsPolicy::RunInference

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsPolicy.h, строка 192 · prototype

```
UE_API void ULearningAgentsPolicy::RunInference(const float ActionNoiseScale=1.0f)
```

[Разбор связанной реализации](symbols-0253.md#sym-252714)

Комментарий исходника

```
Calls GatherObservations, EncodeObservations, EvaluatePolicy, DecodeAndSampleActions, PerformActions
```

<a id="sym-253238"></a>

## ULearningAgentsPolicy::GetMemoryState

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsPolicy.h, строка 201 · prototype

```
UE_API void ULearningAgentsPolicy::GetMemoryState(TArray<float> & OutMemoryState,const int32 AgentId) const
```

[Разбор связанной реализации](symbols-0253.md#sym-252715)

Комментарий исходника

```
Gets the current memory state for a given agent as represented by an abstract vector learned by the policy.

@param OutMemoryState	The output memory state of the agent
@param AgentId			The AgentId to get the memory state of
```

<a id="sym-253239"></a>

## ULearningAgentsPolicy::SetMemoryState

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsPolicy.h, строка 210 · prototype

```
UE_API void ULearningAgentsPolicy::SetMemoryState(const int32 AgentId,const TArray<float> & InMemoryState)
```

[Разбор связанной реализации](symbols-0253.md#sym-252716)

Комментарий исходника

```
Sets the current memory state for a given agent as represented by an abstract vector learned by the policy.

@param AgentId			The AgentId to set the memory state of
@param InMemoryState		The input memory state of the agent
```

<a id="sym-253240"></a>

## ULearningAgentsPolicy::GetMemoryStateSize

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsPolicy.h, строка 214 · prototype

```
UE_API int32 ULearningAgentsPolicy::GetMemoryStateSize() const
```

[Разбор связанной реализации](symbols-0253.md#sym-252717)

Комментарий исходника

```
Gets the size of the memory state
```

<a id="sym-253241"></a>

## ULearningAgentsPolicy::GetEncoderNetworkAsset

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsPolicy.h, строка 218 · prototype

```
UE_API ULearningAgentsNeuralNetwork * ULearningAgentsPolicy::GetEncoderNetworkAsset()
```

[Разбор связанной реализации](symbols-0253.md#sym-252708)

Комментарий исходника

```
Gets the current Encoder Network Asset being used
```

<a id="sym-253242"></a>

## ULearningAgentsPolicy::GetPolicyNetworkAsset

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsPolicy.h, строка 222 · prototype

```
UE_API ULearningAgentsNeuralNetwork * ULearningAgentsPolicy::GetPolicyNetworkAsset()
```

[Разбор связанной реализации](symbols-0253.md#sym-252709)

Комментарий исходника

```
Gets the current Policy Network Asset being used
```

<a id="sym-253243"></a>

## ULearningAgentsPolicy::GetDecoderNetworkAsset

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsPolicy.h, строка 226 · prototype

```
UE_API ULearningAgentsNeuralNetwork * ULearningAgentsPolicy::GetDecoderNetworkAsset()
```

[Разбор связанной реализации](symbols-0253.md#sym-252710)

Комментарий исходника

```
Gets the current Encoder Network Asset being used
```

<a id="sym-253244"></a>

## ULearningAgentsPolicy::GetEncoderObject

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsPolicy.h, строка 233 · prototype

```
UE_API UE::Learning::FNeuralNetworkFunction & ULearningAgentsPolicy::GetEncoderObject()
```

[Разбор связанной реализации](symbols-0253.md#sym-252701)

Комментарий исходника

```
Get a reference to this policy's encoder function object.
```

<a id="sym-253245"></a>

## ULearningAgentsPolicy::GetPolicyObject

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsPolicy.h, строка 236 · prototype

```
UE_API UE::Learning::FNeuralNetworkPolicy & ULearningAgentsPolicy::GetPolicyObject()
```

[Разбор связанной реализации](symbols-0253.md#sym-252702)

Комментарий исходника

```
Get a reference to this policy's policy function object.
```

<a id="sym-253246"></a>

## ULearningAgentsPolicy::GetDecoderObject

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsPolicy.h, строка 239 · prototype

```
UE_API UE::Learning::FNeuralNetworkFunction & ULearningAgentsPolicy::GetDecoderObject()
```

[Разбор связанной реализации](symbols-0253.md#sym-252703)

Комментарий исходника

```
Get a reference to this policy's decoder function object.
```

<a id="sym-253247"></a>

## ULearningAgentsPolicy::GetPreEvaluationMemoryState

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsPolicy.h, строка 242 · prototype

```
UE_API TLearningArrayView<2,const float> ULearningAgentsPolicy::GetPreEvaluationMemoryState() const
```

[Разбор связанной реализации](symbols-0253.md#sym-252704)

Комментарий исходника

```
Get a const view to this policy's pre-evaluation memory state.
```

<a id="sym-253248"></a>

## ULearningAgentsPolicy::GetMemoryState

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsPolicy.h, строка 245 · prototype

```
UE_API TLearningArrayView<2,const float> ULearningAgentsPolicy::GetMemoryState() const
```

[Разбор связанной реализации](symbols-0253.md#sym-252705)

Комментарий исходника

```
Get a const view to this policy's memory state.
```

<a id="sym-253249"></a>

## ULearningAgentsPolicy::GetObservationVectorsEncoded

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsPolicy.h, строка 248 · prototype

```
UE_API TLearningArrayView<2,const float> ULearningAgentsPolicy::GetObservationVectorsEncoded() const
```

[Разбор связанной реализации](symbols-0253.md#sym-252706)

Комментарий исходника

```
Get a const view to this policy's encoded observation vectors.
```

<a id="sym-253250"></a>

## ULearningAgentsPolicy::HasEncodedObservationsForAgent

Plugins/Experimental/LearningAgents/Source/LearningAgents/Public/LearningAgentsPolicy.h, строка 251 · prototype

```
UE_API bool ULearningAgentsPolicy::HasEncodedObservationsForAgent(const int32 AgentId) const
```

[Разбор связанной реализации](symbols-0253.md#sym-252707)

Комментарий исходника

```
Returns true if this policy has encoded observations for the given agent id. Otherwise, false.
```

<a id="sym-253251"></a>

## UAsyncAction_LearningAgentsQueryReplays::UAsyncAction_LearningAgentsQueryReplays

Plugins/Experimental/LearningAgents/Source/LearningAgentsReplay/Private/AsyncAction_LearningAgentsQueryReplays.cpp, строка 11 · function

```
UAsyncAction_LearningAgentsQueryReplays::UAsyncAction_LearningAgentsQueryReplays(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–14

```
12 Инициализирует — : Super(ObjectInitializer)
13 Пустое тело функции.
```

<a id="sym-253252"></a>

## UAsyncAction_LearningAgentsQueryReplays::QueryLearningAgentsReplays

Plugins/Experimental/LearningAgents/Source/LearningAgentsReplay/Private/AsyncAction_LearningAgentsQueryReplays.cpp, строка 16 · function

```
UAsyncAction_LearningAgentsQueryReplays * UAsyncAction_LearningAgentsQueryReplays::QueryLearningAgentsReplays(APlayerController * InPlayerController)
```

AST · строки 16–27

```
18 Объявляет — UAsyncAction_LearningAgentsQueryReplays* Action = nullptr;
20 Если (InPlayerController != nullptr)
22   Записывает в Action значение NewObject<UAsyncAction_LearningAgentsQueryReplays>()
23   Записывает в Action->PlayerController значение InPlayerController
26 Возвращает Action
```

<a id="sym-253253"></a>

## UAsyncAction_LearningAgentsQueryReplays::Activate

Plugins/Experimental/LearningAgents/Source/LearningAgentsReplay/Private/AsyncAction_LearningAgentsQueryReplays.cpp, строка 29 · function

```
void UAsyncAction_LearningAgentsQueryReplays::Activate()
```

AST · строки 29–44

```
31 Записывает в ReplayStreamer значение FNetworkReplayStreaming::Get().GetFactory().CreateReplayStreamer()
33 Записывает в ResultList значение NewObject<ULearningAgentsReplayList>()
34 Если (ReplayStreamer.IsValid())
36   Объявляет — FNetworkReplayVersion EnumerateStreamsVersion = FNetworkVersion::GetReplayVersion();
38   Вызывает ReplayStreamer->EnumerateStreams(EnumerateStreamsVersion, INDEX_NONE, FString(), TArray<FString>(), FEnumerateStreamsCallback::CreateUObject(this, &ThisClass::OnEnumerateStreamsComplete))
40 Иначе
42   Вызывает QueryComplete.Broadcast(ResultList)
```

<a id="sym-253254"></a>

## UAsyncAction_LearningAgentsQueryReplays::OnEnumerateStreamsComplete

Plugins/Experimental/LearningAgents/Source/LearningAgentsReplay/Private/AsyncAction_LearningAgentsQueryReplays.cpp, строка 46 · function

```
void UAsyncAction_LearningAgentsQueryReplays::OnEnumerateStreamsComplete(const FEnumerateStreamsResult & Result)
```

AST · строки 46–59

```
48 Перебор — for (const FNetworkReplayStreamInfo& StreamInfo : Result.FoundStreams)
50   Объявляет — ULearningAgentsReplayListEntry* NewReplayEntry = NewObject<ULearningAgentsReplayListEntry>(ResultList);
51   Записывает в NewReplayEntry->StreamInfo значение StreamInfo
52   Вызывает ResultList->Results.Add(NewReplayEntry)
56 Вызывает Algo::SortBy(ResultList->Results, [](const TObjectPtr<ULearningAgentsReplayListEntry>& Data) { return Data->StreamInfo.Timestamp.GetTicks(); }, TGreater<>())
58 Вызывает QueryComplete.Broadcast(ResultList)
```

<a id="sym-253255"></a>

## UAsyncAction_LearningAgentsQueryReplays::OnEnumerateStreamsComplete::__anon203718600102

Plugins/Experimental/LearningAgents/Source/LearningAgentsReplay/Private/AsyncAction_LearningAgentsQueryReplays.cpp, строка 56 · function

```
UAsyncAction_LearningAgentsQueryReplays::OnEnumerateStreamsComplete::__anon203718600102(const TObjectPtr<ULearningAgentsReplayListEntry>& Data)
```

Лямбда AST · строки 56–56

```
56 Захват лямбды — []
56 Возвращает Data->StreamInfo.Timestamp.GetTicks()
```

<a id="sym-253256"></a>

## FLearningAgentsReplayModule::StartupModule

Plugins/Experimental/LearningAgents/Source/LearningAgentsReplay/Private/LearningAgentsReplay.cpp, строка 7 · function

```
void FLearningAgentsReplayModule::StartupModule()
```

AST · строки 7–10

```
8 Пустое тело функции.
```

<a id="sym-253257"></a>

## FLearningAgentsReplayModule::ShutdownModule

Plugins/Experimental/LearningAgents/Source/LearningAgentsReplay/Private/LearningAgentsReplay.cpp, строка 12 · function

```
void FLearningAgentsReplayModule::ShutdownModule()
```

AST · строки 12–16

```
13 Пустое тело функции.
```

<a id="sym-253258"></a>

## ULearningAgentsReplaySubsystem::ULearningAgentsReplaySubsystem

Plugins/Experimental/LearningAgents/Source/LearningAgentsReplay/Private/LearningAgentsReplaySubsystem.cpp, строка 12 · function

```
ULearningAgentsReplaySubsystem::ULearningAgentsReplaySubsystem()
```

AST · строки 12–14

```
13 Пустое тело функции.
```

<a id="sym-253259"></a>

## ULearningAgentsReplaySubsystem::ShouldCreateSubsystem

Plugins/Experimental/LearningAgents/Source/LearningAgentsReplay/Private/LearningAgentsReplaySubsystem.cpp, строка 16 · function

```
bool ULearningAgentsReplaySubsystem::ShouldCreateSubsystem(UObject * Outer) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 16–19

```
18 Возвращает true
```

<a id="sym-253260"></a>

## ULearningAgentsReplaySubsystem::Initialize

Plugins/Experimental/LearningAgents/Source/LearningAgentsReplay/Private/LearningAgentsReplaySubsystem.cpp, строка 21 · function

```
void ULearningAgentsReplaySubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 21–26

```
23 Вызывает Super::Initialize(Collection)
25 Вызывает FCoreUObjectDelegates::PostDemoPlay.AddUObject(this, &ThisClass::OnDemoPlayStarted)
```

<a id="sym-253261"></a>

## ULearningAgentsReplaySubsystem::Deinitialize

Plugins/Experimental/LearningAgents/Source/LearningAgentsReplay/Private/LearningAgentsReplaySubsystem.cpp, строка 28 · function

```
void ULearningAgentsReplaySubsystem::Deinitialize()
```

AST · строки 28–33

```
30 Вызывает Super::Deinitialize()
32 Вызывает FCoreUObjectDelegates::PostDemoPlay.RemoveAll(this)
```

<a id="sym-253262"></a>

## ULearningAgentsReplaySubsystem::OnDemoPlayStarted

Plugins/Experimental/LearningAgents/Source/LearningAgentsReplay/Private/LearningAgentsReplaySubsystem.cpp, строка 35 · function

```
void ULearningAgentsReplaySubsystem::OnDemoPlayStarted()
```

AST · строки 35–38

```
36 Пустое тело функции.
```

<a id="sym-253263"></a>

## ULearningAgentsReplaySubsystem::DoesPlatformSupportReplays

Plugins/Experimental/LearningAgents/Source/LearningAgentsReplay/Private/LearningAgentsReplaySubsystem.cpp, строка 40 · function

```
bool ULearningAgentsReplaySubsystem::DoesPlatformSupportReplays()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 40–43

```
42 Возвращает true
```

<a id="sym-253264"></a>

## ULearningAgentsReplaySubsystem::PlayReplay

Plugins/Experimental/LearningAgents/Source/LearningAgentsReplay/Private/LearningAgentsReplaySubsystem.cpp, строка 45 · function

```
void ULearningAgentsReplaySubsystem::PlayReplay(ULearningAgentsReplayListEntry * Replay)
```

AST · строки 45–52

```
47 Если (Replay != nullptr)
49   Объявляет — FString DemoName = Replay->StreamInfo.Name;
50   Вызывает GetGameInstance()->PlayReplay(DemoName)
```

<a id="sym-253265"></a>

## ULearningAgentsReplaySubsystem::StopRecordingReplay

Plugins/Experimental/LearningAgents/Source/LearningAgentsReplay/Private/LearningAgentsReplaySubsystem.cpp, строка 54 · function

```
void ULearningAgentsReplaySubsystem::StopRecordingReplay()
```

AST · строки 54–60

```
56 Если (UGameInstance* GameInstance = GetGameInstance())
58   Вызывает GameInstance->StopRecordingReplay()
```

<a id="sym-253266"></a>

## ULearningAgentsReplaySubsystem::RecordClientReplay

Plugins/Experimental/LearningAgents/Source/LearningAgentsReplay/Private/LearningAgentsReplaySubsystem.cpp, строка 62 · function

```
void ULearningAgentsReplaySubsystem::RecordClientReplay(APlayerController * PlayerController)
```

AST · строки 62–70

```
64 Объявляет — UGameInstance* GameInstance = GetGameInstance();
65 Если (ensure(DoesPlatformSupportReplays() && PlayerController && GameInstance))
67   Объявляет — FText FriendlyNameText = FText::Format(NSLOCTEXT("LearningAgents", "LearningAgentsReplayName_Format", "Client Replay {0}"), FText::AsDateTime(FDateTime::UtcNow(), EDateTimeStyle::Short, EDateTimeStyle::Short));
68   Вызывает GameInstance->StartRecordingReplay(FString(), FriendlyNameText.ToString())
```

<a id="sym-253267"></a>

## ULearningAgentsReplaySubsystem::SeekInActiveReplay

Plugins/Experimental/LearningAgents/Source/LearningAgentsReplay/Private/LearningAgentsReplaySubsystem.cpp, строка 72 · function

```
void ULearningAgentsReplaySubsystem::SeekInActiveReplay(float TimeInSeconds)
```

AST · строки 72–78

```
74 Если (UDemoNetDriver* DemoDriver = GetDemoDriver())
76   Вызывает DemoDriver->GotoTimeInSeconds(TimeInSeconds)
```

<a id="sym-253268"></a>

## ULearningAgentsReplaySubsystem::GetReplayLengthInSeconds

Plugins/Experimental/LearningAgents/Source/LearningAgentsReplay/Private/LearningAgentsReplaySubsystem.cpp, строка 80 · function

```
float ULearningAgentsReplaySubsystem::GetReplayLengthInSeconds() const
```

AST · строки 80–87

```
82 Если (UDemoNetDriver* DemoDriver = GetDemoDriver())
84   Возвращает DemoDriver->GetDemoTotalTime()
86 Возвращает 0.0f
```

<a id="sym-253269"></a>

## ULearningAgentsReplaySubsystem::GetReplayCurrentTime

Plugins/Experimental/LearningAgents/Source/LearningAgentsReplay/Private/LearningAgentsReplaySubsystem.cpp, строка 89 · function

```
float ULearningAgentsReplaySubsystem::GetReplayCurrentTime() const
```

AST · строки 89–96

```
91 Если (UDemoNetDriver* DemoDriver = GetDemoDriver())
93   Возвращает DemoDriver->GetDemoCurrentTime()
95 Возвращает 0.0f
```

<a id="sym-253270"></a>

## ULearningAgentsReplaySubsystem::GetDemoDriver

Plugins/Experimental/LearningAgents/Source/LearningAgentsReplay/Private/LearningAgentsReplaySubsystem.cpp, строка 98 · function

```
UDemoNetDriver * ULearningAgentsReplaySubsystem::GetDemoDriver() const
```

AST · строки 98–111

```
100 Объявляет — UGameInstance* GameInstance = GetGameInstance();
101 Если (GameInstance == nullptr)
103   Возвращает nullptr
106 Если (UWorld* World = GameInstance->GetWorld())
108   Возвращает World->GetDemoNetDriver()
110 Возвращает nullptr
```

<a id="sym-253271"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/Experimental/LearningAgents/Source/LearningAgentsReplay/Public/AsyncAction_LearningAgentsQueryReplays.h, строка 17 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FQueryReplayAsyncDelegate,ULearningAgentsReplayList *,Results)
```

Явное объявление · строки 17–17

```
Объявляет многоадресный делегат. Аргументы объявления — (FQueryReplayAsyncDelegate,ULearningAgentsReplayList *,Results). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-253272"></a>

## UAsyncAction_LearningAgentsQueryReplays::UAsyncAction_LearningAgentsQueryReplays

Plugins/Experimental/LearningAgents/Source/LearningAgentsReplay/Public/AsyncAction_LearningAgentsQueryReplays.h, строка 28 · prototype

```
UAsyncAction_LearningAgentsQueryReplays::UAsyncAction_LearningAgentsQueryReplays(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0254.md#sym-253251)

<a id="sym-253273"></a>

## UAsyncAction_LearningAgentsQueryReplays::QueryLearningAgentsReplays

Plugins/Experimental/LearningAgents/Source/LearningAgentsReplay/Public/AsyncAction_LearningAgentsQueryReplays.h, строка 31 · prototype

```
UAsyncAction_LearningAgentsQueryReplays * UAsyncAction_LearningAgentsQueryReplays::QueryLearningAgentsReplays(APlayerController * PlayerController)
```

[Разбор связанной реализации](symbols-0254.md#sym-253252)

<a id="sym-253274"></a>

## UAsyncAction_LearningAgentsQueryReplays::Activate

Plugins/Experimental/LearningAgents/Source/LearningAgentsReplay/Public/AsyncAction_LearningAgentsQueryReplays.h, строка 33 · prototype

```
void UAsyncAction_LearningAgentsQueryReplays::Activate()
```

[Разбор связанной реализации](symbols-0254.md#sym-253253)

<a id="sym-253275"></a>

## UAsyncAction_LearningAgentsQueryReplays::OnEnumerateStreamsComplete

Plugins/Experimental/LearningAgents/Source/LearningAgentsReplay/Public/AsyncAction_LearningAgentsQueryReplays.h, строка 41 · prototype

```
void UAsyncAction_LearningAgentsQueryReplays::OnEnumerateStreamsComplete(const FEnumerateStreamsResult & Result)
```

[Разбор связанной реализации](symbols-0254.md#sym-253254)

<a id="sym-253276"></a>

## FLearningAgentsReplayModule::StartupModule

Plugins/Experimental/LearningAgents/Source/LearningAgentsReplay/Public/LearningAgentsReplay.h, строка 12 · prototype

```
void FLearningAgentsReplayModule::StartupModule()
```

[Разбор связанной реализации](symbols-0254.md#sym-253256)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-253277"></a>

## FLearningAgentsReplayModule::ShutdownModule

Plugins/Experimental/LearningAgents/Source/LearningAgentsReplay/Public/LearningAgentsReplay.h, строка 13 · prototype

```
void FLearningAgentsReplayModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0254.md#sym-253257)

<a id="sym-253278"></a>

## ULearningAgentsReplayListEntry::GetFriendlyName

Plugins/Experimental/LearningAgents/Source/LearningAgentsReplay/Public/LearningAgentsReplaySubsystem.h, строка 26 · function

```
FString ULearningAgentsReplayListEntry::GetFriendlyName() const
```

AST · строки 26–26

```
26 Возвращает StreamInfo.FriendlyName
```

<a id="sym-253279"></a>

## ULearningAgentsReplayListEntry::GetTimestamp

Plugins/Experimental/LearningAgents/Source/LearningAgentsReplay/Public/LearningAgentsReplaySubsystem.h, строка 30 · function

```
FDateTime ULearningAgentsReplayListEntry::GetTimestamp() const
```

AST · строки 30–30

```
30 Возвращает StreamInfo.Timestamp
```

<a id="sym-253280"></a>

## ULearningAgentsReplayListEntry::GetDuration

Plugins/Experimental/LearningAgents/Source/LearningAgentsReplay/Public/LearningAgentsReplaySubsystem.h, строка 34 · function

```
FTimespan ULearningAgentsReplayListEntry::GetDuration() const
```

Возвращает результат FTimespan::FromMilliseconds с аргументами StreamInfo.LengthInMS. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–34

```
34 Возвращает FTimespan::FromMilliseconds(StreamInfo.LengthInMS)
```

<a id="sym-253281"></a>

## ULearningAgentsReplayListEntry::GetNumViewers

Plugins/Experimental/LearningAgents/Source/LearningAgentsReplay/Public/LearningAgentsReplaySubsystem.h, строка 38 · function

```
int32 ULearningAgentsReplayListEntry::GetNumViewers() const
```

AST · строки 38–38

```
38 Возвращает StreamInfo.NumViewers
```

<a id="sym-253282"></a>

## ULearningAgentsReplayListEntry::GetIsLive

Plugins/Experimental/LearningAgents/Source/LearningAgentsReplay/Public/LearningAgentsReplaySubsystem.h, строка 42 · function

```
bool ULearningAgentsReplayListEntry::GetIsLive() const
```

AST · строки 42–42

```
42 Возвращает StreamInfo.bIsLive
```

<a id="sym-253283"></a>

## ULearningAgentsReplaySubsystem::ULearningAgentsReplaySubsystem

Plugins/Experimental/LearningAgents/Source/LearningAgentsReplay/Public/LearningAgentsReplaySubsystem.h, строка 63 · prototype

```
UE_API ULearningAgentsReplaySubsystem::ULearningAgentsReplaySubsystem()
```

[Разбор связанной реализации](symbols-0254.md#sym-253258)

<a id="sym-253284"></a>

## ULearningAgentsReplaySubsystem::ShouldCreateSubsystem

Plugins/Experimental/LearningAgents/Source/LearningAgentsReplay/Public/LearningAgentsReplaySubsystem.h, строка 65 · prototype

```
UE_API bool ULearningAgentsReplaySubsystem::ShouldCreateSubsystem(UObject * Outer) const
```

[Разбор связанной реализации](symbols-0254.md#sym-253259)

<a id="sym-253285"></a>

## ULearningAgentsReplaySubsystem::Initialize

Plugins/Experimental/LearningAgents/Source/LearningAgentsReplay/Public/LearningAgentsReplaySubsystem.h, строка 66 · prototype

```
UE_API void ULearningAgentsReplaySubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0254.md#sym-253260)

<a id="sym-253286"></a>

## ULearningAgentsReplaySubsystem::Deinitialize

Plugins/Experimental/LearningAgents/Source/LearningAgentsReplay/Public/LearningAgentsReplaySubsystem.h, строка 67 · prototype

```
UE_API void ULearningAgentsReplaySubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0254.md#sym-253261)

<a id="sym-253287"></a>

## ULearningAgentsReplaySubsystem::OnDemoPlayStarted

Plugins/Experimental/LearningAgents/Source/LearningAgentsReplay/Public/LearningAgentsReplaySubsystem.h, строка 70 · prototype

```
UE_API void ULearningAgentsReplaySubsystem::OnDemoPlayStarted()
```

[Разбор связанной реализации](symbols-0254.md#sym-253262)

<a id="sym-253288"></a>

## ULearningAgentsReplaySubsystem::DoesPlatformSupportReplays

Plugins/Experimental/LearningAgents/Source/LearningAgentsReplay/Public/LearningAgentsReplaySubsystem.h, строка 74 · prototype

```
UE_API bool ULearningAgentsReplaySubsystem::DoesPlatformSupportReplays()
```

[Разбор связанной реализации](symbols-0254.md#sym-253263)

Комментарий исходника

```
Returns true if this platform supports replays at all
```

<a id="sym-253289"></a>

## ULearningAgentsReplaySubsystem::PlayReplay

Plugins/Experimental/LearningAgents/Source/LearningAgentsReplay/Public/LearningAgentsReplaySubsystem.h, строка 78 · prototype

```
UE_API void ULearningAgentsReplaySubsystem::PlayReplay(ULearningAgentsReplayListEntry * Replay)
```

[Разбор связанной реализации](symbols-0254.md#sym-253264)

Комментарий исходника

```
Loads the appropriate map and plays a replay
```

<a id="sym-253290"></a>

## ULearningAgentsReplaySubsystem::StopRecordingReplay

Plugins/Experimental/LearningAgents/Source/LearningAgentsReplay/Public/LearningAgentsReplaySubsystem.h, строка 82 · prototype

```
UE_API void ULearningAgentsReplaySubsystem::StopRecordingReplay()
```

[Разбор связанной реализации](symbols-0254.md#sym-253265)

Комментарий исходника

```
Stops the current active recording
```

<a id="sym-253291"></a>

## ULearningAgentsReplaySubsystem::RecordClientReplay

Plugins/Experimental/LearningAgents/Source/LearningAgentsReplay/Public/LearningAgentsReplaySubsystem.h, строка 86 · prototype

```
UE_API void ULearningAgentsReplaySubsystem::RecordClientReplay(APlayerController * PlayerController)
```

[Разбор связанной реализации](symbols-0254.md#sym-253266)

Комментарий исходника

```
Starts recording a client replay, and handles any file cleanup needed
```

<a id="sym-253292"></a>

## ULearningAgentsReplaySubsystem::SeekInActiveReplay

Plugins/Experimental/LearningAgents/Source/LearningAgentsReplay/Public/LearningAgentsReplaySubsystem.h, строка 90 · prototype

```
UE_API void ULearningAgentsReplaySubsystem::SeekInActiveReplay(float TimeInSeconds)
```

[Разбор связанной реализации](symbols-0254.md#sym-253267)

Комментарий исходника

```
Move forward or back in currently playing replay
```

<a id="sym-253293"></a>

## ULearningAgentsReplaySubsystem::GetReplayLengthInSeconds

Plugins/Experimental/LearningAgents/Source/LearningAgentsReplay/Public/LearningAgentsReplaySubsystem.h, строка 94 · prototype

```
UE_API float ULearningAgentsReplaySubsystem::GetReplayLengthInSeconds() const
```

[Разбор связанной реализации](symbols-0254.md#sym-253268)

Комментарий исходника

```
Gets length of current replay
```

<a id="sym-253294"></a>

## ULearningAgentsReplaySubsystem::GetReplayCurrentTime

Plugins/Experimental/LearningAgents/Source/LearningAgentsReplay/Public/LearningAgentsReplaySubsystem.h, строка 98 · prototype

```
UE_API float ULearningAgentsReplaySubsystem::GetReplayCurrentTime() const
```

[Разбор связанной реализации](symbols-0254.md#sym-253269)

Комментарий исходника

```
Gets current playback time
```

<a id="sym-253295"></a>

## ULearningAgentsReplaySubsystem::GetDemoDriver

Plugins/Experimental/LearningAgents/Source/LearningAgentsReplay/Public/LearningAgentsReplaySubsystem.h, строка 106 · prototype

```
UE_API UDemoNetDriver * ULearningAgentsReplaySubsystem::GetDemoDriver() const
```

[Разбор связанной реализации](symbols-0254.md#sym-253270)

<a id="sym-253296"></a>

## ULearningAgentsCommunicatorLibrary::MakeSharedMemoryTrainingProcess

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsCommunicator.cpp, строка 14 · function

```
FLearningAgentsCommunicator ULearningAgentsCommunicatorLibrary::MakeSharedMemoryTrainingProcess(const FLearningAgentsTrainerProcessSettings & TrainerProcessSettings,const FLearningAgentsSharedMemoryCommunicatorSettings & SharedMemorySettings)
```

AST · строки 14–20

```
18 Объявляет — FLearningAgentsSharedMemoryTrainerProcess TrainerProcess = SpawnSharedMemoryTrainingProcess(TrainerProcessSettings, SharedMemorySettings);
19 Возвращает MakeSharedMemoryCommunicator(TrainerProcess, TrainerProcessSettings, SharedMemorySettings)
```

<a id="sym-253297"></a>

## ULearningAgentsCommunicatorLibrary::SpawnSharedMemoryTrainingProcess

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsCommunicator.cpp, строка 22 · function

```
FLearningAgentsSharedMemoryTrainerProcess ULearningAgentsCommunicatorLibrary::SpawnSharedMemoryTrainingProcess(const FLearningAgentsTrainerProcessSettings & TrainerProcessSettings,const FLearningAgentsSharedMemoryCommunicatorSettings & SharedMemorySettings)
```

AST · строки 22–70

```
26 Объявляет — FLearningAgentsSharedMemoryTrainerProcess TrainerProcess;
28 Если (FParse::Param(FCommandLine::Get(), TEXT("LearningAgentsUseExternalTrainingProcess")) || SharedMemorySettings.bUseExternalTrainingProcess)
30   Вызывает UE_LOGF(LogLearning, Display, "SpawnSharedMemoryTrainingProcess: Skipping spawning because bUseExternalTrainingProcess is True.")
31   Возвращает TrainerProcess
34 Объявляет — const FString PythonExecutablePath = UE::Learning::Trainer::GetPythonExecutablePath(TrainerProcessSettings.GetIntermediatePath());
35 Если (!FPaths::FileExists(PythonExecutablePath))
37   Вызывает UE_LOGF(LogLearning, Error, "SpawnSharedMemoryTrainingProcess: Can't find Python executable \"%ls\".", *PythonExecutablePath)
38   Возвращает TrainerProcess
41 Объявляет — const FString PythonContentPath = UE::Learning::Trainer::GetPythonContentPath(TrainerProcessSettings.GetEditorEnginePath());
42 Если (!FPaths::DirectoryExists(PythonContentPath))
44   Вызывает UE_LOGF(LogLearning, Error, "SpawnSharedMemoryTrainingProcess: Can't find LearningAgents plugin Content \"%ls\".", *PythonContentPath)
45   Возвращает TrainerProcess
48 Объявляет — const FString IntermediatePath = UE::Learning::Trainer::GetIntermediatePath(TrainerProcessSettings.GetIntermediatePath());
50 Объявляет — const FString CustomTrainerModulePath = TrainerProcessSettings.GetCustomTrainerModulePath();
51 Если (!CustomTrainerModulePath.IsEmpty() and !FPaths::DirectoryExists(CustomTrainerModulePath))
53   Вызывает UE_LOGF(LogLearning, Error, "SpawnSharedMemoryTrainingProcess: Can't find custom trainer module \"%ls\".", *CustomTrainerModulePath)
54   Возвращает TrainerProcess
57 Объявляет — const FString NneCpuContentPath = TrainerProcessSettings.GetNneCpuContentPath();
59 Записывает в TrainerProcess.TrainerProcess значение MakeShared<UE::Learning::FSharedMemoryTrainerServerProcess>( TrainerProcessSettings.TaskName, CustomTrainerModulePath, TrainerProcessSettings.TrainerFileName, PythonExecutablePath, PythonContentPath, IntermediatePath, NneCpuContentPath, SharedMemorySettings.Timeout)
69 Возвращает TrainerProcess
```

<a id="sym-253298"></a>

## ULearningAgentsCommunicatorLibrary::MakeSharedMemoryCommunicator

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsCommunicator.cpp, строка 72 · function

```
FLearningAgentsCommunicator ULearningAgentsCommunicatorLibrary::MakeSharedMemoryCommunicator(FLearningAgentsSharedMemoryTrainerProcess TrainerProcess,const FLearningAgentsTrainerProcessSettings & TrainerProcessSettings,const FLearningAgentsSharedMemoryCommunicatorSettings & SharedMemorySettings)
```

AST · строки 72–122

```
77 Объявляет — FLearningAgentsCommunicator Communicator;
80 Объявляет — FString CmdLineTaskName;
81 Объявляет — bool bTaskNameOverridden = FParse::Value(FCommandLine::Get(), TEXT("LearningAgentsTaskName="), CmdLineTaskName);
82 Если (bTaskNameOverridden)
84   Вызывает UE_LOGF(LogLearning, Display, "Overriding Task Name from the cmdline: %ls", *CmdLineTaskName)
88 Объявляет — float CmdLineTimeout;
89 Объявляет — bool bTimeoutOverridden = FParse::Value(FCommandLine::Get(), TEXT("LearningAgentsTimeout="), CmdLineTimeout);
90 Если (bTimeoutOverridden)
92   Вызывает UE_LOGF(LogLearning, Display, "Overriding Timeout with value from the cmdline: %f", CmdLineTimeout)
97 Объявляет — FString CmdLineControlsGuidString;
98 Объявляет — FGuid CmdLineControlsGuid;
99 Если (FParse::Value(FCommandLine::Get(), TEXT("LearningAgentsControlsGuid="), CmdLineControlsGuidString) && FGuid::Parse(CmdLineControlsGuidString, CmdLineControlsGuid))
101   Вызывает UE_LOGF(LogLearning, Display, "Overriding Controls Guid with value from the cmdline: %ls", *CmdLineControlsGuid.ToString(PLATFORM_MAC ? EGuidFormats::Short : EGuidFormats::DigitsWithHyphensInBraces))
105 Объявляет — FString CmdLineConfigPath;
106 Объявляет — bool bConfigPathOverridden = FParse::Value(FCommandLine::Get(), TEXT("LearningAgentsConfigPath="), CmdLineConfigPath);
107 Если (bConfigPathOverridden)
109   Вызывает UE_LOGF(LogLearning, Display, "Overriding Config Path with value from the cmdline: %ls", *CmdLineConfigPath)
112 Записывает в Communicator.Trainer значение MakeShared<UE::Learning::FSharedMemoryTrainer>( bTaskNameOverridden ? CmdLineTaskName : TrainerProcessSettings.TaskName, TrainerProcess.TrainerProcess, FParse::Param(FCommandLine::Get(), TEXT("LearningAgentsUseExternalTrainingProcess")) || SharedMemorySettings.bUseExternalTrainingProcess, CmdLineControlsGuid.IsValid() ? CmdLineControlsGuid : SharedMemorySettings.ControlsGuid, bConfigPathOverridden ? CmdLineConfigPath : SharedMemorySettings.ConfigPath.Path, UE::Learning::Trainer::GetIntermediatePath(TrainerProcessSettings.GetIntermediatePath()), bTimeoutOverridden ? CmdLineTimeout : SharedMemorySettings.Timeout)
121 Возвращает Communicator
```

<a id="sym-253299"></a>

## ULearningAgentsCommunicatorLibrary::MakeSocketTrainingProcess

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsCommunicator.cpp, строка 124 · function

```
FLearningAgentsCommunicator ULearningAgentsCommunicatorLibrary::MakeSocketTrainingProcess(const FLearningAgentsTrainerProcessSettings & TrainerProcessSettings,const FLearningAgentsSocketCommunicatorSettings & SocketSettings)
```

AST · строки 124–130

```
128 Объявляет — FLearningAgentsSocketTrainerProcess TrainerProcess = SpawnSocketTrainingProcess(TrainerProcessSettings, SocketSettings);
129 Возвращает MakeSocketCommunicator(TrainerProcess, SocketSettings)
```

<a id="sym-253300"></a>

## ULearningAgentsCommunicatorLibrary::SpawnSocketTrainingProcess

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsCommunicator.cpp, строка 132 · function

```
FLearningAgentsSocketTrainerProcess ULearningAgentsCommunicatorLibrary::SpawnSocketTrainingProcess(const FLearningAgentsTrainerProcessSettings & TrainerProcessSettings,const FLearningAgentsSocketCommunicatorSettings & SocketSettings)
```

AST · строки 132–182

```
136 Объявляет — FLearningAgentsSocketTrainerProcess TrainerProcess;
138 Если (FParse::Param(FCommandLine::Get(), TEXT("LearningAgentsUseExternalTrainingProcess")) || SocketSettings.bUseExternalTrainingProcess)
140   Вызывает UE_LOGF(LogLearning, Display, "SpawnSocketTrainingProcess: Skipping spawning because bUseExternalTrainingProcess is True.")
141   Возвращает TrainerProcess
144 Объявляет — const FString PythonExecutablePath = UE::Learning::Trainer::GetPythonExecutablePath(TrainerProcessSettings.GetIntermediatePath());
145 Если (!FPaths::FileExists(PythonExecutablePath))
147   Вызывает UE_LOGF(LogLearning, Error, "SpawnSocketTrainingProcess: Can't find Python executable \"%ls\".", *PythonExecutablePath)
148   Возвращает TrainerProcess
151 Объявляет — const FString PythonContentPath = UE::Learning::Trainer::GetPythonContentPath(TrainerProcessSettings.GetEditorEnginePath());
152 Если (!FPaths::DirectoryExists(PythonContentPath))
154   Вызывает UE_LOGF(LogLearning, Error, "SpawnSocketTrainingProcess: Can't find LearningAgents plugin Content \"%ls\".", *PythonContentPath)
155   Возвращает TrainerProcess
158 Объявляет — const FString IntermediatePath = UE::Learning::Trainer::GetIntermediatePath(TrainerProcessSettings.GetIntermediatePath());
160 Объявляет — const FString CustomTrainerModulePath = TrainerProcessSettings.GetCustomTrainerModulePath();
161 Если (!CustomTrainerModulePath.IsEmpty() and !FPaths::DirectoryExists(CustomTrainerModulePath))
163   Вызывает UE_LOGF(LogLearning, Error, "SpawnSocketTrainingProcess: Can't find custom trainer module \"%ls\".", *CustomTrainerModulePath)
164   Возвращает TrainerProcess
167 Объявляет — const FString NneCpuContentPath = TrainerProcessSettings.GetNneCpuContentPath();
169 Записывает в TrainerProcess.TrainerProcess значение MakeShared<UE::Learning::FSocketTrainerServerProcess>( TrainerProcessSettings.TaskName, CustomTrainerModulePath, TrainerProcessSettings.TrainerFileName, PythonExecutablePath, PythonContentPath, IntermediatePath, NneCpuContentPath, *SocketSettings.IpAddress, SocketSettings.Port, SocketSettings.Timeout)
181 Возвращает TrainerProcess
```

<a id="sym-253301"></a>

## ULearningAgentsCommunicatorLibrary::MakeSocketCommunicator

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsCommunicator.cpp, строка 184 · function

```
FLearningAgentsCommunicator ULearningAgentsCommunicatorLibrary::MakeSocketCommunicator(FLearningAgentsSocketTrainerProcess TrainerProcess,const FLearningAgentsSocketCommunicatorSettings & SocketSettings)
```

AST · строки 184–241

```
188 Объявляет — UE::Learning::ETrainerResponse Response = UE::Learning::ETrainerResponse::Success;
191 Объявляет — FString CmdLineIpAddress;
192 Объявляет — bool bIpAddressOverridden = FParse::Value(FCommandLine::Get(), TEXT("LearningAgentsIpAddress="), CmdLineIpAddress);
195 Объявляет — FString CmdLineHostname;
196 Объявляет — bool bHostnameOverridden = FParse::Value(FCommandLine::Get(), TEXT("LearningAgentsHostname="), CmdLineHostname);
197 Если (bHostnameOverridden)
199   Вызывает UE_LOGF(LogLearning, Display, "Using Hostname override from the cmdline: %ls", *CmdLineHostname)
201 Иначе
201   Если (bIpAddressOverridden)
203     Вызывает UE_LOGF(LogLearning, Display, "Using Ip Address override from the cmdline: %ls", *CmdLineIpAddress)
207 Объявляет — uint32 CmdLinePort;
208 Объявляет — bool bPortOverridden = FParse::Value(FCommandLine::Get(), TEXT("LearningAgentsPort="), CmdLinePort);
209 Если (bPortOverridden)
211   Вызывает UE_LOGF(LogLearning, Display, "Using Port override from the cmdline: %u", CmdLinePort)
215 Объявляет — float CmdLineTimeout;
216 Объявляет — bool bTimeoutOverridden = FParse::Value(FCommandLine::Get(), TEXT("LearningAgentsTimeout="), CmdLineTimeout);
217 Если (bTimeoutOverridden)
219   Вызывает UE_LOGF(LogLearning, Display, "Overriding Timeout with value from the cmdline: %f", CmdLineTimeout)
222 Объявляет — FLearningAgentsCommunicator Communicator;
223 Записывает в Communicator.Trainer значение MakeShared<UE::Learning::FSocketTrainer>( Response, TrainerProcess.TrainerProcess, FParse::Param(FCommandLine::Get(), TEXT("LearningAgentsUseExternalTrainingProcess")) || SocketSettings.bUseExternalTrainingProcess, bHostnameOverridden ? *CmdLineHostname : bIpAddressOverridden ? *CmdLineIpAddress: *SocketSettings.IpAddress, bPortOverridden ? CmdLinePort : SocketSettings.Port, bTimeoutOverridden ? CmdLineTimeout : SocketSettings.Timeout, bHostnameOverridden)
234 Если (Response != UE::Learning::ETrainerResponse::Success)
236   Вызывает UE_LOGF(LogLearning, Error, "MakeSocketCommunicator: Failed to connect to training process: %ls. Check log for additional errors.", UE::Learning::Trainer::GetResponseString(Response))
237   Вызывает Communicator.Trainer->Terminate()
240 Возвращает Communicator
```

<a id="sym-253302"></a>

## UE::Learning::Agents::GetLearningAgentsCompletion

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsCompletions.cpp, строка 15 · function

```
ELearningAgentsCompletion UE::Learning::Agents::GetLearningAgentsCompletion(const ECompletionMode CompletionMode)
```

AST · строки 15–24

```
17 Выбор ветви — switch (CompletionMode)
19   Ветка ECompletionMode::Running
19     Возвращает ELearningAgentsCompletion::Running
20   Ветка ECompletionMode::Terminated
20     Возвращает ELearningAgentsCompletion::Termination
21   Ветка ECompletionMode::Truncated
21     Возвращает ELearningAgentsCompletion::Truncation
22   Ветка default
22     Вызывает UE_LOGF(LogLearning, Error, "Unknown Completion Mode.")
22     Возвращает ELearningAgentsCompletion::Running
```

<a id="sym-253303"></a>

## UE::Learning::Agents::GetCompletionMode

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsCompletions.cpp, строка 26 · function

```
ECompletionMode UE::Learning::Agents::GetCompletionMode(const ELearningAgentsCompletion Completion)
```

AST · строки 26–35

```
28 Выбор ветви — switch (Completion)
30   Ветка ELearningAgentsCompletion::Running
30     Возвращает ECompletionMode::Running
31   Ветка ELearningAgentsCompletion::Termination
31     Возвращает ECompletionMode::Terminated
32   Ветка ELearningAgentsCompletion::Truncation
32     Возвращает ECompletionMode::Truncated
33   Ветка default
33     Вызывает UE_LOGF(LogLearning, Error, "Unknown Completion.")
33     Возвращает ECompletionMode::Running
```

<a id="sym-253304"></a>

## UE::Learning::Agents::Private::GetCompletionName

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsCompletions.cpp, строка 39 · function

```
const TCHAR * UE::Learning::Agents::Private::GetCompletionName(const ELearningAgentsCompletion Completion)
```

AST · строки 39–48

```
41 Выбор ветви — switch (Completion)
43   Ветка ELearningAgentsCompletion::Running
43     Возвращает TEXT("Running")
44   Ветка ELearningAgentsCompletion::Termination
44     Возвращает TEXT("Termination")
45   Ветка ELearningAgentsCompletion::Truncation
45     Возвращает TEXT("Truncation")
46   Ветка default
46     Возвращает TEXT("Error")
```

<a id="sym-253305"></a>

## ULearningAgentsCompletions::IsCompletionRunning

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsCompletions.cpp, строка 53 · function

```
bool ULearningAgentsCompletions::IsCompletionRunning(const ELearningAgentsCompletion Completion)
```

Результат определяет оператор == для левого операнда Completion и правого операнда ELearningAgentsCompletion::Running.

AST · строки 53–56

```
55 Возвращает Completion == ELearningAgentsCompletion::Running
```

<a id="sym-253306"></a>

## ULearningAgentsCompletions::IsCompletionCompleted

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsCompletions.cpp, строка 58 · function

```
bool ULearningAgentsCompletions::IsCompletionCompleted(const ELearningAgentsCompletion Completion)
```

AST · строки 58–61

```
60 Возвращает Completion == ELearningAgentsCompletion::Truncation || Completion == ELearningAgentsCompletion::Termination
```

<a id="sym-253307"></a>

## ULearningAgentsCompletions::IsCompletionTruncation

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsCompletions.cpp, строка 63 · function

```
bool ULearningAgentsCompletions::IsCompletionTruncation(const ELearningAgentsCompletion Completion)
```

Результат определяет оператор == для левого операнда Completion и правого операнда ELearningAgentsCompletion::Truncation.

AST · строки 63–66

```
65 Возвращает Completion == ELearningAgentsCompletion::Truncation
```

<a id="sym-253308"></a>

## ULearningAgentsCompletions::IsCompletionTermination

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsCompletions.cpp, строка 68 · function

```
bool ULearningAgentsCompletions::IsCompletionTermination(const ELearningAgentsCompletion Completion)
```

Результат определяет оператор == для левого операнда Completion и правого операнда ELearningAgentsCompletion::Termination.

AST · строки 68–71

```
70 Возвращает Completion == ELearningAgentsCompletion::Termination
```

<a id="sym-253309"></a>

## ULearningAgentsCompletions::CompletionOr

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsCompletions.cpp, строка 74 · function

```
ELearningAgentsCompletion ULearningAgentsCompletions::CompletionOr(ELearningAgentsCompletion A,ELearningAgentsCompletion B)
```

AST · строки 74–85

```
76 Если ((A == ELearningAgentsCompletion::Running && B != ELearningAgentsCompletion::Running) || (A == ELearningAgentsCompletion::Truncation && B == ELearningAgentsCompletion::Termination))
79   Возвращает B
81 Иначе
83   Возвращает A
```

<a id="sym-253310"></a>

## ULearningAgentsCompletions::CompletionAnd

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsCompletions.cpp, строка 87 · function

```
ELearningAgentsCompletion ULearningAgentsCompletions::CompletionAnd(ELearningAgentsCompletion A,ELearningAgentsCompletion B)
```

AST · строки 87–98

```
89 Если (A == ELearningAgentsCompletion::Running || (A == ELearningAgentsCompletion::Truncation && B != ELearningAgentsCompletion::Running))
92   Возвращает A
94 Иначе
96   Возвращает B
```

<a id="sym-253311"></a>

## ULearningAgentsCompletions::CompletionNot

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsCompletions.cpp, строка 100 · function

```
ELearningAgentsCompletion ULearningAgentsCompletions::CompletionNot(ELearningAgentsCompletion A,ELearningAgentsCompletion NotRunningType)
```

AST · строки 100–103

```
102 Возвращает A == ELearningAgentsCompletion::Running ? NotRunningType : ELearningAgentsCompletion::Running
```

<a id="sym-253312"></a>

## ULearningAgentsCompletions::MakeCompletion

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsCompletions.cpp, строка 106 · function

```
ELearningAgentsCompletion ULearningAgentsCompletions::MakeCompletion(const ELearningAgentsCompletion CompletionType,const FName Tag,const bool bVisualLoggerEnabled,ULearningAgentsManagerListener * VisualLoggerListener,const int32 VisualLoggerAgentId,const FVector VisualLoggerLocation,const FLinearColor VisualLoggerColor)
```

AST · строки 106–132

```
116 Ветка препроцессора — #if UE_LEARNING_AGENTS_ENABLE_VISUAL_LOG
117   Если (bVisualLoggerEnabled && VisualLoggerListener)
119     Объявляет — const ULearningAgentsVisualLoggerObject* VisualLoggerObject = VisualLoggerListener->GetOrAddVisualLoggerObject(Tag);
121     Вызывает UE_LEARNING_AGENTS_VLOG_STRING(VisualLoggerObject, LogLearning, Display, VisualLoggerLocation, VisualLoggerColor.ToFColor(true), TEXT("Listener: %s\nTag: %s\nAgent Id: % 3i\nCompletion: [%s]"), *VisualLoggerListener->GetName(), *Tag.ToString(), VisualLoggerAgentId, UE::Learning::Agents::Private::GetCompletionName(CompletionType))
131 Возвращает CompletionType
```

<a id="sym-253313"></a>

## ULearningAgentsCompletions::MakeCompletionOnCondition

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsCompletions.cpp, строка 134 · function

```
ELearningAgentsCompletion ULearningAgentsCompletions::MakeCompletionOnCondition(const bool bCondition,const ELearningAgentsCompletion CompletionType,const FName Tag,const bool bVisualLoggerEnabled,ULearningAgentsManagerListener * VisualLoggerListener,const int32 VisualLoggerAgentId,const FVector VisualLoggerLocation,const FLinearColor VisualLoggerColor)
```

AST · строки 134–164

```
144 Объявляет — const ELearningAgentsCompletion Completion = bCondition ? CompletionType : ELearningAgentsCompletion::Running;
146 Ветка препроцессора — #if UE_LEARNING_AGENTS_ENABLE_VISUAL_LOG
147   Если (bVisualLoggerEnabled && VisualLoggerListener)
149     Объявляет — const ULearningAgentsVisualLoggerObject* VisualLoggerObject = VisualLoggerListener->GetOrAddVisualLoggerObject(Tag);
151     Вызывает UE_LEARNING_AGENTS_VLOG_STRING(VisualLoggerObject, LogLearning, Display, VisualLoggerLocation, VisualLoggerColor.ToFColor(true), TEXT("Listener: %s\nTag: %s\nAgent Id: % 3i\nCondition: [%s]\nCompletion Type: [%s]\nCompletion: [%s]"), *VisualLoggerListener->GetName(), *Tag.ToString(), VisualLoggerAgentId, bCondition ? TEXT("true") : TEXT("false"), UE::Learning::Agents::Private::GetCompletionName(CompletionType), UE::Learning::Agents::Private::GetCompletionName(Completion))
163 Возвращает Completion
```

<a id="sym-253314"></a>

## ULearningAgentsCompletions::MakeCompletionOnTimeElapsed

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsCompletions.cpp, строка 166 · function

```
ELearningAgentsCompletion ULearningAgentsCompletions::MakeCompletionOnTimeElapsed(const float Time,const float TimeThreshold,const ELearningAgentsCompletion CompletionType,const FName Tag,const bool bVisualLoggerEnabled,ULearningAgentsManagerListener * VisualLoggerListener,const int32 VisualLoggerAgentId,const FVector VisualLoggerLocation,const FLinearColor VisualLoggerColor)
```

AST · строки 166–200

```
177 Объявляет — const bool bCondition = Time > TimeThreshold;
178 Объявляет — const ELearningAgentsCompletion Completion = MakeCompletionOnCondition(bCondition, CompletionType);
180 Ветка препроцессора — #if UE_LEARNING_AGENTS_ENABLE_VISUAL_LOG
181   Если (bVisualLoggerEnabled && VisualLoggerListener)
183     Объявляет — const ULearningAgentsVisualLoggerObject* VisualLoggerObject = VisualLoggerListener->GetOrAddVisualLoggerObject(Tag);
185     Вызывает UE_LEARNING_AGENTS_VLOG_STRING(VisualLoggerObject, LogLearning, Display, VisualLoggerLocation, VisualLoggerColor.ToFColor(true), TEXT("Listener: %s\nTag: %s\nAgent Id: % 3i\nTime: [% 6.2f]\nThreshold: [% 6.2f]\nCondition: [%s]\nCompletion Type: [%s]\nCompletion: [%s]"), *VisualLoggerListener->GetName(), *Tag.ToString(), VisualLoggerAgentId, Time, TimeThreshold, bCondition ? TEXT("true") : TEXT("false"), UE::Learning::Agents::Private::GetCompletionName(CompletionType), UE::Learning::Agents::Private::GetCompletionName(Completion))
199 Возвращает Completion
```

<a id="sym-253315"></a>

## ULearningAgentsCompletions::MakeCompletionOnEpisodeStepsRecorded

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsCompletions.cpp, строка 202 · function

```
ELearningAgentsCompletion ULearningAgentsCompletions::MakeCompletionOnEpisodeStepsRecorded(const int32 EpisodeSteps,const int32 MaxEpisodeSteps,const ELearningAgentsCompletion CompletionType,const FName Tag,const bool bVisualLoggerEnabled,ULearningAgentsManagerListener * VisualLoggerListener,const int32 VisualLoggerAgentId,const FVector VisualLoggerLocation,const FLinearColor VisualLoggerColor)
```

AST · строки 202–236

```
213 Объявляет — const bool bCondition = EpisodeSteps >= MaxEpisodeSteps;
214 Объявляет — const ELearningAgentsCompletion Completion = MakeCompletionOnCondition(bCondition, CompletionType);
216 Ветка препроцессора — #if UE_LEARNING_AGENTS_ENABLE_VISUAL_LOG
217   Если (bVisualLoggerEnabled && VisualLoggerListener)
219     Объявляет — const ULearningAgentsVisualLoggerObject* VisualLoggerObject = VisualLoggerListener->GetOrAddVisualLoggerObject(Tag);
221     Вызывает UE_LEARNING_AGENTS_VLOG_STRING(VisualLoggerObject, LogLearning, Display, VisualLoggerLocation, VisualLoggerColor.ToFColor(true), TEXT("Listener: %s\nTag: %s\nAgent Id: % 3i\nEpisodeSteps: [% 4i]\nMaxEpisodeSteps: [% 4i]\nCondition: [%s]\nCompletion Type: [%s]\nCompletion: [%s]"), *VisualLoggerListener->GetName(), *Tag.ToString(), VisualLoggerAgentId, EpisodeSteps, MaxEpisodeSteps, bCondition ? TEXT("true") : TEXT("false"), UE::Learning::Agents::Private::GetCompletionName(CompletionType), UE::Learning::Agents::Private::GetCompletionName(Completion))
235 Возвращает Completion
```

<a id="sym-253316"></a>

## ULearningAgentsCompletions::MakeCompletionOnLocationDifferenceBelowThreshold

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsCompletions.cpp, строка 238 · function

```
ELearningAgentsCompletion ULearningAgentsCompletions::MakeCompletionOnLocationDifferenceBelowThreshold(const FVector LocationA,const FVector LocationB,const float DistanceThreshold,const ELearningAgentsCompletion CompletionType,const FName Tag,const bool bVisualLoggerEnabled,ULearningAgentsManagerListener * VisualLoggerListener,const int32 VisualLoggerAgentId,const FVector VisualLoggerLocation,const FLinearColor VisualLoggerColor)
```

AST · строки 238–294

```
250 Объявляет — const float Distance = FVector::Distance(LocationA, LocationB);
251 Объявляет — const bool bCondition = Distance < DistanceThreshold;
252 Объявляет — const ELearningAgentsCompletion Completion = MakeCompletionOnCondition(bCondition, CompletionType);
254 Ветка препроцессора — #if UE_LEARNING_AGENTS_ENABLE_VISUAL_LOG
255   Если (bVisualLoggerEnabled && VisualLoggerListener)
257     Объявляет — const ULearningAgentsVisualLoggerObject* VisualLoggerObject = VisualLoggerListener->GetOrAddVisualLoggerObject(Tag);
259     Вызывает UE_LEARNING_AGENTS_VLOG_LOCATION(VisualLoggerObject, LogLearning, Display, LocationA, 10, VisualLoggerColor.ToFColor(true), TEXT(""))
265     Вызывает UE_LEARNING_AGENTS_VLOG_SEGMENT(VisualLoggerObject, LogLearning, Display, LocationA, LocationB, VisualLoggerColor.ToFColor(true), TEXT(""))
271     Вызывает UE_LEARNING_AGENTS_VLOG_LOCATION(VisualLoggerObject, LogLearning, Display, LocationB, 10, VisualLoggerColor.ToFColor(true), TEXT(""))
277     Вызывает UE_LEARNING_AGENTS_VLOG_STRING(VisualLoggerObject, LogLearning, Display, VisualLoggerLocation, VisualLoggerColor.ToFColor(true), TEXT("Listener: %s\nTag: %s\nAgent Id: % 3i\nLocationA: [% 6.1f % 6.1f % 6.1f]\nLocationB: [% 6.1f % 6.1f % 6.1f]\nDistance: [% 6.2f]\nThreshold: [% 6.2f]\nCondition: [%s]\nCompletion Type: [%s]\nCompletion: [%s]"), *VisualLoggerListener->GetName(), *Tag.ToString(), VisualLoggerAgentId, LocationA.X, LocationA.Y, LocationA.Z, LocationB.X, LocationB.Y, LocationB.Z, Distance, DistanceThreshold, bCondition ? TEXT("true") : TEXT("false"), UE::Learning::Agents::Private::GetCompletionName(CompletionType), UE::Learning::Agents::Private::GetCompletionName(Completion))
293 Возвращает Completion
```

<a id="sym-253317"></a>

## ULearningAgentsCompletions::MakeCompletionOnLocationDifferenceAboveThreshold

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsCompletions.cpp, строка 296 · function

```
ELearningAgentsCompletion ULearningAgentsCompletions::MakeCompletionOnLocationDifferenceAboveThreshold(const FVector LocationA,const FVector LocationB,const float DistanceThreshold,const ELearningAgentsCompletion CompletionType,const FName Tag,const bool bVisualLoggerEnabled,ULearningAgentsManagerListener * VisualLoggerListener,const int32 VisualLoggerAgentId,const FVector VisualLoggerLocation,const FLinearColor VisualLoggerColor)
```

AST · строки 296–352

```
308 Объявляет — const float Distance = FVector::Distance(LocationA, LocationB);
309 Объявляет — const bool bCondition = Distance > DistanceThreshold;
310 Объявляет — const ELearningAgentsCompletion Completion = MakeCompletionOnCondition(bCondition, CompletionType);
312 Ветка препроцессора — #if UE_LEARNING_AGENTS_ENABLE_VISUAL_LOG
313   Если (bVisualLoggerEnabled && VisualLoggerListener)
315     Объявляет — const ULearningAgentsVisualLoggerObject* VisualLoggerObject = VisualLoggerListener->GetOrAddVisualLoggerObject(Tag);
317     Вызывает UE_LEARNING_AGENTS_VLOG_LOCATION(VisualLoggerObject, LogLearning, Display, LocationA, 10, VisualLoggerColor.ToFColor(true), TEXT(""))
323     Вызывает UE_LEARNING_AGENTS_VLOG_SEGMENT(VisualLoggerObject, LogLearning, Display, LocationA, LocationB, VisualLoggerColor.ToFColor(true), TEXT(""))
329     Вызывает UE_LEARNING_AGENTS_VLOG_LOCATION(VisualLoggerObject, LogLearning, Display, LocationB, 10, VisualLoggerColor.ToFColor(true), TEXT(""))
335     Вызывает UE_LEARNING_AGENTS_VLOG_STRING(VisualLoggerObject, LogLearning, Display, VisualLoggerLocation, VisualLoggerColor.ToFColor(true), TEXT("Listener: %s\nTag: %s\nAgent Id: % 3i\nLocationA: [% 6.1f % 6.1f % 6.1f]\nLocationB: [% 6.1f % 6.1f % 6.1f]\nDistance: [% 6.2f]\nThreshold: [% 6.2f]\nCondition: [%s]\nCompletion Type: [%s]\nCompletion: [%s]"), *VisualLoggerListener->GetName(), *Tag.ToString(), VisualLoggerAgentId, LocationA.X, LocationA.Y, LocationA.Z, LocationB.X, LocationB.Y, LocationB.Z, Distance, DistanceThreshold, bCondition ? TEXT("true") : TEXT("false"), UE::Learning::Agents::Private::GetCompletionName(CompletionType), UE::Learning::Agents::Private::GetCompletionName(Completion))
351 Возвращает Completion
```

<a id="sym-253318"></a>

## ULearningAgentsCompletions::MakeCompletionOnLocationOutsideBounds

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsCompletions.cpp, строка 354 · function

```
ELearningAgentsCompletion ULearningAgentsCompletions::MakeCompletionOnLocationOutsideBounds(const FVector Location,const FTransform BoundsTransform,const FVector BoundsMins,const FVector BoundsMaxs,const ELearningAgentsCompletion CompletionType,const FName Tag,const bool bVisualLoggerEnabled,ULearningAgentsManagerListener * VisualLoggerListener,const int32 VisualLoggerAgentId,const FVector VisualLoggerLocation,const FLinearColor VisualLoggerColor)
```

AST · строки 354–416

```
367 Объявляет — const FVector LocalLocation = BoundsTransform.InverseTransformPosition(Location);
369 Объявляет — const bool bCondition = ( LocalLocation.X < BoundsMins.X || LocalLocation.X > BoundsMaxs.X || LocalLocation.Y < BoundsMins.Y || LocalLocation.Y > BoundsMaxs.Y || LocalLocation.Z < BoundsMins.Z || LocalLocation.Z > BoundsMaxs.Z);
374 Объявляет — const ELearningAgentsCompletion Completion = MakeCompletionOnCondition(bCondition, CompletionType);
376 Ветка препроцессора — #if UE_LEARNING_AGENTS_ENABLE_VISUAL_LOG
377   Если (bVisualLoggerEnabled && VisualLoggerListener)
379     Объявляет — const ULearningAgentsVisualLoggerObject* VisualLoggerObject = VisualLoggerListener->GetOrAddVisualLoggerObject(Tag);
381     Вызывает UE_LEARNING_AGENTS_VLOG_LOCATION(VisualLoggerObject, LogLearning, Display, Location, 10, VisualLoggerColor.ToFColor(true), TEXT(""))
387     Вызывает UE_LEARNING_AGENTS_VLOG_SEGMENT(VisualLoggerObject, LogLearning, Display, Location, BoundsTransform.GetLocation(), VisualLoggerColor.ToFColor(true), TEXT(""))
393     Вызывает UE_LEARNING_AGENTS_VLOG_OBOX(VisualLoggerObject, LogLearning, Display, FBox(BoundsMins, BoundsMaxs), BoundsTransform.ToMatrixWithScale(), VisualLoggerColor.ToFColor(true), TEXT(""))
399     Вызывает UE_LEARNING_AGENTS_VLOG_STRING(VisualLoggerObject, LogLearning, Display, VisualLoggerLocation, VisualLoggerColor.ToFColor(true), TEXT("Listener: %s\nTag: %s\nAgent Id: % 3i\nLocation: [% 6.1f % 6.1f % 6.1f]\nLocal Location: [% 6.1f % 6.1f % 6.1f]\nBounds Mins: [% 6.1f % 6.1f % 6.1f]\nBounds Maxs: [% 6.1f % 6.1f % 6.1f]\nCondition: [%s]\nCompletion Type: [%s]\nCompletion: [%s]"), *VisualLoggerListener->GetName(), *Tag.ToString(), VisualLoggerAgentId, Location.X, Location.Y, Location.Z, LocalLocation.X, LocalLocation.Y, LocalLocation.Z, BoundsMins.X, BoundsMins.Y, BoundsMins.Z, BoundsMaxs.X, BoundsMaxs.Y, BoundsMaxs.Z, bCondition ? TEXT("true") : TEXT("false"), UE::Learning::Agents::Private::GetCompletionName(CompletionType), UE::Learning::Agents::Private::GetCompletionName(Completion))
415 Возвращает Completion
```

<a id="sym-253319"></a>

## ULearningAgentsEntitiesManagerComponent::InitializeLearningComponent

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsEntitiesManagerComponent.cpp, строка 11 · function

```
void ULearningAgentsEntitiesManagerComponent::InitializeLearningComponent()
```

AST · строки 11–34

```
13 Объявляет — TObjectPtr<ALearningAgentsGymBase> Gym = Cast<ALearningAgentsGymBase>(GetOwner());
14 Если (Gym)
16   Если (!CheckEntityClasses())
18     Завершает вызов без значения
21   Если (Gym->GetLocalRole() == ROLE_Authority)
23     Перебор — for (FLearningAgentsEntityInfo& EntityInfo : Entities)
25       Объявляет — int32 SpawnCount = 0;
26       Если (ensure(Gym->GetRandomStream()))
28         Записывает в SpawnCount значение Gym->GetRandomStream()->RandRange(EntityInfo.EpisodeEntitySpawnCountMin, EntityInfo.EpisodeEntitySpawnCountMax)
30       Вызывает SpawnEntitiesAtRandomLocations(EntityInfo.EntityClass, EntityInfo.EntitySpawnZOffset, SpawnCount)
```

<a id="sym-253320"></a>

## ULearningAgentsEntitiesManagerComponent::ResetLearningComponent

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsEntitiesManagerComponent.cpp, строка 36 · function

```
void ULearningAgentsEntitiesManagerComponent::ResetLearningComponent()
```

AST · строки 36–79

```
38 Объявляет — TObjectPtr<ALearningAgentsGymBase> Gym = Cast<ALearningAgentsGymBase>(GetOwner());
39 Если (Gym)
41   Если (!CheckEntityClasses())
43     Завершает вызов без значения
45   Перебор — for (TPair<FName, FSpawnedEntitiesInfo>& UniqueTypeEntities : EntitiesPool)
47     Объявляет — int32 SpawnCount = 0;
48     Если (ensure(Gym->GetRandomStream()))
50       Записывает в SpawnCount значение Gym->GetRandomStream()->RandRange(UniqueTypeEntities.Value.EntityInfo.EpisodeEntitySpawnCountMin, UniqueTypeEntities.Value.EntityInfo.EpisodeEntitySpawnCountMax)
52     Цикл — for (int32 i = 0; i < UniqueTypeEntities.Value.SpawnedEntities.Num(); ++i)
54       Если (i < SpawnCount)
57         Если (TObjectPtr<AActor> ActorEntity = Cast<AActor>(UniqueTypeEntities.Value.SpawnedEntities[i].GetObject()))
59           Объявляет — FTransform RandomTransform;
60           Вызывает RandomizeTransform(RandomTransform, UniqueTypeEntities.Value.EntityInfo.EntitySpawnZOffset)
61           Вызывает ActorEntity->SetActorTransform(RandomTransform)
64         Вызывает ILearningAgentsEntityInterface::Execute_ResetEntity(UniqueTypeEntities.Value.SpawnedEntities[i].GetObject(), Gym)
65         Вызывает ILearningAgentsEntityInterface::Execute_EnableEntity(UniqueTypeEntities.Value.SpawnedEntities[i].GetObject())
67         Если (int32 AdditionalSpawnCount = SpawnCount - i - 1)
69           Вызывает SpawnEntitiesAtRandomLocations(UniqueTypeEntities.Value.EntityInfo.EntityClass, UniqueTypeEntities.Value.EntityInfo.EntitySpawnZOffset, SpawnCount - i - 1)
72       Иначе
74         Вызывает ILearningAgentsEntityInterface::Execute_DisableEntity(UniqueTypeEntities.Value.SpawnedEntities[i].GetObject())
```

<a id="sym-253321"></a>

## ULearningAgentsEntitiesManagerComponent::SpawnEntitiesAtRandomLocations

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsEntitiesManagerComponent.cpp, строка 81 · function

```
TScriptInterface<ILearningAgentsEntityInterface> ULearningAgentsEntitiesManagerComponent::SpawnEntitiesAtRandomLocations(TSubclassOf<AActor> EntityClass,float EntitySpawnZOffset,int32 SpawnCount)
```

AST · строки 81–102

```
83 Если (SpawnCount <= 0)
85   Вызывает UE_LOGF(LogLearning, Warning, "Spawn Count must be greater than 0 in %ls!", *EntityClass->GetName())
86   Возвращает TScriptInterface<ILearningAgentsEntityInterface>()
89 Объявляет — FTransform Transform = FTransform();
90 Вызывает RandomizeTransform(Transform, EntitySpawnZOffset)
92 Объявляет — TArray<TScriptInterface<ILearningAgentsEntityInterface>> SpawnedEntities = SpawnEntities(EntityClass, EntitySpawnZOffset, SpawnCount, Transform);
93 Если (!SpawnedEntities.IsEmpty())
95   Возвращает SpawnedEntities.Top()
97 Иначе
99   Вызывает UE_LOGF(LogLearning, Warning, "Could not spawn entity from class %ls!", *EntityClass->GetName())
100   Возвращает TScriptInterface<ILearningAgentsEntityInterface>()
```

<a id="sym-253322"></a>

## ULearningAgentsEntitiesManagerComponent::SpawnEntityAtProjectedLocation

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsEntitiesManagerComponent.cpp, строка 104 · function

```
TScriptInterface<ILearningAgentsEntityInterface> ULearningAgentsEntitiesManagerComponent::SpawnEntityAtProjectedLocation(TSubclassOf<AActor> EntityClass,float EntitySpawnZOffset,const FTransform & InTransform)
```

AST · строки 104–119

```
106 Объявляет — FTransform Transform = InTransform;
107 Вызывает ProjectTransform(Transform)
109 Объявляет — TArray<TScriptInterface<ILearningAgentsEntityInterface>> SpawnedEntities = SpawnEntities(EntityClass, EntitySpawnZOffset, 1, Transform);
110 Если (!SpawnedEntities.IsEmpty())
112   Возвращает SpawnedEntities.Top()
114 Иначе
116   Вызывает UE_LOGF(LogLearning, Warning, "Could not spawn entity from class %ls!", *EntityClass->GetName())
117   Возвращает TScriptInterface<ILearningAgentsEntityInterface>()
```

<a id="sym-253323"></a>

## ULearningAgentsEntitiesManagerComponent::SpawnEntities

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsEntitiesManagerComponent.cpp, строка 121 · function

```
TArray<TScriptInterface<ILearningAgentsEntityInterface>> ULearningAgentsEntitiesManagerComponent::SpawnEntities(TSubclassOf<AActor> EntityClass,float EntitySpawnZOffset,int32 SpawnCount,const FTransform & InTransform)
```

AST · строки 121–207

```
123 Объявляет — TArray<TScriptInterface<ILearningAgentsEntityInterface>> SpawnedEntities;
124 Вызывает SpawnedEntities.SetNumUninitialized(SpawnCount)
126 Если (SpawnCount <= 0)
128   Вызывает UE_LOGF(LogLearning, Warning, "Spawn Count must be greater than 0 in %ls!", *EntityClass->GetName())
129   Возвращает SpawnedEntities
132 Объявляет — FActorSpawnParameters SpawnParameters;
133 Записывает в SpawnParameters.Owner значение GetOwner()
135 Объявляет — FTransform Transform = InTransform;
137 Объявляет — int32 SuccessfulSpawnCount = 0;
138 Если (FSpawnedEntitiesInfo* SpawnEntitiesInfo = EntitiesPool.Find(EntityClass->GetFName()))
140   Перебор — for (TScriptInterface<ILearningAgentsEntityInterface>& Entity : SpawnEntitiesInfo->SpawnedEntities)
142     Если (SuccessfulSpawnCount == SpawnCount)
144       Возвращает SpawnedEntities
146     Если (!ILearningAgentsEntityInterface::Execute_IsEntityEnabled(Entity.GetObject()))
148       Если (TObjectPtr<AActor> ActorEntity = Cast<AActor>(Entity.GetObject()))
150         Вызывает ActorEntity->SetActorTransform(Transform)
153       Вызывает ILearningAgentsEntityInterface::Execute_EnableEntity(Entity.GetObject())
154       Вызывает SpawnedEntities.Add(Entity)
156       Операция — SuccessfulSpawnCount++
160   Цикл — for (int32 Index = SuccessfulSpawnCount; SuccessfulSpawnCount < SpawnCount; ++SuccessfulSpawnCount)
162     Если (EntityClass->IsChildOf(AActor::StaticClass()))
164       Объявляет — TObjectPtr<AActor> Entity = GetWorld()->SpawnActor<AActor>(EntityClass, Transform.GetLocation(), Transform.GetRotation().Rotator(), SpawnParameters);
165       Если (TObjectPtr<ALearningAgentsGymBase> Gym = Cast<ALearningAgentsGymBase>(GetOwner()))
167         Вызывает ILearningAgentsEntityInterface::Execute_InitializeEntity(Entity, Gym)
169       Вызывает SpawnEntitiesInfo->SpawnedEntities.Add(Entity)
170       Вызывает SpawnedEntities.Add(TScriptInterface<ILearningAgentsEntityInterface>(Entity))
172     Иначе
174       Вызывает UE_LOGF(LogLearning, Warning, "Could not spawn entity from class %ls because it's not an AActor!", *EntityClass->GetName())
179 Иначе
181   Объявляет — FSpawnedEntitiesInfo NewSpawnEntitiesInfo;
182   Объявляет — FLearningAgentsEntityInfo NewEntityInfo;
183   Записывает в NewEntityInfo.EntityClass значение EntityClass
184   Записывает в NewEntityInfo.EntitySpawnZOffset значение EntitySpawnZOffset
185   Записывает в NewSpawnEntitiesInfo.EntityInfo значение NewEntityInfo
187   Цикл — for (int32 Index = 0; Index < SpawnCount; ++Index)
189     Если (EntityClass->IsChildOf(AActor::StaticClass()))
191       Объявляет — TObjectPtr<AActor> Entity = GetWorld()->SpawnActor<AActor>(EntityClass, Transform.GetLocation(), Transform.GetRotation().Rotator(), SpawnParameters);
192       Если (TObjectPtr<ALearningAgentsGymBase> Gym = Cast<ALearningAgentsGymBase>(GetOwner()))
194         Вызывает ILearningAgentsEntityInterface::Execute_InitializeEntity(Entity, Gym)
196       Вызывает NewSpawnEntitiesInfo.SpawnedEntities.Add(Entity)
197       Вызывает SpawnedEntities.Add(TScriptInterface<ILearningAgentsEntityInterface>(Entity))
199     Иначе
201       Вызывает UE_LOGF(LogLearning, Warning, "Could not spawn entity from class %ls because it's not an AActor!", *EntityClass->GetName())
204   Вызывает EntitiesPool.Add(EntityClass->GetFName(), NewSpawnEntitiesInfo)
206 Возвращает SpawnedEntities
```

<a id="sym-253324"></a>

## ULearningAgentsEntitiesManagerComponent::BeginPlay

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsEntitiesManagerComponent.cpp, строка 209 · function

```
void ULearningAgentsEntitiesManagerComponent::BeginPlay()
```

AST · строки 209–221

```
211 Вызывает Super::BeginPlay()
212 Если (CheckEntityClasses())
214   Перебор — for (FLearningAgentsEntityInfo& EntityInfo : Entities)
216     Объявляет — FSpawnedEntitiesInfo SpawnedEntitiesInfo;
217     Записывает в SpawnedEntitiesInfo.EntityInfo значение EntityInfo
218     Вызывает EntitiesPool.Add(EntityInfo.EntityClass->GetFName(), SpawnedEntitiesInfo)
```

<a id="sym-253325"></a>

## ULearningAgentsEntitiesManagerComponent::ProjectTransform

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsEntitiesManagerComponent.cpp, строка 223 · function

```
void ULearningAgentsEntitiesManagerComponent::ProjectTransform(FTransform & Transform) const
```

AST · строки 223–233

```
225 Если (TObjectPtr<ALearningAgentsGymBase> Gym = Cast<ALearningAgentsGymBase>(GetOwner()))
227   Вызывает Transform.SetLocation(Gym->ProjectPointToGym(Transform.GetLocation()))
229 Иначе
231   Вызывает UE_LOGF(LogLearning, Warning, "Entities Manager Component attached to an owner that is not a ALearningAgentsGymBase!")
```

<a id="sym-253326"></a>

## ULearningAgentsEntitiesManagerComponent::RandomizeTransform

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsEntitiesManagerComponent.cpp, строка 235 · function

```
void ULearningAgentsEntitiesManagerComponent::RandomizeTransform(FTransform & OutTransform,float LocationZOffset) const
```

AST · строки 235–248

```
237 Если (TObjectPtr<ALearningAgentsGymBase> Gym = Cast<ALearningAgentsGymBase>(GetOwner()))
239   Объявляет — FVector Location = Gym->GenerateRandomLocationInGym();
240   Обновляет Location.Z операцией += с LocationZOffset
241   Вызывает OutTransform.SetLocation(Location)
242   Вызывает OutTransform.SetRotation(Gym->GenerateRandomRotationInGym().Quaternion())
244 Иначе
246   Вызывает UE_LOGF(LogLearning, Warning, "Entities Manager Component attached to an owner that is not a ALearningAgentsGymBase!")
```

<a id="sym-253327"></a>

## ULearningAgentsEntitiesManagerComponent::CheckEntityClasses

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsEntitiesManagerComponent.cpp, строка 250 · function

```
bool ULearningAgentsEntitiesManagerComponent::CheckEntityClasses() const
```

AST · строки 250–273

```
252 Если (Entities.IsEmpty())
254   Вызывает UE_LOGF(LogLearning, Error, "No entity classes are setup for %ls!", *GetName())
255   Возвращает false
258 Перебор — for (const FLearningAgentsEntityInfo& EntityInfo : Entities)
260   Если (!EntityInfo.EntityClass)
262     Вызывает UE_LOGF(LogLearning, Error, "An entity spawn entry is set to None for %ls!", *GetName())
263     Возвращает false
266   Если (!EntityInfo.EntityClass->ImplementsInterface(ULearningAgentsEntityInterface::StaticClass()))
268     Вызывает UE_LOGF(LogLearning, Error, "Invalid entity class! %ls does not implement ILearningAgentsEntityInterface!", *EntityInfo.EntityClass->GetName())
269     Возвращает false
272 Возвращает true
```

<a id="sym-253328"></a>

## FLearningAgentsFlowMatchingTrainerTrainingSettings::AsJsonConfig

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsFlowMatchingTrainer.cpp, строка 24 · function

```
TSharedRef<FJsonObject> FLearningAgentsFlowMatchingTrainerTrainingSettings::AsJsonConfig() const
```

AST · строки 24–41

```
26 Объявляет — TSharedRef<FJsonObject> ConfigObject = MakeShared<FJsonObject>();
28 Вызывает ConfigObject->SetNumberField(TEXT("IterationNum"), Hyperparameters.NumberOfIterations)
29 Вызывает ConfigObject->SetNumberField(TEXT("LearningRate"), Hyperparameters.LearningRate)
30 Вызывает ConfigObject->SetNumberField(TEXT("WeightDecay"), Hyperparameters.WeightDecay)
31 Вызывает ConfigObject->SetNumberField(TEXT("BatchSize"), Hyperparameters.BatchSize)
33 Вызывает ConfigObject->SetNumberField(TEXT("ObservationNoiseScale"), Hyperparameters.ObservationNoiseScale)
34 Вызывает ConfigObject->SetBoolField(TEXT("NormalizeLatents"), Hyperparameters.bNormalizeLatents)
35 Вызывает ConfigObject->SetNumberField(TEXT("Seed"), Hyperparameters.RandomSeed)
37 Вызывает ConfigObject->SetBoolField(TEXT("SaveSnapshots"), LoggingSettings.bSaveSnapshots)
38 Вызывает ConfigObject->SetNumberField(TEXT("IterationsPerSnapshot"), LoggingSettings.IterationsPerSnapshot)
40 Возвращает ConfigObject
```

<a id="sym-253329"></a>

## ULearningAgentsFlowMatchingTrainer::ULearningAgentsFlowMatchingTrainer

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsFlowMatchingTrainer.cpp, строка 43 · function

```
ULearningAgentsFlowMatchingTrainer::ULearningAgentsFlowMatchingTrainer()
```

AST · строки 43–43

```
43 Инициализирует — : Super(FObjectInitializer::Get())
43 Пустое тело функции.
```

<a id="sym-253330"></a>

## ULearningAgentsFlowMatchingTrainer::ULearningAgentsFlowMatchingTrainer

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsFlowMatchingTrainer.cpp, строка 44 · function

```
ULearningAgentsFlowMatchingTrainer::ULearningAgentsFlowMatchingTrainer(FVTableHelper & Helper)
```

AST · строки 44–44

```
44 Инициализирует — : Super(Helper)
44 Пустое тело функции.
```

<a id="sym-253331"></a>

## ULearningAgentsFlowMatchingTrainer::~ULearningAgentsFlowMatchingTrainer

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsFlowMatchingTrainer.cpp, строка 45 · prototype

```
ULearningAgentsFlowMatchingTrainer::~ULearningAgentsFlowMatchingTrainer()
```

Явное объявление · строки 45–45

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-253332"></a>

## ULearningAgentsFlowMatchingTrainer::BeginDestroy

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsFlowMatchingTrainer.cpp, строка 47 · function

```
void ULearningAgentsFlowMatchingTrainer::BeginDestroy()
```

AST · строки 47–55

```
49 Если (IsTraining())
51   Вызывает EndTraining()
54 Вызывает Super::BeginDestroy()
```

<a id="sym-253333"></a>

## ULearningAgentsFlowMatchingTrainer::MakeFlowMatchingTrainer

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsFlowMatchingTrainer.cpp, строка 57 · function

```
ULearningAgentsFlowMatchingTrainer * ULearningAgentsFlowMatchingTrainer::MakeFlowMatchingTrainer(ULearningAgentsManager * & InManager,ULearningAgentsInteractor * & InInteractor,ULearningAgentsFlowMatching * & InFlowMatchingModel,const FLearningAgentsCommunicator & Communicator,TSubclassOf<ULearningAgentsFlowMatchingTrainer> Class,const FName Name)
```

AST · строки 57–85

```
65 Если (!InManager)
67   Вызывает UE_LOGFMT(LogLearning, Error, "MakeFlowMatchingTrainer: InManager is nullptr.")
68   Возвращает nullptr
71 Если (!Class)
73   Вызывает UE_LOGFMT(LogLearning, Error, "MakeFlowMatchingTrainer: Class is nullptr.")
74   Возвращает nullptr
77 Объявляет — const FName UniqueName = MakeUniqueObjectName(InManager, Class, Name, EUniqueObjectNameOptions::GloballyUnique);
79 Объявляет — ULearningAgentsFlowMatchingTrainer* FlowMatchingTrainer = NewObject<ULearningAgentsFlowMatchingTrainer>(InManager, Class, UniqueName);
80 Если (!FlowMatchingTrainer)
80   Возвращает nullptr
82 Вызывает FlowMatchingTrainer->SetupFlowMatchingTrainer(InManager, InInteractor, InFlowMatchingModel, Communicator)
84 Возвращает FlowMatchingTrainer->IsSetup() ? FlowMatchingTrainer : nullptr
```

<a id="sym-253334"></a>

## ULearningAgentsFlowMatchingTrainer::SetupFlowMatchingTrainer

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsFlowMatchingTrainer.cpp, строка 87 · function

```
void ULearningAgentsFlowMatchingTrainer::SetupFlowMatchingTrainer(ULearningAgentsManager * InManager,ULearningAgentsInteractor * InInteractor,ULearningAgentsFlowMatching * InFlowMatchingModel,const FLearningAgentsCommunicator & Communicator)
```

AST · строки 87–143

```
93 Если (IsSetup())
95   Вызывает UE_LOGFMT(LogLearning, Error, "{Name}: Setup already performed!", ("Name", GetName()))
96   Завершает вызов без значения
99 Если (!InManager)
101   Вызывает UE_LOGFMT(LogLearning, Error, "{Name}: InManager is nullptr.", ("Name", GetName()))
102   Завершает вызов без значения
105 Если (!InInteractor)
107   Вызывает UE_LOGFMT(LogLearning, Error, "{Name}: InInteractor is nullptr.", ("Name", GetName()))
108   Завершает вызов без значения
111 Если (!InInteractor->IsSetup())
113   Вызывает UE_LOGFMT(LogLearning, Error, "{Name}: {Interactor}'s Setup must be run before it can be used.", ("Name", GetName()), ("Interactor", InInteractor->GetName()))
114   Завершает вызов без значения
117 Если (!InFlowMatchingModel)
119   Вызывает UE_LOGFMT(LogLearning, Error, "{Name}: InFlowMatchingModel is nullptr.", ("Name", GetName()))
120   Завершает вызов без значения
123 Если (!InFlowMatchingModel->IsSetup())
125   Вызывает UE_LOGFMT(LogLearning, Error, "{Name}: {InFlowMatchingModel}'s Setup must be run before it can be used.", ("Name", GetName()), ("InFlowMatchingModel", InFlowMatchingModel->GetName()))
126   Завершает вызов без значения
129 Если (!Communicator.Trainer)
131   Вызывает UE_LOGFMT(LogLearning, Error, "{Name}: Communicator's Trainer is nullptr.", ("Name", GetName()))
132   Завершает вызов без значения
135 Записывает в Manager значение InManager
136 Записывает в Interactor значение InInteractor
137 Записывает в Model значение InFlowMatchingModel
138 Записывает в Trainer значение Communicator.Trainer
140 Записывает в bIsSetup значение true
142 Вызывает Manager->AddListener(this)
```

<a id="sym-253335"></a>

## ULearningAgentsFlowMatchingTrainer::BeginTraining

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsFlowMatchingTrainer.cpp, строка 145 · function

```
void ULearningAgentsFlowMatchingTrainer::BeginTraining(const ULearningAgentsRecording * Recording,const FLearningAgentsFlowMatchingTrainerSettings & FlowMatchingTrainerSettings,const FLearningAgentsFlowMatchingTrainerTrainingSettings & FlowMatchingTrainerTrainingSettings,const FLearningAgentsTrainerProcessSettings & FlowMatchingTrainerPathSettings)
```

AST · строки 145–242

```
151 Если (!IsSetup())
153   Вызывает UE_LOGFMT(LogLearning, Error, "{Name}: Setup not complete.", ("Name", GetName()))
154   Завершает вызов без значения
157 Если (IsTraining())
159   Вызывает UE_LOGFMT(LogLearning, Error, "{Name}: Cannot begin training as we are already training!", ("Name", GetName()))
160   Завершает вызов без значения
163 Если (!Recording)
165   Вызывает UE_LOGFMT(LogLearning, Error, "{Name}: Recording is nullptr.", ("Name", GetName()))
166   Завершает вызов без значения
169 Если (Recording->Records.IsEmpty())
171   Вызывает UE_LOGFMT(LogLearning, Error, "{Name}: Recording is empty!", ("Name", GetName()))
172   Завершает вызов без значения
176 Записывает в ReplayBuffer значение Recording->BuildReplayBuffer( Interactor, FlowMatchingTrainerSettings.RecordingFilterTag, FlowMatchingTrainerTrainingSettings.ValidationSettings.bCheckObservationSchemaCompatibility, FlowMatchingTrainerTrainingSettings.ValidationSettings.bCheckActionSchemaCompatibility)
182 Если (!ReplayBuffer)
184   Вызывает UE_LOGFMT(LogLearning, Warning, "{Name}: Recording contains no valid training data.", ("Name", GetName()))
185   Завершает вызов без значения
188 Записывает в DenoiserNetworkId значение Trainer->AddNetwork(*Model->GetDenoiserNetworkAsset()->NeuralNetworkData)
189 Записывает в EncoderNetworkId значение Trainer->AddNetwork(*Model->GetEncoderNetworkAsset()->NeuralNetworkData)
190 Записывает в DecoderNetworkId значение Trainer->AddNetwork(*Model->GetDecoderNetworkAsset()->NeuralNetworkData)
191 Записывает в ReplayBufferId значение Trainer->AddReplayBuffer(*ReplayBuffer)
193 Объявляет — TSharedRef<FJsonObject> DataConfigObject = CreateDataConfig();
194 Объявляет — TSharedRef<FJsonObject> ModelConfigObject = CreateModelConfig();
195 Объявляет — TSharedRef<FJsonObject> TrainerConfigObject = CreateTrainerConfig(FlowMatchingTrainerTrainingSettings);
197 Вызывает UE_LOGFMT(LogLearning, Display, "{Name}: Sending configs...", ("Name", GetName()))
198 Вызывает SendConfigs(DataConfigObject, ModelConfigObject, TrainerConfigObject)
200 Вызывает UE_LOGFMT(LogLearning, Display, "{Name}: Flow Matching Training Started", ("Name", GetName()))
201 Объявляет — UE::Learning::ETrainerResponse Response = UE::Learning::ETrainerResponse::Success;
203 Вызывает UE_LOGFMT(LogLearning, Display, "{Name}: Sending / Receiving initial Denoiser...", ("Name", GetName()))
204 Записывает в Response значение Trainer->SendNetwork(DenoiserNetworkId, *Model->GetDenoiserNetworkAsset()->NeuralNetworkData)
205 Если (Response != UE::Learning::ETrainerResponse::Success)
207   Вызывает UE_LOGFMT(LogLearning, Error, "{Name}: Error sending Denoiser to trainer: {Response}. Check log for additional errors.", ("Name", GetName()), ("Response", UE::Learning::Trainer::GetResponseString(Response)))
208   Записывает в bHasTrainingFailed значение true
209   Вызывает Trainer->Terminate()
210   Завершает вызов без значения
213 Записывает в Response значение Trainer->SendNetwork(EncoderNetworkId, *Model->GetEncoderNetworkAsset()->NeuralNetworkData)
214 Если (Response != UE::Learning::ETrainerResponse::Success)
216   Вызывает UE_LOGFMT(LogLearning, Error, "{Name}: Error sending encoder to trainer: {Response}. Check log for additional errors.", ("Name", GetName()), ("Response", UE::Learning::Trainer::GetResponseString(Response)))
217   Записывает в bHasTrainingFailed значение true
218   Вызывает Trainer->Terminate()
219   Завершает вызов без значения
222 Записывает в Response значение Trainer->SendNetwork(DecoderNetworkId, *Model->GetDecoderNetworkAsset()->NeuralNetworkData)
223 Если (Response != UE::Learning::ETrainerResponse::Success)
225   Вызывает UE_LOGFMT(LogLearning, Error, "{Name}: Error sending Decoder to trainer: {Response}. Check log for additional errors.", ("Name", GetName()), ("Response", UE::Learning::Trainer::GetResponseString(Response)))
226   Записывает в bHasTrainingFailed значение true
227   Вызывает Trainer->Terminate()
228   Завершает вызов без значения
231 Вызывает UE_LOGFMT(LogLearning, Display, "{Name}: Sending Experience...", ("Name", GetName()))
232 Записывает в Response значение Trainer->SendReplayBuffer(ReplayBufferId, *ReplayBuffer)
233 Если (Response != UE::Learning::ETrainerResponse::Success)
235   Вызывает UE_LOGFMT(LogLearning, Error, "{Name}: Error sending experience to trainer: {Response}. Check log for additional errors.", ("Name", GetName()), ("Response", UE::Learning::Trainer::GetResponseString(Response)))
236   Записывает в bHasTrainingFailed значение true
237   Вызывает Trainer->Terminate()
238   Завершает вызов без значения
241 Записывает в bIsTraining значение true
```

<a id="sym-253336"></a>

## ULearningAgentsFlowMatchingTrainer::ExportToFile

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsFlowMatchingTrainer.cpp, строка 244 · function

```
void ULearningAgentsFlowMatchingTrainer::ExportToFile(UE::Learning::FFileTrainer & FileTrainer,const ULearningAgentsRecording * Recording,const FLearningAgentsFlowMatchingTrainerSettings & FlowMatchingTrainerSettings,const FLearningAgentsFlowMatchingTrainerTrainingSettings & FlowMatchingTrainerTrainingSettings,UE::Learning::ETrainerExportFlags ExportFlags)
```

AST · строки 244–328

```
251 Объявляет — using namespace UE::Learning;
253 Если (!IsSetup())
255   Вызывает UE_LOGFMT(LogLearning, Error, "{Name}: Setup not complete.", ("Name", GetName()))
256   Завершает вызов без значения
259 Если (IsTraining())
261   Вызывает UE_LOGFMT(LogLearning, Error, "{Name}: Cannot export while training is active.", ("Name", GetName()))
262   Завершает вызов без значения
265 Объявляет — const bool bNeedReplayBuffers = EnumHasAnyFlags(ExportFlags, ETrainerExportFlags::ReplayBuffers);
266 Объявляет — const bool bNeedNetworks = EnumHasAnyFlags(ExportFlags, ETrainerExportFlags::Networks);
267 Объявляет — const bool bNeedTrainerConfig = EnumHasAnyFlags(ExportFlags, ETrainerExportFlags::TrainerConfig);
270 Если (bNeedNetworks)
272   Записывает в DenoiserNetworkId значение FileTrainer.AddNetwork(*Model->GetDenoiserNetworkAsset()->NeuralNetworkData)
273   Записывает в EncoderNetworkId значение FileTrainer.AddNetwork(*Model->GetEncoderNetworkAsset()->NeuralNetworkData)
274   Записывает в DecoderNetworkId значение FileTrainer.AddNetwork(*Model->GetDecoderNetworkAsset()->NeuralNetworkData)
278 Если (bNeedReplayBuffers)
280   Если (!Recording)
282     Вызывает UE_LOGFMT(LogLearning, Error, "{Name}: Recording is nullptr.", ("Name", GetName()))
283     Завершает вызов без значения
286   Если (Recording->Records.IsEmpty())
288     Вызывает UE_LOGFMT(LogLearning, Error, "{Name}: Recording is empty!", ("Name", GetName()))
289     Завершает вызов без значения
292   Записывает в ReplayBuffer значение Recording->BuildReplayBuffer( Interactor, FlowMatchingTrainerSettings.RecordingFilterTag, FlowMatchingTrainerTrainingSettings.ValidationSettings.bCheckObservationSchemaCompatibility, FlowMatchingTrainerTrainingSettings.ValidationSettings.bCheckActionSchemaCompatibility)
298   Если (!ReplayBuffer)
300     Вызывает UE_LOGFMT(LogLearning, Warning, "{Name}: Recording contains no valid training data.", ("Name", GetName()))
301     Завершает вызов без значения
304   Записывает в ReplayBufferId значение FileTrainer.AddReplayBuffer(*ReplayBuffer)
308 Объявляет — TSharedRef<FJsonObject> DataConfigObject = bNeedReplayBuffers ? CreateDataConfig() : MakeShared<FJsonObject>();
309 Объявляет — TSharedRef<FJsonObject> ModelConfigObject = bNeedNetworks ? CreateModelConfig() : MakeShared<FJsonObject>();
310 Объявляет — TSharedRef<FJsonObject> TrainerConfigObject = bNeedTrainerConfig ? CreateTrainerConfig(FlowMatchingTrainerTrainingSettings) : MakeShared<FJsonObject>();
311 Вызывает FileTrainer.SendConfigs(DataConfigObject, ModelConfigObject, TrainerConfigObject)
314 Если (bNeedNetworks)
316   Вызывает FileTrainer.SendNetwork(DenoiserNetworkId, *Model->GetDenoiserNetworkAsset()->NeuralNetworkData)
317   Вызывает FileTrainer.SendNetwork(EncoderNetworkId, *Model->GetEncoderNetworkAsset()->NeuralNetworkData)
318   Вызывает FileTrainer.SendNetwork(DecoderNetworkId, *Model->GetDecoderNetworkAsset()->NeuralNetworkData)
322 Если (bNeedReplayBuffers)
324   Вызывает FileTrainer.SendReplayBuffer(ReplayBufferId, *ReplayBuffer)
327 Вызывает UE_LOGFMT(LogLearning, Display, "{Name}: Export complete.", ("Name", GetName()))
```

<a id="sym-253337"></a>

## ULearningAgentsFlowMatchingTrainer::CreateSchemaConfig

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsFlowMatchingTrainer.cpp, строка 330 · function

```
TSharedRef<FJsonObject> ULearningAgentsFlowMatchingTrainer::CreateSchemaConfig(const int32 ObservationSchemaId,const int32 ActionSchemaId) const
```

AST · строки 330–363

```
332 Объявляет — TSharedRef<FJsonObject> SchemasObject = MakeShared<FJsonObject>();
334 Объявляет — TArray<TSharedPtr<FJsonValue>> ObservationSchemaObjects;
336 Объявляет — TSharedPtr<FJsonObject> ObservationSchemaObject = MakeShared<FJsonObject>();
337 Вызывает ObservationSchemaObject->SetNumberField(TEXT("Id"), ObservationSchemaId)
338 Вызывает ObservationSchemaObject->SetStringField(TEXT("Name"), "Default")
339 Вызывает ObservationSchemaObject->SetObjectField(TEXT("Schema"), UE::Learning::Trainer::ConvertObservationSchemaToJSON(Interactor->GetObservationSchema()->ObservationSchema, Interactor->GetObservationSchemaElement().SchemaElement))
343 Объявляет — TSharedRef<FJsonValueObject> JsonValue = MakeShared<FJsonValueObject>(ObservationSchemaObject);
344 Вызывает ObservationSchemaObjects.Add(JsonValue)
346 Вызывает SchemasObject->SetArrayField(TEXT("Observations"), ObservationSchemaObjects)
348 Объявляет — TArray<TSharedPtr<FJsonValue>> ActionSchemaObjects;
350 Объявляет — TSharedPtr<FJsonObject> ActionSchemaObject = MakeShared<FJsonObject>();
351 Вызывает ActionSchemaObject->SetNumberField(TEXT("Id"), ActionSchemaId)
352 Вызывает ActionSchemaObject->SetStringField(TEXT("Name"), "Default")
353 Вызывает ActionSchemaObject->SetObjectField(TEXT("Schema"), UE::Learning::Trainer::ConvertActionSchemaToJSON(Interactor->GetActionSchema()->ActionSchema, Interactor->GetActionSchemaElement().SchemaElement))
357 Объявляет — TSharedRef<FJsonValueObject> JsonValue = MakeShared<FJsonValueObject>(ActionSchemaObject);
358 Вызывает ActionSchemaObjects.Add(JsonValue)
360 Вызывает SchemasObject->SetArrayField(TEXT("Actions"), ActionSchemaObjects)
362 Возвращает SchemasObject
```

<a id="sym-253338"></a>

## ULearningAgentsFlowMatchingTrainer::CreateDataConfig

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsFlowMatchingTrainer.cpp, строка 365 · function

```
TSharedRef<FJsonObject> ULearningAgentsFlowMatchingTrainer::CreateDataConfig() const
```

AST · строки 365–381

```
367 Объявляет — TSharedRef<FJsonObject> ConfigObject = MakeShared<FJsonObject>();
369 Объявляет — const int32 ObservationSchemaId = 0;
370 Объявляет — const int32 ActionSchemaId = 0;
373 Объявляет — TArray<TSharedPtr<FJsonValue>> ReplayBufferObjects;
374 Объявляет — TSharedRef<FJsonValueObject> ReplayBufferJsonValue = MakeShared<FJsonValueObject>(ReplayBuffer->AsJsonConfig(ReplayBufferId));
375 Вызывает ReplayBufferObjects.Add(ReplayBufferJsonValue)
376 Вызывает ConfigObject->SetArrayField(TEXT("ReplayBuffers"), ReplayBufferObjects)
378 Вызывает ConfigObject->SetObjectField(TEXT("Schemas"), CreateSchemaConfig(ObservationSchemaId, ActionSchemaId))
380 Возвращает ConfigObject
```

<a id="sym-253339"></a>

## ULearningAgentsFlowMatchingTrainer::CreateModelConfig

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsFlowMatchingTrainer.cpp, строка 383 · function

```
TSharedRef<FJsonObject> ULearningAgentsFlowMatchingTrainer::CreateModelConfig() const
```

AST · строки 383–433

```
385 Объявляет — TSharedRef<FJsonObject> ConfigObject = MakeShared<FJsonObject>();
387 Объявляет — const int32 ObservationSchemaId = 0;
388 Объявляет — const int32 ActionSchemaId = 0;
391 Объявляет — TArray<TSharedPtr<FJsonValue>> NetworkObjects;
395 Объявляет — TSharedPtr<FJsonObject> NetworkObject = MakeShared<FJsonObject>();
396 Вызывает NetworkObject->SetNumberField(TEXT("Id"), DenoiserNetworkId)
397 Вызывает NetworkObject->SetStringField(TEXT("Name"), Model->GetDenoiserNetworkAsset()->GetFName().ToString())
398 Вызывает NetworkObject->SetNumberField(TEXT("MaxByteNum"), Model->GetDenoiserNetworkAsset()->NeuralNetworkData->GetSnapshotByteNum())
400 Объявляет — TSharedRef<FJsonValueObject> JsonValue = MakeShared<FJsonValueObject>(NetworkObject);
401 Вызывает NetworkObjects.Add(JsonValue)
406 Объявляет — TSharedPtr<FJsonObject> NetworkObject = MakeShared<FJsonObject>();
407 Вызывает NetworkObject->SetNumberField(TEXT("Id"), EncoderNetworkId)
408 Вызывает NetworkObject->SetStringField(TEXT("Name"), Model->GetEncoderNetworkAsset()->GetFName().ToString())
409 Вызывает NetworkObject->SetNumberField(TEXT("MaxByteNum"), Model->GetEncoderNetworkAsset()->NeuralNetworkData->GetSnapshotByteNum())
410 Вызывает NetworkObject->SetNumberField(TEXT("InputSchemaId"), ObservationSchemaId)
412 Объявляет — TSharedRef<FJsonValueObject> JsonValue = MakeShared<FJsonValueObject>(NetworkObject);
413 Вызывает NetworkObjects.Add(JsonValue)
418 Объявляет — TSharedPtr<FJsonObject> NetworkObject = MakeShared<FJsonObject>();
419 Вызывает NetworkObject->SetNumberField(TEXT("Id"), DecoderNetworkId)
420 Вызывает NetworkObject->SetStringField(TEXT("Name"), Model->GetDecoderNetworkAsset()->GetFName().ToString())
421 Вызывает NetworkObject->SetNumberField(TEXT("MaxByteNum"), Model->GetDecoderNetworkAsset()->NeuralNetworkData->GetSnapshotByteNum())
422 Вызывает NetworkObject->SetNumberField(TEXT("OutputSchemaId"), ActionSchemaId)
424 Объявляет — TSharedRef<FJsonValueObject> JsonValue = MakeShared<FJsonValueObject>(NetworkObject);
425 Вызывает NetworkObjects.Add(JsonValue)
428 Вызывает ConfigObject->SetArrayField(TEXT("Networks"), NetworkObjects)
430 Вызывает ConfigObject->SetObjectField(TEXT("FlowMatchingSettings"), Model->AsJsonConfig())
432 Возвращает ConfigObject
```

<a id="sym-253340"></a>

## ULearningAgentsFlowMatchingTrainer::CreateTrainerConfig

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsFlowMatchingTrainer.cpp, строка 435 · function

```
TSharedRef<FJsonObject> ULearningAgentsFlowMatchingTrainer::CreateTrainerConfig(const FLearningAgentsFlowMatchingTrainerTrainingSettings & TrainingSettings) const
```

AST · строки 435–452

```
437 Объявляет — TSharedRef<FJsonObject> ConfigObject = MakeShared<FJsonObject>();
439 Вызывает ConfigObject->SetStringField(TEXT("TrainerMethod"), TEXT("FlowMatching"))
440 Вызывает ConfigObject->SetStringField(TEXT("TimeStamp"), *FDateTime::Now().ToFormattedString(TEXT("%Y-%m-%d_%H-%M-%s")))
442 Вызывает ConfigObject->SetObjectField(TEXT("FlowMatchingTrainingSettings"), TrainingSettings.AsJsonConfig())
444 Вызывает ConfigObject->SetBoolField(TEXT("EmbedNormalizationsInWeights"), TrainingSettings.bEmbedNormalizationsInWeights)
446 Вызывает ConfigObject->SetStringField(TEXT("Device"), UE::Learning::Trainer::GetDeviceString(UE::Learning::Agents::GetTrainingDevice(TrainingSettings.Device)))
447 Вызывает ConfigObject->SetBoolField(TEXT("UseTensorBoard"), TrainingSettings.LoggingSettings.bUseTensorboard)
448 Вызывает ConfigObject->SetBoolField(TEXT("UseMLflow"), TrainingSettings.LoggingSettings.bUseMLflow)
449 Вызывает ConfigObject->SetStringField(TEXT("MLflowTrackingUri"), TrainingSettings.LoggingSettings.MLflowTrackingUri)
451 Возвращает ConfigObject
```

<a id="sym-253341"></a>

## ULearningAgentsFlowMatchingTrainer::SendConfigs

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsFlowMatchingTrainer.cpp, строка 454 · function

```
void ULearningAgentsFlowMatchingTrainer::SendConfigs(const TSharedRef<FJsonObject> & DataConfigObject,const TSharedRef<FJsonObject> & ModelConfigObject,const TSharedRef<FJsonObject> & TrainerConfigObject)
```

AST · строки 454–466

```
456 Объявляет — UE::Learning::ETrainerResponse Response = UE::Learning::ETrainerResponse::Success;
457 Записывает в Response значение Trainer->SendConfigs(DataConfigObject, ModelConfigObject, TrainerConfigObject)
459 Если (Response != UE::Learning::ETrainerResponse::Success)
461   Вызывает UE_LOGFMT(LogLearning, Error, "{Name}: Error sending config to trainer: {Response}. Check log for additional errors.", ("Name", GetName()), ("Response", UE::Learning::Trainer::GetResponseString(Response)))
462   Записывает в bHasTrainingFailed значение true
463   Вызывает Trainer->Terminate()
464   Завершает вызов без значения
```

<a id="sym-253342"></a>

## ULearningAgentsFlowMatchingTrainer::DoneTraining

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsFlowMatchingTrainer.cpp, строка 468 · function

```
void ULearningAgentsFlowMatchingTrainer::DoneTraining()
```

AST · строки 468–488

```
470 Если (!IsSetup())
472   Вызывает UE_LOGFMT(LogLearning, Error, "{Name}: Setup not complete.", ("Name", GetName()))
473   Завершает вызов без значения
476 Если (IsTraining())
478   Если (Trainer)
481     Вызывает Trainer->Wait()
484     Вызывает Trainer->Terminate()
486   Записывает в bIsTraining значение false
```

<a id="sym-253343"></a>

## ULearningAgentsFlowMatchingTrainer::EndTraining

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsFlowMatchingTrainer.cpp, строка 490 · function

```
void ULearningAgentsFlowMatchingTrainer::EndTraining()
```

AST · строки 490–507

```
492 Если (!IsSetup())
494   Вызывает UE_LOGFMT(LogLearning, Error, "{Name}: Setup not complete.", ("Name", GetName()))
495   Завершает вызов без значения
498 Если (IsTraining())
500   Вызывает UE_LOGFMT(LogLearning, Display, "{Name}: Stopping training...", ("Name", GetName()))
501   Если (Trainer)
503     Вызывает Trainer->SendStop()
505   Вызывает DoneTraining()
```

<a id="sym-253344"></a>

## ULearningAgentsFlowMatchingTrainer::IterateTraining

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsFlowMatchingTrainer.cpp, строка 509 · function

```
void ULearningAgentsFlowMatchingTrainer::IterateTraining()
```

AST · строки 509–565

```
511 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ULearningAgentsFlowMatchingTrainer::IterateTraining)
513 Если (!IsSetup())
515   Вызывает UE_LOGFMT(LogLearning, Error, "{Name}: Setup not complete.", ("Name", GetName()))
516   Завершает вызов без значения
519 Если (!IsTraining())
521   Вызывает UE_LOGFMT(LogLearning, Error, "{Name}: Training not running.", ("Name", GetName()))
522   Завершает вызов без значения
525 Если (Trainer->HasNetworkOrCompleted())
527   Вызывает UE_LOGFMT(LogLearning, Display, "Receiving trained networks...")
529   Объявляет — UE::Learning::ETrainerResponse Response = Trainer->ReceiveNetwork(DenoiserNetworkId, *Model->GetDenoiserNetworkAsset()->NeuralNetworkData);
530   Если (Response == UE::Learning::ETrainerResponse::Completed)
532     Вызывает UE_LOGFMT(LogLearning, Display, "{Name}: Trainer completed training.", ("Name", GetName()))
533     Вызывает DoneTraining()
534     Завершает вызов без значения
536   Иначе
536     Если (Response != UE::Learning::ETrainerResponse::Success)
538       Вызывает UE_LOGFMT(LogLearning, Error, "{Name}: Error receiving Denoiser from trainer: {Response}. Check log for additional errors.", ("Name", GetName()), ("Response", UE::Learning::Trainer::GetResponseString(Response)))
539       Записывает в bHasTrainingFailed значение true
540       Вызывает EndTraining()
541       Завершает вызов без значения
543   Вызывает Model->GetDenoiserNetworkAsset()->ForceMarkDirty()
545   Записывает в Response значение Trainer->ReceiveNetwork(EncoderNetworkId, *Model->GetEncoderNetworkAsset()->NeuralNetworkData)
546   Если (Response != UE::Learning::ETrainerResponse::Success)
548     Вызывает UE_LOGFMT(LogLearning, Error, "{Name}: Error receiving encoder from trainer: {Response}. Check log for additional errors.", ("Name", GetName()), ("Response", UE::Learning::Trainer::GetResponseString(Response)))
549     Записывает в bHasTrainingFailed значение true
550     Вызывает EndTraining()
551     Завершает вызов без значения
553   Вызывает Model->GetEncoderNetworkAsset()->ForceMarkDirty()
555   Записывает в Response значение Trainer->ReceiveNetwork(DecoderNetworkId, *Model->GetDecoderNetworkAsset()->NeuralNetworkData)
556   Если (Response != UE::Learning::ETrainerResponse::Success)
558     Вызывает UE_LOGFMT(LogLearning, Error, "{Name}: Error receiving Decoder from trainer: {Response}. Check log for additional errors.", ("Name", GetName()), ("Response", UE::Learning::Trainer::GetResponseString(Response)))
559     Записывает в bHasTrainingFailed значение true
560     Вызывает EndTraining()
561     Завершает вызов без значения
563   Вызывает Model->GetDecoderNetworkAsset()->ForceMarkDirty()
```

<a id="sym-253345"></a>

## ULearningAgentsFlowMatchingTrainer::RunTraining

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsFlowMatchingTrainer.cpp, строка 567 · function

```
void ULearningAgentsFlowMatchingTrainer::RunTraining(const ULearningAgentsRecording * Recording,const FLearningAgentsFlowMatchingTrainerSettings & FlowMatchingTrainerSettings,const FLearningAgentsFlowMatchingTrainerTrainingSettings & FlowMatchingTrainerTrainingSettings,const FLearningAgentsTrainerProcessSettings & FlowMatchingTrainerPathSettings)
```

AST · строки 567–608

```
573 Если (!IsSetup())
575   Вызывает UE_LOGFMT(LogLearning, Error, "{Name}: Setup not complete.", ("Name", GetName()))
576   Завершает вызов без значения
579 Если (bHasTrainingFailed)
581   Вызывает UE_LOGFMT(LogLearning, Error, "{Name}: Training has failed. Check log for errors.", ("Name", GetName()))
583   Ветка препроцессора — #if !WITH_EDITOR
584     Вызывает FGenericPlatformMisc::RequestExitWithStatus(false, 99)
587   Завершает вызов без значения
591 Если (!IsTraining())
593   Вызывает BeginTraining( Recording, FlowMatchingTrainerSettings, FlowMatchingTrainerTrainingSettings, FlowMatchingTrainerPathSettings)
599   Если (!IsTraining())
602     Завершает вызов без значения
607 Вызывает IterateTraining()
```

<a id="sym-253346"></a>

## ULearningAgentsFlowMatchingTrainer::IsTraining

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsFlowMatchingTrainer.cpp, строка 610 · function

```
bool ULearningAgentsFlowMatchingTrainer::IsTraining() const
```

AST · строки 610–613

```
612 Возвращает bIsTraining
```

<a id="sym-253347"></a>

## ULearningAgentsFlowMatchingTrainer::HasTrainingFailed

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsFlowMatchingTrainer.cpp, строка 615 · function

```
bool ULearningAgentsFlowMatchingTrainer::HasTrainingFailed() const
```

AST · строки 615–618

```
617 Возвращает bHasTrainingFailed
```

<a id="sym-253348"></a>

## ALearningAgentsGymBase::ALearningAgentsGymBase

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsGym.cpp, строка 12 · function

```
ALearningAgentsGymBase::ALearningAgentsGymBase()
```

AST · строки 12–16

```
14 Записывает в PrimaryActorTick.bCanEverTick значение false
15 Записывает в PrimaryActorTick.bStartWithTickEnabled значение false
```

<a id="sym-253349"></a>

## ALearningAgentsGymBase::Initialize

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsGym.cpp, строка 18 · function

```
void ALearningAgentsGymBase::Initialize()
```

AST · строки 18–32

```
20 Если (!RandomStream.IsValid())
22   Записывает в RandomStream значение MakeShareable(new FRandomStream)
23   Вызывает RandomStream->Initialize(RandomSeed)
25 Вызывает PopulateLearningComponents()
26 Перебор — for (TScriptInterface<ILearningAgentsLearningComponentInterface>& LearningComponent : LearningComponents)
28   Вызывает LearningComponent->InitializeLearningComponent()
31 Вызывает OnGymInitialized.Broadcast()
```

<a id="sym-253350"></a>

## ALearningAgentsGymBase::Reset

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsGym.cpp, строка 34 · function

```
void ALearningAgentsGymBase::Reset()
```

AST · строки 34–44

```
36 Вызывает OnBeginGymReset.Broadcast()
38 Перебор — for (TScriptInterface<ILearningAgentsLearningComponentInterface>& LearningComponent : LearningComponents)
40   Вызывает LearningComponent->ResetLearningComponent()
43 Вызывает OnPostGymReset.Broadcast()
```

<a id="sym-253351"></a>

## ALearningAgentsGymBase::GetRandomStream

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsGym.cpp, строка 46 · function

```
void ALearningAgentsGymBase::GetRandomStream(FRandomStream & OutRandomStream) const
```

AST · строки 46–49

```
48 Записывает в OutRandomStream значение *RandomStream
```

<a id="sym-253352"></a>

## ALearningAgentsGymBase::GetRandomStream

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsGym.cpp, строка 51 · function

```
TSharedPtr<FRandomStream> ALearningAgentsGymBase::GetRandomStream() const
```

AST · строки 51–54

```
53 Возвращает RandomStream
```

<a id="sym-253353"></a>

## ALearningAgentsGymBase::SetRandomStream

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsGym.cpp, строка 56 · function

```
void ALearningAgentsGymBase::SetRandomStream(const TSharedPtr<FRandomStream> & InRandomStream)
```

Выполняет присваивание RandomStream из InRandomStream. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 56–59

```
58 Записывает в RandomStream значение InRandomStream
```

<a id="sym-253354"></a>

## ALearningAgentsGymBase::IsMemberOfGym

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsGym.cpp, строка 61 · function

```
bool ALearningAgentsGymBase::IsMemberOfGym(TObjectPtr<AActor> Actor) const
```

AST · строки 61–68

```
63 Если (Actor and Actor->Implements<ULearningAgentsEntityInterface>())
65   Возвращает ILearningAgentsEntityInterface::Execute_GetGym(Actor) == this
67 Возвращает false
```

<a id="sym-253355"></a>

## ALearningAgentsGymBase::PopulateLearningComponents

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsGym.cpp, строка 70 · function

```
void ALearningAgentsGymBase::PopulateLearningComponents()
```

AST · строки 70–83

```
72 Объявляет — TArray<TObjectPtr<UActorComponent>> AllComponents;
73 Вызывает this->GetComponents(AllComponents)
75 Перебор — for (TObjectPtr<UActorComponent> Component : AllComponents)
77   Если (Component && Component->Implements<ULearningAgentsLearningComponentInterface>())
79     Объявляет — TScriptInterface<ILearningAgentsLearningComponentInterface> LearningComponentInterface = TScriptInterface<ILearningAgentsLearningComponentInterface>(Component);
80     Вызывает LearningComponents.Add(LearningComponentInterface)
```

<a id="sym-253356"></a>

## ALearningAgentsGymSimple::ALearningAgentsGymSimple

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsGymSimple.cpp, строка 15 · function

```
ALearningAgentsGymSimple::ALearningAgentsGymSimple()
```

AST · строки 15–20

```
17 Записывает в RootComponent значение CreateDefaultSubobject<USceneComponent>(TEXT("RootComponent"))
18 Записывает в SimpleGymFloor значение CreateDefaultSubobject<UStaticMeshComponent>(TEXT("SimpleGymFloor"))
19 Вызывает SimpleGymFloor->SetupAttachment(RootComponent)
```

<a id="sym-253357"></a>

## ALearningAgentsGymSimple::GetGymExtents

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsGymSimple.cpp, строка 22 · function

```
void ALearningAgentsGymSimple::GetGymExtents(FVector & OutMinBounds,FVector & OutMaxBounds) const
```

AST · строки 22–27

```
24 Вызывает SimpleGymFloor->GetLocalBounds(OutMinBounds, OutMaxBounds)
25 Обновляет OutMinBounds операцией *= с SimpleGymFloor->GetComponentScale()
26 Обновляет OutMaxBounds операцией *= с SimpleGymFloor->GetComponentScale()
```

<a id="sym-253358"></a>

## ALearningAgentsGymSimple::GenerateRandomRotationInGym

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsGymSimple.cpp, строка 29 · function

```
FRotator ALearningAgentsGymSimple::GenerateRandomRotationInGym() const
```

AST · строки 29–34

```
31 Вызывает check(RandomStream)
33 Возвращает FRotator(0.0f, RandomStream->FRandRange(0.0f, 360.0f), 0.0f)
```

<a id="sym-253359"></a>

## ALearningAgentsGymSimple::GenerateRandomLocationInGym

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsGymSimple.cpp, строка 36 · function

```
FVector ALearningAgentsGymSimple::GenerateRandomLocationInGym() const
```

AST · строки 36–45

```
38 Объявляет — FVector MinBounds, MaxBounds;
39 Вызывает GetGymExtents(MinBounds, MaxBounds)
42 Объявляет — FVector RandomPoint = GetActorLocation() + RandomStream->VRand() * RandomStream->FRandRange(0.0f, FMath::Min(MaxBounds.X, MaxBounds.Y));
43 Записывает в RandomPoint.Z значение GetActorLocation().Z
44 Возвращает ProjectPointToGym(RandomPoint)
```

<a id="sym-253360"></a>

## ALearningAgentsGymSimple::ProjectPointToGym

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsGymSimple.cpp, строка 47 · function

```
FVector ALearningAgentsGymSimple::ProjectPointToGym(const FVector & InLocation) const
```

AST · строки 47–68

```
49 Объявляет — FVector MinBounds, MaxBounds;
50 Вызывает GetGymExtents(MinBounds, MaxBounds)
51 Обновляет MaxBounds.Z операцией += с 100.0f
53 Объявляет — TObjectPtr<UWorld> World = GetWorld();
55 Вызывает check(World)
56 Объявляет — TObjectPtr<UNavigationSystemV1> NavigationSystem = FNavigationSystem::GetCurrent<UNavigationSystemV1>(World);
58 Если (NavigationSystem)
60   Объявляет — FNavLocation NavLocation;
61   Вызывает NavigationSystem->ProjectPointToNavigation(InLocation, NavLocation, MaxBounds)
62   Возвращает NavLocation.Location
64 Иначе
66   Возвращает InLocation
```

<a id="sym-253361"></a>

## ALearningAgentsGymsManager::ALearningAgentsGymsManager

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsGymsManager.cpp, строка 16 · function

```
ALearningAgentsGymsManager::ALearningAgentsGymsManager()
```

AST · строки 16–20

```
18 Записывает в PrimaryActorTick.bCanEverTick значение false
19 Записывает в PrimaryActorTick.bStartWithTickEnabled значение false
```

<a id="sym-253362"></a>

## ALearningAgentsGymsManager::SpawnGyms

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsGymsManager.cpp, строка 22 · function

```
void ALearningAgentsGymsManager::SpawnGyms()
```

AST · строки 22–108

```
24 Вызывает InitializeRandomStream()
26 Объявляет — FVector TemplateSpawnLocation = GetActorLocation();
28 Перебор — for (FSpawnGymInfo& GymTemplate : GymTemplates)
30   Объявляет — FString SpawnCountInput;
31   Если (FParse::Value(FCommandLine::Get(), TEXT("GymsCountOverride"), SpawnCountInput))
33     Если (SpawnCountInput.StartsWith(TEXT("=")))
35       Записывает в SpawnCountInput значение SpawnCountInput.RightChop(1)
37     Объявляет — int32 SpawnCountOverride = FCString::Atoi(*SpawnCountInput);
38     Если (SpawnCountOverride > 0)
40       Записывает в GymTemplate.SpawnCount значение SpawnCountOverride
41       Вызывает UE_LOGF(LogLearning, Log, "Commandline flag -GymsCountOverride is active! Generating %d Gyms for the template %ls.", GymTemplate.GetCount(), *GymTemplate.GymClass->GetName())
43     Иначе
45       Вызывает UE_LOGF(LogLearning, Log, "Commandline flag -GymsCountOverride was passed an invalid input. Generating %d Gyms for the template %ls.", GymTemplate.GetCount(), *GymTemplate.GymClass->GetName())
49   Объявляет — FActorSpawnParameters SpawnParameters;
50   Записывает в SpawnParameters.Owner значение this
52   Объявляет — int32 CurrentSpawnCount = 0;
53   Объявляет — int32 GridSize = FMath::CeilToInt32(FMath::Sqrt(static_cast<float>(GymTemplate.GetCount())));
54   Объявляет — bool bFirstGym = true;
56   Объявляет — FVector MinBounds = FVector::ZeroVector;
57   Объявляет — FVector MaxBounds = FVector::ZeroVector;
58   Объявляет — FName GymTag;
60   Цикл — for (int32 Row = 0; Row < GridSize; ++Row)
62     Цикл — for (int32 Col = 0; Col < GridSize; ++Col)
64       Если (CurrentSpawnCount >= GymTemplate.GetCount())
66         Выходит из ближайшего цикла или switch — break;
69       Объявляет — TObjectPtr<ALearningAgentsGymBase> Gym;
71       Если (bFirstGym)
73         Записывает в bFirstGym значение false
74         Записывает в Gym значение GetWorld()->SpawnActor<ALearningAgentsGymBase>(GymTemplate.GymClass, TemplateSpawnLocation, FRotator::ZeroRotator, SpawnParameters)
75         Вызывает Gym->GetGymExtents(MinBounds, MaxBounds)
77       Иначе
79         Объявляет — FVector SpawnLocation = FVector( Row * (GymsSpacing + (MaxBounds.X - MinBounds.X)) + TemplateSpawnLocation.X, Col * (GymsSpacing + (MaxBounds.Y - MinBounds.Y)) + TemplateSpawnLocation.Y, TemplateSpawnLocation.Z);
83         Записывает в Gym значение GetWorld()->SpawnActor<ALearningAgentsGymBase>(GymTemplate.GymClass, SpawnLocation, FRotator::ZeroRotator, SpawnParameters)
86       Вызывает SpawnedGyms.Add(Gym)
88       Вызывает check(RandomStream.IsValid())
89       Вызывает Gym->SetRandomStream(RandomStream)
91       Операция — CurrentSpawnCount++
94   Если (GridSize > 0)
96     Обновляет TemplateSpawnLocation.X операцией += с (GymsSpacing + (MaxBounds.X - MinBounds.X)) * FMath::CeilToInt(static_cast<float>(GymTemplate.GetCount()) / GridSize)
100 Если (TObjectPtr<UNavigationSystemV1> NavigationSystem = FNavigationSystem::GetCurrent<UNavigationSystemV1>(GetWorld()))
102   Вызывает NavigationSystem->Build()
104 Иначе
106   Вызывает UE_LOGF(LogLearning, Log, "Unable to build navigation system due to invalid navigation system reference!")
```

<a id="sym-253363"></a>

## ALearningAgentsGymsManager::GetGymsCount

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsGymsManager.cpp, строка 110 · function

```
int32 ALearningAgentsGymsManager::GetGymsCount() const
```

AST · строки 110–132

```
112 Объявляет — FString InputString;
113 Если (FParse::Value(FCommandLine::Get(), TEXT("GymsCountOverride"), InputString))
115   Если (InputString.StartsWith(TEXT("=")))
117     Записывает в InputString значение InputString.RightChop(1)
119   Объявляет — int32 SpawnCountOverride = FCString::Atoi(*InputString);
120   Если (SpawnCountOverride > 0)
122     Возвращает SpawnCountOverride * GymTemplates.Num()
126 Объявляет — int32 Count = 0;
127 Перебор — for (const FSpawnGymInfo& GymTemplate : GymTemplates)
129   Обновляет Count операцией += с GymTemplate.GetCount()
131 Возвращает Count
```

<a id="sym-253364"></a>

## ALearningAgentsGymsManager::InitializeRandomStream

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsGymsManager.cpp, строка 134 · function

```
void ALearningAgentsGymsManager::InitializeRandomStream()
```

AST · строки 134–154

```
136 Объявляет — FString RandomSeedInput;
137 Если (FParse::Value(FCommandLine::Get(), TEXT("GymsManagerRandomSeed"), RandomSeedInput))
139   Если (RandomSeedInput.StartsWith(TEXT("=")))
141     Записывает в RandomSeedInput значение RandomSeedInput.RightChop(1)
142     Вызывает UE_LOGF(LogLearning, Log, "Removed leading '=' from RandomSeedInput: %ls", *RandomSeedInput)
144   Записывает в RandomSeed значение FCString::Atoi(*RandomSeedInput)
146 Если (FParse::Param(FCommandLine::Get(), TEXT("GymsManagerRandomizeNoSeed")))
148   Записывает в RandomSeed значение FDateTime::Now().GetTicks()
149   Вызывает UE_LOGF(LogLearning, Log, "Commandline flag -GymsManagerRandomizeNoSeed is active! Using randomly generated seed from timestamp: %d.", RandomSeed)
151 Записывает в RandomStream значение MakeShareable(new FRandomStream)
152 Вызывает RandomStream->Initialize(RandomSeed)
153 Вызывает UE_LOGF(LogLearning, Log, "GymsManager initialized with seed %d!", RandomSeed)
```

<a id="sym-253365"></a>

## ALearningAgentsGymsManager::Start

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsGymsManager.cpp, строка 156 · function

```
void ALearningAgentsGymsManager::Start()
```

AST · строки 156–163

```
158 Вызывает SpawnGyms()
159 Перебор — for (TObjectPtr<ALearningAgentsGymBase>& SpawnedGym : SpawnedGyms)
161   Вызывает SpawnedGym->Initialize()
```

<a id="sym-253366"></a>

## FLearningAgentsImitationTrainerTrainingSettings::AsJsonConfig

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsImitationTrainer.cpp, строка 23 · function

```
TSharedRef<FJsonObject> FLearningAgentsImitationTrainerTrainingSettings::AsJsonConfig() const
```

AST · строки 23–47

```
25 Объявляет — TSharedRef<FJsonObject> ConfigObject = MakeShared<FJsonObject>();
27 Вызывает ConfigObject->SetNumberField(TEXT("IterationNum"), Hyperparameters.NumberOfIterations)
28 Вызывает ConfigObject->SetNumberField(TEXT("LearningRate"), Hyperparameters.LearningRate)
29 Вызывает ConfigObject->SetNumberField(TEXT("LearningRateDecay"), Hyperparameters.LearningRateDecay)
30 Вызывает ConfigObject->SetNumberField(TEXT("LearningRateDecayStepSize"), Hyperparameters.LearningRateDecayStepSize)
31 Вызывает ConfigObject->SetNumberField(TEXT("WeightDecay"), Hyperparameters.WeightDecay)
32 Вызывает ConfigObject->SetNumberField(TEXT("BatchSize"), Hyperparameters.BatchSize)
33 Вызывает ConfigObject->SetNumberField(TEXT("Window"), Hyperparameters.Window)
34 Вызывает ConfigObject->SetNumberField(TEXT("ActionRegularizationWeight"), Hyperparameters.ActionRegularizationWeight)
35 Вызывает ConfigObject->SetNumberField(TEXT("ActionEntropyWeight"), Hyperparameters.ActionEntropyWeight)
36 Вызывает ConfigObject->SetNumberField(TEXT("ObservationNoiseScale"), Hyperparameters.ObservationNoiseScale)
37 Вызывает ConfigObject->SetNumberField(TEXT("Seed"), Hyperparameters.RandomSeed)
38 Вызывает ConfigObject->SetBoolField(TEXT("SaveSnapshots"), LoggingSettings.bSaveSnapshots)
39 Вызывает ConfigObject->SetNumberField(TEXT("IterationsPerSnapshot"), LoggingSettings.IterationsPerSnapshot)
41 Вызывает ConfigObject->SetBoolField(TEXT("RunEvaluation"), bRunEvaluation)
42 Вызывает ConfigObject->SetNumberField(TEXT("TrainEvalDatasetSplit"), TrainEvalDatasetSplit)
43 Вызывает ConfigObject->SetNumberField(TEXT("EvaluationFrequency"), EvaluationFrequency)
44 Вызывает ConfigObject->SetNumberField(TEXT("BatchCountPerEvaluation"), BatchCountPerEvaluation)
46 Возвращает ConfigObject
```

<a id="sym-253367"></a>

## ULearningAgentsImitationTrainer::ULearningAgentsImitationTrainer

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsImitationTrainer.cpp, строка 49 · function

```
ULearningAgentsImitationTrainer::ULearningAgentsImitationTrainer()
```

AST · строки 49–49

```
49 Инициализирует — : Super(FObjectInitializer::Get())
49 Пустое тело функции.
```

<a id="sym-253368"></a>

## ULearningAgentsImitationTrainer::ULearningAgentsImitationTrainer

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsImitationTrainer.cpp, строка 50 · function

```
ULearningAgentsImitationTrainer::ULearningAgentsImitationTrainer(FVTableHelper & Helper)
```

AST · строки 50–50

```
50 Инициализирует — : Super(Helper)
50 Пустое тело функции.
```

<a id="sym-253369"></a>

## ULearningAgentsImitationTrainer::~ULearningAgentsImitationTrainer

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsImitationTrainer.cpp, строка 51 · prototype

```
ULearningAgentsImitationTrainer::~ULearningAgentsImitationTrainer()
```

Явное объявление · строки 51–51

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-253370"></a>

## ULearningAgentsImitationTrainer::BeginDestroy

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsImitationTrainer.cpp, строка 53 · function

```
void ULearningAgentsImitationTrainer::BeginDestroy()
```

AST · строки 53–61

```
55 Если (IsTraining())
57   Вызывает EndTraining()
60 Вызывает Super::BeginDestroy()
```

<a id="sym-253371"></a>

## ULearningAgentsImitationTrainer::MakeImitationTrainer

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsImitationTrainer.cpp, строка 63 · function

```
ULearningAgentsImitationTrainer * ULearningAgentsImitationTrainer::MakeImitationTrainer(ULearningAgentsManager * & InManager,ULearningAgentsInteractor * & InInteractor,ULearningAgentsPolicy * & InPolicy,const FLearningAgentsCommunicator & Communicator,TSubclassOf<ULearningAgentsImitationTrainer> Class,const FName Name)
```

AST · строки 63–91

```
71 Если (!InManager)
73   Вызывает UE_LOGF(LogLearning, Error, "MakeImitationTrainer: InManager is nullptr.")
74   Возвращает nullptr
77 Если (!Class)
79   Вызывает UE_LOGF(LogLearning, Error, "MakeImitationTrainer: Class is nullptr.")
80   Возвращает nullptr
83 Объявляет — const FName UniqueName = MakeUniqueObjectName(InManager, Class, Name, EUniqueObjectNameOptions::GloballyUnique);
85 Объявляет — ULearningAgentsImitationTrainer* ImitationTrainer = NewObject<ULearningAgentsImitationTrainer>(InManager, Class, UniqueName);
86 Если (!ImitationTrainer)
86   Возвращает nullptr
88 Вызывает ImitationTrainer->SetupImitationTrainer(InManager, InInteractor, InPolicy, Communicator)
90 Возвращает ImitationTrainer->IsSetup() ? ImitationTrainer : nullptr
```

<a id="sym-253372"></a>

## ULearningAgentsImitationTrainer::SetupImitationTrainer

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsImitationTrainer.cpp, строка 93 · function

```
void ULearningAgentsImitationTrainer::SetupImitationTrainer(ULearningAgentsManager * InManager,ULearningAgentsInteractor * InInteractor,ULearningAgentsPolicy * InPolicy,const FLearningAgentsCommunicator & Communicator)
```

AST · строки 93–149

```
99 Если (IsSetup())
101   Вызывает UE_LOGF(LogLearning, Error, "%ls: Setup already performed!", *GetName())
102   Завершает вызов без значения
105 Если (!InManager)
107   Вызывает UE_LOGF(LogLearning, Error, "%ls: InManager is nullptr.", *GetName())
108   Завершает вызов без значения
111 Если (!InInteractor)
113   Вызывает UE_LOGF(LogLearning, Error, "%ls: InInteractor is nullptr.", *GetName())
114   Завершает вызов без значения
117 Если (!InInteractor->IsSetup())
119   Вызывает UE_LOGF(LogLearning, Error, "%ls: %ls's Setup must be run before it can be used.", *GetName(), *InInteractor->GetName())
120   Завершает вызов без значения
123 Если (!InPolicy)
125   Вызывает UE_LOGF(LogLearning, Error, "%ls: InPolicy is nullptr.", *GetName())
126   Завершает вызов без значения
129 Если (!InPolicy->IsSetup())
131   Вызывает UE_LOGF(LogLearning, Error, "%ls: %ls's Setup must be run before it can be used.", *GetName(), *InPolicy->GetName())
132   Завершает вызов без значения
135 Если (!Communicator.Trainer)
137   Вызывает UE_LOGF(LogLearning, Error, "%ls: Communicator's Trainer is nullptr.", *GetName())
138   Завершает вызов без значения
141 Записывает в Manager значение InManager
142 Записывает в Interactor значение InInteractor
143 Записывает в Policy значение InPolicy
144 Записывает в Trainer значение Communicator.Trainer
146 Записывает в bIsSetup значение true
148 Вызывает Manager->AddListener(this)
```

<a id="sym-253373"></a>

## ULearningAgentsImitationTrainer::BeginTraining

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsImitationTrainer.cpp, строка 151 · function

```
void ULearningAgentsImitationTrainer::BeginTraining(const ULearningAgentsRecording * Recording,const FLearningAgentsImitationTrainerSettings & ImitationTrainerSettings,const FLearningAgentsImitationTrainerTrainingSettings & ImitationTrainerTrainingSettings,const FLearningAgentsTrainerProcessSettings & ImitationTrainerPathSettings)
```

AST · строки 151–249

```
157 Если (!IsSetup())
159   Вызывает UE_LOGF(LogLearning, Error, "%ls: Setup not complete.", *GetName())
160   Завершает вызов без значения
163 Если (IsTraining())
165   Вызывает UE_LOGF(LogLearning, Error, "%ls: Cannot begin training as we are already training!", *GetName())
166   Завершает вызов без значения
169 Если (!Recording)
171   Вызывает UE_LOGF(LogLearning, Error, "%ls: Recording is nullptr.", *GetName())
172   Завершает вызов без значения
175 Если (Recording->Records.IsEmpty())
177   Вызывает UE_LOGF(LogLearning, Error, "%ls: Recording is empty!", *GetName())
178   Завершает вызов без значения
182 Записывает в ReplayBuffer значение Recording->BuildReplayBuffer( Interactor, ImitationTrainerSettings.RecordingFilterTag, ImitationTrainerTrainingSettings.ValidationSettings.bCheckObservationSchemaCompatibility, ImitationTrainerTrainingSettings.ValidationSettings.bCheckActionSchemaCompatibility)
188 Если (!ReplayBuffer)
190   Вызывает UE_LOGF(LogLearning, Warning, "%ls: Recording contains no valid training data.", *GetName())
191   Завершает вызов без значения
195 Записывает в PolicyNetworkId значение Trainer->AddNetwork(*Policy->GetPolicyNetworkAsset()->NeuralNetworkData)
196 Записывает в EncoderNetworkId значение Trainer->AddNetwork(*Policy->GetEncoderNetworkAsset()->NeuralNetworkData)
197 Записывает в DecoderNetworkId значение Trainer->AddNetwork(*Policy->GetDecoderNetworkAsset()->NeuralNetworkData)
198 Записывает в ReplayBufferId значение Trainer->AddReplayBuffer(*ReplayBuffer)
200 Объявляет — TSharedRef<FJsonObject> DataConfigObject = CreateDataConfig();
201 Объявляет — TSharedRef<FJsonObject> ModelConfigObject = CreateModelConfig();
202 Объявляет — TSharedRef<FJsonObject> TrainerConfigObject = CreateTrainerConfig(ImitationTrainerTrainingSettings);
204 Вызывает UE_LOGF(LogLearning, Display, "%ls: Sending configs...", *GetName())
205 Вызывает SendConfigs(DataConfigObject, ModelConfigObject, TrainerConfigObject)
207 Вызывает UE_LOGF(LogLearning, Display, "%ls: Imitation Training Started", *GetName())
208 Объявляет — UE::Learning::ETrainerResponse Response = UE::Learning::ETrainerResponse::Success;
210 Вызывает UE_LOGF(LogLearning, Display, "%ls: Sending / Receiving initial policy...", *GetName())
211 Записывает в Response значение Trainer->SendNetwork(PolicyNetworkId, *Policy->GetPolicyNetworkAsset()->NeuralNetworkData)
212 Если (Response != UE::Learning::ETrainerResponse::Success)
214   Вызывает UE_LOGF(LogLearning, Error, "%ls: Error sending policy to trainer: %ls. Check log for additional errors.", *GetName(), UE::Learning::Trainer::GetResponseString(Response))
215   Записывает в bHasTrainingFailed значение true
216   Вызывает Trainer->Terminate()
217   Завершает вызов без значения
220 Записывает в Response значение Trainer->SendNetwork(EncoderNetworkId, *Policy->GetEncoderNetworkAsset()->NeuralNetworkData)
221 Если (Response != UE::Learning::ETrainerResponse::Success)
223   Вызывает UE_LOGF(LogLearning, Error, "%ls: Error sending encoder to trainer: %ls. Check log for additional errors.", *GetName(), UE::Learning::Trainer::GetResponseString(Response))
224   Записывает в bHasTrainingFailed значение true
225   Вызывает Trainer->Terminate()
226   Завершает вызов без значения
229 Записывает в Response значение Trainer->SendNetwork(DecoderNetworkId, *Policy->GetDecoderNetworkAsset()->NeuralNetworkData)
230 Если (Response != UE::Learning::ETrainerResponse::Success)
232   Вызывает UE_LOGF(LogLearning, Error, "%ls: Error sending decoder to trainer: %ls. Check log for additional errors.", *GetName(), UE::Learning::Trainer::GetResponseString(Response))
233   Записывает в bHasTrainingFailed значение true
234   Вызывает Trainer->Terminate()
235   Завершает вызов без значения
238 Вызывает UE_LOGF(LogLearning, Display, "%ls: Sending Experience...", *GetName())
239 Записывает в Response значение Trainer->SendReplayBuffer(ReplayBufferId, *ReplayBuffer)
240 Если (Response != UE::Learning::ETrainerResponse::Success)
242   Вызывает UE_LOGF(LogLearning, Error, "%ls: Error sending experience to trainer: %ls. Check log for additional errors.", *GetName(), UE::Learning::Trainer::GetResponseString(Response))
243   Записывает в bHasTrainingFailed значение true
244   Вызывает Trainer->Terminate()
245   Завершает вызов без значения
248 Записывает в bIsTraining значение true
```

<a id="sym-253374"></a>

## ULearningAgentsImitationTrainer::ExportToFile

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsImitationTrainer.cpp, строка 251 · function

```
void ULearningAgentsImitationTrainer::ExportToFile(UE::Learning::FFileTrainer & FileTrainer,const ULearningAgentsRecording * Recording,const FLearningAgentsImitationTrainerSettings & ImitationTrainerSettings,const FLearningAgentsImitationTrainerTrainingSettings & ImitationTrainerTrainingSettings,UE::Learning::ETrainerExportFlags ExportFlags)
```

AST · строки 251–335

```
258 Объявляет — using namespace UE::Learning;
260 Если (!IsSetup())
262   Вызывает UE_LOGF(LogLearning, Error, "%ls: Setup not complete.", *GetName())
263   Завершает вызов без значения
266 Если (IsTraining())
268   Вызывает UE_LOGF(LogLearning, Error, "%ls: Cannot export while training is active.", *GetName())
269   Завершает вызов без значения
272 Объявляет — const bool bNeedReplayBuffers = EnumHasAnyFlags(ExportFlags, ETrainerExportFlags::ReplayBuffers);
273 Объявляет — const bool bNeedNetworks = EnumHasAnyFlags(ExportFlags, ETrainerExportFlags::Networks);
274 Объявляет — const bool bNeedTrainerConfig = EnumHasAnyFlags(ExportFlags, ETrainerExportFlags::TrainerConfig);
277 Если (bNeedNetworks)
279   Записывает в PolicyNetworkId значение FileTrainer.AddNetwork(*Policy->GetPolicyNetworkAsset()->NeuralNetworkData)
280   Записывает в EncoderNetworkId значение FileTrainer.AddNetwork(*Policy->GetEncoderNetworkAsset()->NeuralNetworkData)
281   Записывает в DecoderNetworkId значение FileTrainer.AddNetwork(*Policy->GetDecoderNetworkAsset()->NeuralNetworkData)
285 Если (bNeedReplayBuffers)
287   Если (!Recording)
289     Вызывает UE_LOGF(LogLearning, Error, "%ls: Recording is nullptr.", *GetName())
290     Завершает вызов без значения
293   Если (Recording->Records.IsEmpty())
295     Вызывает UE_LOGF(LogLearning, Error, "%ls: Recording is empty!", *GetName())
296     Завершает вызов без значения
299   Записывает в ReplayBuffer значение Recording->BuildReplayBuffer( Interactor, ImitationTrainerSettings.RecordingFilterTag, ImitationTrainerTrainingSettings.ValidationSettings.bCheckObservationSchemaCompatibility, ImitationTrainerTrainingSettings.ValidationSettings.bCheckActionSchemaCompatibility)
305   Если (!ReplayBuffer)
307     Вызывает UE_LOGF(LogLearning, Warning, "%ls: Recording contains no valid training data.", *GetName())
308     Завершает вызов без значения
311   Записывает в ReplayBufferId значение FileTrainer.AddReplayBuffer(*ReplayBuffer)
315 Объявляет — TSharedRef<FJsonObject> DataConfigObject = bNeedReplayBuffers ? CreateDataConfig() : MakeShared<FJsonObject>();
316 Объявляет — TSharedRef<FJsonObject> ModelConfigObject = bNeedNetworks ? CreateModelConfig() : MakeShared<FJsonObject>();
317 Объявляет — TSharedRef<FJsonObject> TrainerConfigObject = bNeedTrainerConfig ? CreateTrainerConfig(ImitationTrainerTrainingSettings) : MakeShared<FJsonObject>();
318 Вызывает FileTrainer.SendConfigs(DataConfigObject, ModelConfigObject, TrainerConfigObject)
321 Если (bNeedNetworks)
323   Вызывает FileTrainer.SendNetwork(PolicyNetworkId, *Policy->GetPolicyNetworkAsset()->NeuralNetworkData)
324   Вызывает FileTrainer.SendNetwork(EncoderNetworkId, *Policy->GetEncoderNetworkAsset()->NeuralNetworkData)
325   Вызывает FileTrainer.SendNetwork(DecoderNetworkId, *Policy->GetDecoderNetworkAsset()->NeuralNetworkData)
329 Если (bNeedReplayBuffers)
331   Вызывает FileTrainer.SendReplayBuffer(ReplayBufferId, *ReplayBuffer)
334 Вызывает UE_LOGF(LogLearning, Display, "%ls: Export complete.", *GetName())
```

<a id="sym-253375"></a>

## ULearningAgentsImitationTrainer::CreateDataConfig

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsImitationTrainer.cpp, строка 337 · function

```
TSharedRef<FJsonObject> ULearningAgentsImitationTrainer::CreateDataConfig() const
```

AST · строки 337–388

```
339 Объявляет — TSharedRef<FJsonObject> ConfigObject = MakeShared<FJsonObject>();
341 Объявляет — const int32 ObservationSchemaId = 0;
342 Объявляет — const int32 ActionSchemaId = 0;
345 Объявляет — TArray<TSharedPtr<FJsonValue>> ReplayBufferObjects;
346 Объявляет — TSharedRef<FJsonValueObject> ReplayBufferJsonValue = MakeShared<FJsonValueObject>(ReplayBuffer->AsJsonConfig(ReplayBufferId));
347 Вызывает ReplayBufferObjects.Add(ReplayBufferJsonValue)
348 Вызывает ConfigObject->SetArrayField(TEXT("ReplayBuffers"), ReplayBufferObjects)
351 Объявляет — TSharedPtr<FJsonObject> SchemasObject = MakeShared<FJsonObject>();
354 Объявляет — TArray<TSharedPtr<FJsonValue>> ObservationSchemaObjects;
357 Объявляет — TSharedPtr<FJsonObject> ObservationSchemaObject = MakeShared<FJsonObject>();
358 Вызывает ObservationSchemaObject->SetNumberField(TEXT("Id"), ObservationSchemaId)
359 Вызывает ObservationSchemaObject->SetStringField(TEXT("Name"), "Default")
360 Вызывает ObservationSchemaObject->SetObjectField(TEXT("Schema"), UE::Learning::Trainer::ConvertObservationSchemaToJSON(Interactor->GetObservationSchema()->ObservationSchema, Interactor->GetObservationSchemaElement().SchemaElement))
364 Объявляет — TSharedRef<FJsonValueObject> JsonValue = MakeShared<FJsonValueObject>(ObservationSchemaObject);
365 Вызывает ObservationSchemaObjects.Add(JsonValue)
367 Вызывает SchemasObject->SetArrayField(TEXT("Observations"), ObservationSchemaObjects)
370 Объявляет — TArray<TSharedPtr<FJsonValue>> ActionSchemaObjects;
373 Объявляет — TSharedPtr<FJsonObject> ActionSchemaObject = MakeShared<FJsonObject>();
374 Вызывает ActionSchemaObject->SetNumberField(TEXT("Id"), ActionSchemaId)
375 Вызывает ActionSchemaObject->SetStringField(TEXT("Name"), "Default")
376 Вызывает ActionSchemaObject->SetObjectField(TEXT("Schema"), UE::Learning::Trainer::ConvertActionSchemaToJSON(Interactor->GetActionSchema()->ActionSchema, Interactor->GetActionSchemaElement().SchemaElement))
380 Объявляет — TSharedRef<FJsonValueObject> JsonValue = MakeShared<FJsonValueObject>(ActionSchemaObject);
381 Вызывает ActionSchemaObjects.Add(JsonValue)
383 Вызывает SchemasObject->SetArrayField(TEXT("Actions"), ActionSchemaObjects)
385 Вызывает ConfigObject->SetObjectField(TEXT("Schemas"), SchemasObject)
387 Возвращает ConfigObject
```

<a id="sym-253376"></a>

## ULearningAgentsImitationTrainer::CreateModelConfig

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsImitationTrainer.cpp, строка 390 · function

```
TSharedRef<FJsonObject> ULearningAgentsImitationTrainer::CreateModelConfig() const
```

AST · строки 390–440

```
392 Объявляет — TSharedRef<FJsonObject> ConfigObject = MakeShared<FJsonObject>();
394 Объявляет — const int32 ObservationSchemaId = 0;
395 Объявляет — const int32 ActionSchemaId = 0;
398 Объявляет — TArray<TSharedPtr<FJsonValue>> NetworkObjects;
402 Объявляет — TSharedPtr<FJsonObject> NetworkObject = MakeShared<FJsonObject>();
403 Вызывает NetworkObject->SetNumberField(TEXT("Id"), PolicyNetworkId)
404 Вызывает NetworkObject->SetStringField(TEXT("Name"), Policy->GetPolicyNetworkAsset()->GetFName().ToString())
405 Вызывает NetworkObject->SetNumberField(TEXT("MaxByteNum"), Policy->GetPolicyNetworkAsset()->NeuralNetworkData->GetSnapshotByteNum())
407 Объявляет — TSharedRef<FJsonValueObject> JsonValue = MakeShared<FJsonValueObject>(NetworkObject);
408 Вызывает NetworkObjects.Add(JsonValue)
413 Объявляет — TSharedPtr<FJsonObject> NetworkObject = MakeShared<FJsonObject>();
414 Вызывает NetworkObject->SetNumberField(TEXT("Id"), EncoderNetworkId)
415 Вызывает NetworkObject->SetStringField(TEXT("Name"), Policy->GetEncoderNetworkAsset()->GetFName().ToString())
416 Вызывает NetworkObject->SetNumberField(TEXT("MaxByteNum"), Policy->GetEncoderNetworkAsset()->NeuralNetworkData->GetSnapshotByteNum())
417 Вызывает NetworkObject->SetNumberField(TEXT("InputSchemaId"), ObservationSchemaId)
419 Объявляет — TSharedRef<FJsonValueObject> JsonValue = MakeShared<FJsonValueObject>(NetworkObject);
420 Вызывает NetworkObjects.Add(JsonValue)
425 Объявляет — TSharedPtr<FJsonObject> NetworkObject = MakeShared<FJsonObject>();
426 Вызывает NetworkObject->SetNumberField(TEXT("Id"), DecoderNetworkId)
427 Вызывает NetworkObject->SetStringField(TEXT("Name"), Policy->GetDecoderNetworkAsset()->GetFName().ToString())
428 Вызывает NetworkObject->SetNumberField(TEXT("MaxByteNum"), Policy->GetDecoderNetworkAsset()->NeuralNetworkData->GetSnapshotByteNum())
429 Вызывает NetworkObject->SetNumberField(TEXT("OutputSchemaId"), ActionSchemaId)
431 Объявляет — TSharedRef<FJsonValueObject> JsonValue = MakeShared<FJsonValueObject>(NetworkObject);
432 Вызывает NetworkObjects.Add(JsonValue)
435 Вызывает ConfigObject->SetArrayField(TEXT("Networks"), NetworkObjects)
437 Вызывает ConfigObject->SetObjectField(TEXT("PolicySettings"), Policy->AsJsonConfig())
439 Возвращает ConfigObject
```

<a id="sym-253377"></a>

## ULearningAgentsImitationTrainer::CreateTrainerConfig

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsImitationTrainer.cpp, строка 442 · function

```
TSharedRef<FJsonObject> ULearningAgentsImitationTrainer::CreateTrainerConfig(const FLearningAgentsImitationTrainerTrainingSettings & TrainingSettings) const
```

AST · строки 442–463

```
444 Объявляет — TSharedRef<FJsonObject> ConfigObject = MakeShared<FJsonObject>();
447 Вызывает ConfigObject->SetStringField(TEXT("TrainerMethod"), TEXT("BehaviorCloning"))
448 Вызывает ConfigObject->SetStringField(TEXT("TimeStamp"), *FDateTime::Now().ToFormattedString(TEXT("%Y-%m-%d_%H-%M-%S")))
451 Вызывает ConfigObject->SetObjectField(TEXT("BehaviorCloningSettings"), TrainingSettings.AsJsonConfig())
454 Вызывает ConfigObject->SetBoolField(TEXT("EmbedNormalizationsInWeights"), TrainingSettings.bEmbedNormalizationsInWeights)
457 Вызывает ConfigObject->SetStringField(TEXT("Device"), UE::Learning::Trainer::GetDeviceString(UE::Learning::Agents::GetTrainingDevice(TrainingSettings.Device)))
458 Вызывает ConfigObject->SetBoolField(TEXT("UseTensorBoard"), TrainingSettings.LoggingSettings.bUseTensorboard)
459 Вызывает ConfigObject->SetBoolField(TEXT("UseMLflow"), TrainingSettings.LoggingSettings.bUseMLflow)
460 Вызывает ConfigObject->SetStringField(TEXT("MLflowTrackingUri"), TrainingSettings.LoggingSettings.MLflowTrackingUri)
462 Возвращает ConfigObject
```

<a id="sym-253378"></a>

## ULearningAgentsImitationTrainer::SendConfigs

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsImitationTrainer.cpp, строка 465 · function

```
void ULearningAgentsImitationTrainer::SendConfigs(const TSharedRef<FJsonObject> & DataConfigObject,const TSharedRef<FJsonObject> & ModelConfigObject,const TSharedRef<FJsonObject> & TrainerConfigObject)
```

AST · строки 465–477

```
467 Объявляет — UE::Learning::ETrainerResponse Response = UE::Learning::ETrainerResponse::Success;
468 Записывает в Response значение Trainer->SendConfigs(DataConfigObject, ModelConfigObject, TrainerConfigObject)
470 Если (Response != UE::Learning::ETrainerResponse::Success)
472   Вызывает UE_LOGF(LogLearning, Error, "%ls: Error sending config to trainer: %ls. Check log for additional errors.", *GetName(), UE::Learning::Trainer::GetResponseString(Response))
473   Записывает в bHasTrainingFailed значение true
474   Вызывает Trainer->Terminate()
475   Завершает вызов без значения
```

<a id="sym-253379"></a>

## ULearningAgentsImitationTrainer::DoneTraining

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsImitationTrainer.cpp, строка 479 · function

```
void ULearningAgentsImitationTrainer::DoneTraining()
```

AST · строки 479–499

```
481 Если (!IsSetup())
483   Вызывает UE_LOGF(LogLearning, Error, "%ls: Setup not complete.", *GetName())
484   Завершает вызов без значения
487 Если (IsTraining())
489   Если (Trainer)
492     Вызывает Trainer->Wait()
495     Вызывает Trainer->Terminate()
497   Записывает в bIsTraining значение false
```

<a id="sym-253380"></a>

## ULearningAgentsImitationTrainer::EndTraining

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsImitationTrainer.cpp, строка 501 · function

```
void ULearningAgentsImitationTrainer::EndTraining()
```

AST · строки 501–518

```
503 Если (!IsSetup())
505   Вызывает UE_LOGF(LogLearning, Error, "%ls: Setup not complete.", *GetName())
506   Завершает вызов без значения
509 Если (IsTraining())
511   Вызывает UE_LOGF(LogLearning, Display, "%ls: Stopping training...", *GetName())
512   Если (Trainer)
514     Вызывает Trainer->SendStop()
516   Вызывает DoneTraining()
```

<a id="sym-253381"></a>

## ULearningAgentsImitationTrainer::IterateTraining

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsImitationTrainer.cpp, строка 520 · function

```
void ULearningAgentsImitationTrainer::IterateTraining()
```

AST · строки 520–575

```
522 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ULearningAgentsImitationTrainer::IterateTraining)
524 Если (!IsSetup())
526   Вызывает UE_LOGF(LogLearning, Error, "%ls: Setup not complete.", *GetName())
527   Завершает вызов без значения
530 Если (!IsTraining())
532   Вызывает UE_LOGF(LogLearning, Error, "%ls: Training not running.", *GetName())
533   Завершает вызов без значения
536 Если (Trainer->HasNetworkOrCompleted())
538   Вызывает UE_LOGF(LogLearning, Display, "Receiving trained networks...")
540   Объявляет — UE::Learning::ETrainerResponse Response = Trainer->ReceiveNetwork(PolicyNetworkId, *Policy->GetPolicyNetworkAsset()->NeuralNetworkData);
541   Если (Response == UE::Learning::ETrainerResponse::Completed)
543     Вызывает UE_LOGF(LogLearning, Display, "%ls: Trainer completed training.", *GetName())
544     Вызывает DoneTraining()
545     Завершает вызов без значения
547   Иначе
547     Если (Response != UE::Learning::ETrainerResponse::Success)
549       Вызывает UE_LOGF(LogLearning, Error, "%ls: Error receiving policy from trainer: %ls. Check log for additional errors.", *GetName(), UE::Learning::Trainer::GetResponseString(Response))
550       Записывает в bHasTrainingFailed значение true
551       Вызывает EndTraining()
552       Завершает вызов без значения
554   Вызывает Policy->GetPolicyNetworkAsset()->ForceMarkDirty()
556   Записывает в Response значение Trainer->ReceiveNetwork(EncoderNetworkId, *Policy->GetEncoderNetworkAsset()->NeuralNetworkData)
557   Если (Response != UE::Learning::ETrainerResponse::Success)
559     Вызывает UE_LOGF(LogLearning, Error, "%ls: Error receiving encoder from trainer: %ls. Check log for additional errors.", *GetName(), UE::Learning::Trainer::GetResponseString(Response))
560     Записывает в bHasTrainingFailed значение true
561     Вызывает EndTraining()
562     Завершает вызов без значения
564   Вызывает Policy->GetEncoderNetworkAsset()->ForceMarkDirty()
566   Записывает в Response значение Trainer->ReceiveNetwork(DecoderNetworkId, *Policy->GetDecoderNetworkAsset()->NeuralNetworkData)
567   Если (Response != UE::Learning::ETrainerResponse::Success)
569     Вызывает UE_LOGF(LogLearning, Error, "%ls: Error receiving decoder from trainer: %ls. Check log for additional errors.", *GetName(), UE::Learning::Trainer::GetResponseString(Response))
570     Записывает в bHasTrainingFailed значение true
571     Вызывает EndTraining()
572     Завершает вызов без значения
```

<a id="sym-253382"></a>

## ULearningAgentsImitationTrainer::RunTraining

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsImitationTrainer.cpp, строка 577 · function

```
void ULearningAgentsImitationTrainer::RunTraining(const ULearningAgentsRecording * Recording,const FLearningAgentsImitationTrainerSettings & ImitationTrainerSettings,const FLearningAgentsImitationTrainerTrainingSettings & ImitationTrainerTrainingSettings,const FLearningAgentsTrainerProcessSettings & ImitationTrainerPathSettings)
```

AST · строки 577–618

```
583 Если (!IsSetup())
585   Вызывает UE_LOGF(LogLearning, Error, "%ls: Setup not complete.", *GetName())
586   Завершает вызов без значения
589 Если (bHasTrainingFailed)
591   Вызывает UE_LOGF(LogLearning, Error, "%ls: Training has failed. Check log for errors.", *GetName())
593   Ветка препроцессора — #if !WITH_EDITOR
594     Вызывает FGenericPlatformMisc::RequestExitWithStatus(false, 99)
597   Завершает вызов без значения
601 Если (!IsTraining())
603   Вызывает BeginTraining( Recording, ImitationTrainerSettings, ImitationTrainerTrainingSettings, ImitationTrainerPathSettings)
609   Если (!IsTraining())
612     Завершает вызов без значения
617 Вызывает IterateTraining()
```

<a id="sym-253383"></a>

## ULearningAgentsImitationTrainer::IsTraining

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsImitationTrainer.cpp, строка 620 · function

```
bool ULearningAgentsImitationTrainer::IsTraining() const
```

AST · строки 620–623

```
622 Возвращает bIsTraining
```

<a id="sym-253384"></a>

## ULearningAgentsImitationTrainer::HasTrainingFailed

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsImitationTrainer.cpp, строка 625 · function

```
bool ULearningAgentsImitationTrainer::HasTrainingFailed() const
```

AST · строки 625–628

```
627 Возвращает bHasTrainingFailed
```

<a id="sym-253385"></a>

## ULearningAgentsPPOTrainer::ULearningAgentsPPOTrainer

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsPPOTrainer.cpp, строка 23 · function

```
ULearningAgentsPPOTrainer::ULearningAgentsPPOTrainer()
```

AST · строки 23–23

```
23 Инициализирует — : Super(FObjectInitializer::Get())
23 Пустое тело функции.
```

<a id="sym-253386"></a>

## ULearningAgentsPPOTrainer::ULearningAgentsPPOTrainer

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsPPOTrainer.cpp, строка 24 · function

```
ULearningAgentsPPOTrainer::ULearningAgentsPPOTrainer(FVTableHelper & Helper)
```

AST · строки 24–24

```
24 Инициализирует — : Super(Helper)
24 Пустое тело функции.
```

<a id="sym-253387"></a>

## ULearningAgentsPPOTrainer::~ULearningAgentsPPOTrainer

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsPPOTrainer.cpp, строка 25 · prototype

```
ULearningAgentsPPOTrainer::~ULearningAgentsPPOTrainer()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-253388"></a>

## FLearningAgentsPPOTrainingSettings::AsJsonConfig

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsPPOTrainer.cpp, строка 27 · function

```
TSharedRef<FJsonObject> FLearningAgentsPPOTrainingSettings::AsJsonConfig() const
```

AST · строки 27–60

```
29 Объявляет — TSharedRef<FJsonObject> ConfigObject = MakeShared<FJsonObject>();
31 Вызывает ConfigObject->SetNumberField(TEXT("IterationNum"), NumberOfIterations)
32 Вызывает ConfigObject->SetNumberField(TEXT("LearningRatePolicy"), LearningRatePolicy)
33 Вызывает ConfigObject->SetNumberField(TEXT("LearningRateCritic"), LearningRateCritic)
34 Вызывает ConfigObject->SetNumberField(TEXT("LearningRateDecay"), LearningRateDecay)
35 Вызывает ConfigObject->SetNumberField(TEXT("WeightDecay"), WeightDecay)
36 Вызывает ConfigObject->SetNumberField(TEXT("PolicyBatchSize"), PolicyBatchSize)
37 Вызывает ConfigObject->SetNumberField(TEXT("CriticBatchSize"), CriticBatchSize)
38 Вызывает ConfigObject->SetNumberField(TEXT("PolicyWindow"), PolicyWindowSize)
39 Вызывает ConfigObject->SetNumberField(TEXT("IterationsPerGather"), IterationsPerGather)
40 Вызывает ConfigObject->SetNumberField(TEXT("CriticWarmupIterations"), CriticWarmupIterations)
41 Вызывает ConfigObject->SetNumberField(TEXT("EpsilonClip"), EpsilonClip)
42 Вызывает ConfigObject->SetNumberField(TEXT("ActionSurrogateWeight"), ActionSurrogateWeight)
43 Вызывает ConfigObject->SetNumberField(TEXT("ActionRegularizationWeight"), ActionRegularizationWeight)
44 Вызывает ConfigObject->SetNumberField(TEXT("ActionEntropyWeight"), ActionEntropyWeight)
45 Вызывает ConfigObject->SetNumberField(TEXT("ReturnRegularizationWeight"), ReturnRegularizationWeight)
46 Вызывает ConfigObject->SetNumberField(TEXT("GaeLambda"), GaeLambda)
47 Вызывает ConfigObject->SetBoolField(TEXT("AdvantageNormalization"), bAdvantageNormalization)
48 Вызывает ConfigObject->SetNumberField(TEXT("AdvantageMin"), MinimumAdvantage)
49 Вызывает ConfigObject->SetNumberField(TEXT("AdvantageMax"), MaximumAdvantage)
50 Вызывает ConfigObject->SetBoolField(TEXT("UseGradNormMaxClipping"), bUseGradNormMaxClipping)
51 Вызывает ConfigObject->SetNumberField(TEXT("GradNormMax"), GradNormMax)
52 Вызывает ConfigObject->SetNumberField(TEXT("TrimEpisodeStartStepNum"), NumberOfStepsToTrimAtStartOfEpisode)
53 Вызывает ConfigObject->SetNumberField(TEXT("TrimEpisodeEndStepNum"), NumberOfStepsToTrimAtEndOfEpisode)
54 Вызывает ConfigObject->SetNumberField(TEXT("Seed"), RandomSeed)
55 Вызывает ConfigObject->SetNumberField(TEXT("DiscountFactor"), DiscountFactor)
56 Вызывает ConfigObject->SetBoolField(TEXT("SaveSnapshots"), bSaveSnapshots)
57 Вызывает ConfigObject->SetNumberField(TEXT("IterationsPerSnapshot"), IterationsPerSnapshot)
59 Возвращает ConfigObject
```

<a id="sym-253389"></a>

## ULearningAgentsPPOTrainer::BeginDestroy

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsPPOTrainer.cpp, строка 62 · function

```
void ULearningAgentsPPOTrainer::BeginDestroy()
```

AST · строки 62–70

```
64 Если (IsTraining())
66   Вызывает EndTraining()
69 Вызывает Super::BeginDestroy()
```

<a id="sym-253390"></a>

## ULearningAgentsPPOTrainer::MakePPOTrainer

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsPPOTrainer.cpp, строка 72 · function

```
ULearningAgentsPPOTrainer * ULearningAgentsPPOTrainer::MakePPOTrainer(ULearningAgentsManager * & InManager,ULearningAgentsInteractor * & InInteractor,ULearningAgentsTrainingEnvironment * & InTrainingEnvironment,ULearningAgentsPolicy * & InPolicy,ULearningAgentsCritic * & InCritic,const FLearningAgentsCommunicator & Communicator,TSubclassOf<ULearningAgentsPPOTrainer> Class,const FName Name,const FLearningAgentsPPOTrainerSettings & TrainerSettings)
```

AST · строки 72–103

```
83 Если (!InManager)
85   Вызывает UE_LOGF(LogLearning, Error, "MakePPOTrainer: InManager is nullptr.")
86   Возвращает nullptr
89 Если (!Class)
91   Вызывает UE_LOGF(LogLearning, Error, "MakePPOTrainer: Class is nullptr.")
92   Возвращает nullptr
95 Объявляет — const FName UniqueName = MakeUniqueObjectName(InManager, Class, Name, EUniqueObjectNameOptions::GloballyUnique);
97 Объявляет — ULearningAgentsPPOTrainer* PPOTrainer = NewObject<ULearningAgentsPPOTrainer>(InManager, Class, UniqueName);
98 Если (!PPOTrainer)
98   Возвращает nullptr
100 Вызывает PPOTrainer->SetupPPOTrainer(InManager, InInteractor, InTrainingEnvironment, InPolicy, InCritic, Communicator, TrainerSettings)
102 Возвращает PPOTrainer->IsSetup() ? PPOTrainer : nullptr
```

<a id="sym-253391"></a>

## ULearningAgentsPPOTrainer::SetupPPOTrainer

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsPPOTrainer.cpp, строка 105 · function

```
void ULearningAgentsPPOTrainer::SetupPPOTrainer(ULearningAgentsManager * & InManager,ULearningAgentsInteractor * & InInteractor,ULearningAgentsTrainingEnvironment * & InTrainingEnvironment,ULearningAgentsPolicy * & InPolicy,ULearningAgentsCritic * & InCritic,const FLearningAgentsCommunicator & Communicator,const FLearningAgentsPPOTrainerSettings & TrainerSettings)
```

AST · строки 105–222

```
114 Если (IsSetup())
116   Вызывает UE_LOGF(LogLearning, Error, "%ls: Setup already run!", *GetName())
117   Завершает вызов без значения
120 Если (!InManager)
122   Вызывает UE_LOGF(LogLearning, Error, "%ls: InManager is nullptr.", *GetName())
123   Завершает вызов без значения
126 Если (!InInteractor)
128   Вызывает UE_LOGF(LogLearning, Error, "%ls: InInteractor is nullptr.", *GetName())
129   Завершает вызов без значения
132 Если (!InInteractor->IsSetup())
134   Вызывает UE_LOGF(LogLearning, Error, "%ls: %ls's Setup must be run before it can be used.", *GetName(), *InInteractor->GetName())
135   Завершает вызов без значения
138 Если (!InTrainingEnvironment)
140   Вызывает UE_LOGF(LogLearning, Error, "%ls: InTrainingEnvironment is nullptr.", *GetName())
141   Завершает вызов без значения
144 Если (!InTrainingEnvironment->IsSetup())
146   Вызывает UE_LOGF(LogLearning, Error, "%ls: %ls's Setup must be run before it can be used.", *GetName(), *InTrainingEnvironment->GetName())
147   Завершает вызов без значения
150 Если (!InPolicy)
152   Вызывает UE_LOGF(LogLearning, Error, "%ls: InPolicy is nullptr.", *GetName())
153   Завершает вызов без значения
156 Если (!InPolicy->IsSetup())
158   Вызывает UE_LOGF(LogLearning, Error, "%ls: %ls's Setup must be run before it can be used.", *GetName(), *InPolicy->GetName())
159   Завершает вызов без значения
162 Если (!InCritic)
164   Вызывает UE_LOGF(LogLearning, Error, "%ls: InCritic is nullptr.", *GetName())
165   Завершает вызов без значения
168 Если (!InCritic->IsSetup())
170   Вызывает UE_LOGF(LogLearning, Error, "%ls: %ls's Setup must be run before it can be used.", *GetName(), *InCritic->GetName())
171   Завершает вызов без значения
174 Если (!Communicator.Trainer || !Communicator.Trainer->IsValid())
176   Вызывает UE_LOGF(LogLearning, Error, "%ls: Communicator's Trainer is nullptr.", *GetName())
177   Завершает вызов без значения
180 Записывает в Manager значение InManager
181 Записывает в Interactor значение InInteractor
182 Записывает в Policy значение InPolicy
183 Записывает в Critic значение InCritic
184 Записывает в TrainingEnvironment значение InTrainingEnvironment
185 Записывает в Trainer значение Communicator.Trainer
187 Объявляет — const int32 ObservationSchemaId = 0;
188 Объявляет — const int32 ActionSchemaId = 0;
191 Записывает в EpisodeBuffer значение MakeUnique<UE::Learning::FEpisodeBuffer>()
192 Вызывает EpisodeBuffer->Resize(Manager->GetMaxAgentNum(), TrainerSettings.MaxEpisodeStepNum)
193 Записывает в ObservationId значение EpisodeBuffer->AddObservations( TEXT("Observations"), ObservationSchemaId, Interactor->GetObservationVectorSize())
197 Записывает в ActionId значение EpisodeBuffer->AddActions( TEXT("Actions"), ActionSchemaId, Interactor->GetActionVectorSize())
201 Записывает в ActionModifierId значение EpisodeBuffer->AddActionModifiers( TEXT("ActionModifiers"), ActionSchemaId, Interactor->GetActionModifierVectorSize())
205 Записывает в MemoryStateId значение EpisodeBuffer->AddMemoryStates( TEXT("MemoryStates"), Policy->GetMemoryStateSize())
208 Записывает в RewardId значение EpisodeBuffer->AddRewards( TEXT("Rewards"), 1)
213 Записывает в ReplayBuffer значение MakeUnique<UE::Learning::FReplayBuffer>()
214 Вызывает ReplayBuffer->Resize( *EpisodeBuffer, TrainerSettings.MaximumRecordedEpisodesPerIteration, TrainerSettings.MaximumRecordedStepsPerIteration)
219 Записывает в bIsSetup значение true
221 Вызывает Manager->AddListener(this)
```

<a id="sym-253392"></a>

## ULearningAgentsPPOTrainer::OnAgentsAdded_Implementation

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsPPOTrainer.cpp, строка 224 · function

```
void ULearningAgentsPPOTrainer::OnAgentsAdded_Implementation(const TArray<int32> & AgentIds)
```

AST · строки 224–233

```
226 Если (!IsSetup())
228   Вызывает UE_LOGF(LogLearning, Error, "%ls: Setup not complete.", *GetName())
229   Завершает вызов без значения
232 Вызывает EpisodeBuffer->Reset(AgentIds)
```

<a id="sym-253393"></a>

## ULearningAgentsPPOTrainer::OnAgentsRemoved_Implementation

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsPPOTrainer.cpp, строка 235 · function

```
void ULearningAgentsPPOTrainer::OnAgentsRemoved_Implementation(const TArray<int32> & AgentIds)
```

AST · строки 235–244

```
237 Если (!IsSetup())
239   Вызывает UE_LOGF(LogLearning, Error, "%ls: Setup not complete.", *GetName())
240   Завершает вызов без значения
243 Вызывает EpisodeBuffer->Reset(AgentIds)
```

<a id="sym-253394"></a>

## ULearningAgentsPPOTrainer::OnAgentsReset_Implementation

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsPPOTrainer.cpp, строка 246 · function

```
void ULearningAgentsPPOTrainer::OnAgentsReset_Implementation(const TArray<int32> & AgentIds)
```

AST · строки 246–255

```
248 Если (!IsSetup())
250   Вызывает UE_LOGF(LogLearning, Error, "%ls: Setup not complete.", *GetName())
251   Завершает вызов без значения
254 Вызывает EpisodeBuffer->Reset(AgentIds)
```

<a id="sym-253395"></a>

## ULearningAgentsPPOTrainer::IsTraining

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsPPOTrainer.cpp, строка 257 · function

```
const bool ULearningAgentsPPOTrainer::IsTraining() const
```

AST · строки 257–260

```
259 Возвращает bIsTraining
```

<a id="sym-253396"></a>

## ULearningAgentsPPOTrainer::BeginTraining

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsPPOTrainer.cpp, строка 262 · function

```
void ULearningAgentsPPOTrainer::BeginTraining(const FLearningAgentsPPOTrainingSettings & TrainingSettings,const FLearningAgentsTrainingGameSettings & TrainingGameSettings,const bool bResetAgentsOnBegin)
```

AST · строки 262–341

```
267 Если (!IsSetup())
269   Вызывает UE_LOGF(LogLearning, Error, "%ls: Setup not complete.", *GetName())
270   Завершает вызов без значения
273 Если (IsTraining())
275   Вызывает UE_LOGF(LogLearning, Error, "%ls: Already Training!", *GetName())
276   Завершает вызов без значения
279 Вызывает UE::Learning::Agents::ApplyGameSettings(TrainingGameSettings, GetWorld(), PreviousGameSettingsState)
282 Записывает в PolicyNetworkId значение Trainer->AddNetwork(*Policy->GetPolicyNetworkAsset()->NeuralNetworkData)
283 Записывает в CriticNetworkId значение Trainer->AddNetwork(*Critic->GetCriticNetworkAsset()->NeuralNetworkData)
284 Записывает в EncoderNetworkId значение Trainer->AddNetwork(*Policy->GetEncoderNetworkAsset()->NeuralNetworkData)
285 Записывает в DecoderNetworkId значение Trainer->AddNetwork(*Policy->GetDecoderNetworkAsset()->NeuralNetworkData)
286 Записывает в ReplayBufferId значение Trainer->AddReplayBuffer(*ReplayBuffer)
288 Объявляет — TSharedRef<FJsonObject> DataConfigObject = CreateDataConfig();
289 Объявляет — TSharedRef<FJsonObject> TrainerConfigObject = CreateTrainerConfig(TrainingSettings);
291 Вызывает UE_LOGF(LogLearning, Display, "%ls: Sending configs...", *GetName())
292 Вызывает SendConfigs(DataConfigObject, TrainerConfigObject)
294 Вызывает UE_LOGF(LogLearning, Display, "%ls: Sending initial policy...", *GetName())
295 Объявляет — UE::Learning::ETrainerResponse Response = UE::Learning::ETrainerResponse::Success;
297 Записывает в Response значение Trainer->SendNetwork(PolicyNetworkId, *Policy->GetPolicyNetworkAsset()->NeuralNetworkData)
298 Если (Response != UE::Learning::ETrainerResponse::Success)
300   Вызывает UE_LOGF(LogLearning, Error, "%ls: Error sending policy to trainer: %ls. Check log for additional errors.", *GetName(), UE::Learning::Trainer::GetResponseString(Response))
301   Записывает в bHasTrainingFailed значение true
302   Вызывает Trainer->Terminate()
303   Завершает вызов без значения
306 Записывает в Response значение Trainer->SendNetwork(CriticNetworkId, *Critic->GetCriticNetworkAsset()->NeuralNetworkData)
307 Если (Response != UE::Learning::ETrainerResponse::Success)
309   Вызывает UE_LOGF(LogLearning, Error, "%ls: Error sending critic to trainer: %ls. Check log for additional errors.", *GetName(), UE::Learning::Trainer::GetResponseString(Response))
310   Записывает в bHasTrainingFailed значение true
311   Вызывает Trainer->Terminate()
312   Завершает вызов без значения
315 Записывает в Response значение Trainer->SendNetwork(EncoderNetworkId, *Policy->GetEncoderNetworkAsset()->NeuralNetworkData)
316 Если (Response != UE::Learning::ETrainerResponse::Success)
318   Вызывает UE_LOGF(LogLearning, Error, "%ls: Error sending encoder to trainer: %ls. Check log for additional errors.", *GetName(), UE::Learning::Trainer::GetResponseString(Response))
319   Записывает в bHasTrainingFailed значение true
320   Вызывает Trainer->Terminate()
321   Завершает вызов без значения
324 Записывает в Response значение Trainer->SendNetwork(DecoderNetworkId, *Policy->GetDecoderNetworkAsset()->NeuralNetworkData)
325 Если (Response != UE::Learning::ETrainerResponse::Success)
327   Вызывает UE_LOGF(LogLearning, Error, "%ls: Error sending decoder to trainer: %ls. Check log for additional errors.", *GetName(), UE::Learning::Trainer::GetResponseString(Response))
328   Записывает в bHasTrainingFailed значение true
329   Вызывает Trainer->Terminate()
330   Завершает вызов без значения
333 Если (bResetAgentsOnBegin)
335   Вызывает Manager->ResetAllAgents()
338 Вызывает ReplayBuffer->Reset()
340 Записывает в bIsTraining значение true
```

<a id="sym-253397"></a>

## ULearningAgentsPPOTrainer::CreateDataConfig

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsPPOTrainer.cpp, строка 343 · function

```
TSharedRef<FJsonObject> ULearningAgentsPPOTrainer::CreateDataConfig() const
```

AST · строки 343–446

```
345 Объявляет — TSharedRef<FJsonObject> ConfigObject = MakeShared<FJsonObject>();
347 Объявляет — const int32 ObservationSchemaId = 0;
348 Объявляет — const int32 ActionSchemaId = 0;
351 Объявляет — TArray<TSharedPtr<FJsonValue>> NetworkObjects;
355 Объявляет — TSharedPtr<FJsonObject> NetworkObject = MakeShared<FJsonObject>();
356 Вызывает NetworkObject->SetNumberField(TEXT("Id"), PolicyNetworkId)
357 Вызывает NetworkObject->SetStringField(TEXT("Name"), Policy->GetPolicyNetworkAsset()->GetFName().ToString())
358 Вызывает NetworkObject->SetNumberField(TEXT("MaxByteNum"), Policy->GetPolicyNetworkAsset()->NeuralNetworkData->GetSnapshotByteNum())
360 Объявляет — TSharedRef<FJsonValueObject> JsonValue = MakeShared<FJsonValueObject>(NetworkObject);
361 Вызывает NetworkObjects.Add(JsonValue)
366 Объявляет — TSharedPtr<FJsonObject> NetworkObject = MakeShared<FJsonObject>();
367 Вызывает NetworkObject->SetNumberField(TEXT("Id"), CriticNetworkId)
368 Вызывает NetworkObject->SetStringField(TEXT("Name"), Critic->GetCriticNetworkAsset()->GetFName().ToString())
369 Вызывает NetworkObject->SetNumberField(TEXT("MaxByteNum"), Critic->GetCriticNetworkAsset()->NeuralNetworkData->GetSnapshotByteNum())
370 Вызывает NetworkObject->SetNumberField(TEXT("InputSchemaId"), ObservationSchemaId)
372 Объявляет — TSharedRef<FJsonValueObject> JsonValue = MakeShared<FJsonValueObject>(NetworkObject);
373 Вызывает NetworkObjects.Add(JsonValue)
378 Объявляет — TSharedPtr<FJsonObject> NetworkObject = MakeShared<FJsonObject>();
379 Вызывает NetworkObject->SetNumberField(TEXT("Id"), EncoderNetworkId)
380 Вызывает NetworkObject->SetStringField(TEXT("Name"), Policy->GetEncoderNetworkAsset()->GetFName().ToString())
381 Вызывает NetworkObject->SetNumberField(TEXT("MaxByteNum"), Policy->GetEncoderNetworkAsset()->NeuralNetworkData->GetSnapshotByteNum())
382 Вызывает NetworkObject->SetNumberField(TEXT("InputSchemaId"), ObservationSchemaId)
384 Объявляет — TSharedRef<FJsonValueObject> JsonValue = MakeShared<FJsonValueObject>(NetworkObject);
385 Вызывает NetworkObjects.Add(JsonValue)
390 Объявляет — TSharedPtr<FJsonObject> NetworkObject = MakeShared<FJsonObject>();
391 Вызывает NetworkObject->SetNumberField(TEXT("Id"), DecoderNetworkId)
392 Вызывает NetworkObject->SetStringField(TEXT("Name"), Policy->GetDecoderNetworkAsset()->GetFName().ToString())
393 Вызывает NetworkObject->SetNumberField(TEXT("MaxByteNum"), Policy->GetDecoderNetworkAsset()->NeuralNetworkData->GetSnapshotByteNum())
394 Вызывает NetworkObject->SetNumberField(TEXT("OutputSchemaId"), ActionSchemaId)
396 Объявляет — TSharedRef<FJsonValueObject> JsonValue = MakeShared<FJsonValueObject>(NetworkObject);
397 Вызывает NetworkObjects.Add(JsonValue)
400 Вызывает ConfigObject->SetArrayField(TEXT("Networks"), NetworkObjects)
403 Объявляет — TArray<TSharedPtr<FJsonValue>> ReplayBufferObjects;
404 Объявляет — TSharedRef<FJsonValueObject> ReplayBufferJsonValue = MakeShared<FJsonValueObject>(ReplayBuffer->AsJsonConfig(ReplayBufferId));
405 Вызывает ReplayBufferObjects.Add(ReplayBufferJsonValue)
406 Вызывает ConfigObject->SetArrayField(TEXT("ReplayBuffers"), ReplayBufferObjects)
409 Объявляет — TSharedPtr<FJsonObject> SchemasObject = MakeShared<FJsonObject>();
412 Объявляет — TArray<TSharedPtr<FJsonValue>> ObservationSchemaObjects;
415 Объявляет — TSharedPtr<FJsonObject> ObservationSchemaObject = MakeShared<FJsonObject>();
416 Вызывает ObservationSchemaObject->SetNumberField(TEXT("Id"), ObservationSchemaId)
417 Вызывает ObservationSchemaObject->SetStringField(TEXT("Name"), "Default")
418 Вызывает ObservationSchemaObject->SetObjectField(TEXT("Schema"), UE::Learning::Trainer::ConvertObservationSchemaToJSON(Interactor->GetObservationSchema()->ObservationSchema, Interactor->GetObservationSchemaElement().SchemaElement))
422 Объявляет — TSharedRef<FJsonValueObject> JsonValue = MakeShared<FJsonValueObject>(ObservationSchemaObject);
423 Вызывает ObservationSchemaObjects.Add(JsonValue)
425 Вызывает SchemasObject->SetArrayField(TEXT("Observations"), ObservationSchemaObjects)
428 Объявляет — TArray<TSharedPtr<FJsonValue>> ActionSchemaObjects;
431 Объявляет — TSharedPtr<FJsonObject> ActionSchemaObject = MakeShared<FJsonObject>();
432 Вызывает ActionSchemaObject->SetNumberField(TEXT("Id"), ActionSchemaId)
433 Вызывает ActionSchemaObject->SetStringField(TEXT("Name"), "Default")
434 Вызывает ActionSchemaObject->SetObjectField(TEXT("Schema"), UE::Learning::Trainer::ConvertActionSchemaToJSON(Interactor->GetActionSchema()->ActionSchema, Interactor->GetActionSchemaElement().SchemaElement))
438 Объявляет — TSharedRef<FJsonValueObject> JsonValue = MakeShared<FJsonValueObject>(ActionSchemaObject);
439 Вызывает ActionSchemaObjects.Add(JsonValue)
441 Вызывает SchemasObject->SetArrayField(TEXT("Actions"), ActionSchemaObjects)
443 Вызывает ConfigObject->SetObjectField(TEXT("Schemas"), SchemasObject)
445 Возвращает ConfigObject
```

<a id="sym-253398"></a>

## ULearningAgentsPPOTrainer::CreateTrainerConfig

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsPPOTrainer.cpp, строка 448 · function

```
TSharedRef<FJsonObject> ULearningAgentsPPOTrainer::CreateTrainerConfig(const FLearningAgentsPPOTrainingSettings & TrainingSettings) const
```

AST · строки 448–466

```
450 Объявляет — TSharedRef<FJsonObject> ConfigObject = MakeShared<FJsonObject>();
453 Вызывает ConfigObject->SetStringField(TEXT("TrainerMethod"), TEXT("PPO"))
454 Вызывает ConfigObject->SetStringField(TEXT("TimeStamp"), *FDateTime::Now().ToFormattedString(TEXT("%Y-%m-%d_%H-%M-%S")))
457 Вызывает ConfigObject->SetObjectField(TEXT("PPOSettings"), TrainingSettings.AsJsonConfig())
460 Вызывает ConfigObject->SetStringField(TEXT("Device"), UE::Learning::Trainer::GetDeviceString(UE::Learning::Agents::GetTrainingDevice(TrainingSettings.Device)))
461 Вызывает ConfigObject->SetBoolField(TEXT("UseTensorBoard"), TrainingSettings.bUseTensorboard)
462 Вызывает ConfigObject->SetBoolField(TEXT("UseMLflow"), TrainingSettings.bUseMLflow)
463 Вызывает ConfigObject->SetStringField(TEXT("MLflowTrackingUri"), TrainingSettings.MLflowTrackingUri)
465 Возвращает ConfigObject
```

<a id="sym-253399"></a>

## ULearningAgentsPPOTrainer::SendConfigs

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsPPOTrainer.cpp, строка 468 · function

```
void ULearningAgentsPPOTrainer::SendConfigs(const TSharedRef<FJsonObject> & DataConfigObject,const TSharedRef<FJsonObject> & TrainerConfigObject)
```

AST · строки 468–481

```
470 Объявляет — TSharedRef<FJsonObject> ModelConfigObject = MakeShared<FJsonObject>();
471 Объявляет — UE::Learning::ETrainerResponse Response = UE::Learning::ETrainerResponse::Success;
472 Записывает в Response значение Trainer->SendConfigs(DataConfigObject, ModelConfigObject, TrainerConfigObject)
474 Если (Response != UE::Learning::ETrainerResponse::Success)
476   Вызывает UE_LOGF(LogLearning, Error, "%ls: Error sending config to trainer: %ls. Check log for additional errors.", *GetName(), UE::Learning::Trainer::GetResponseString(Response))
477   Записывает в bHasTrainingFailed значение true
478   Вызывает Trainer->Terminate()
479   Завершает вызов без значения
```

<a id="sym-253400"></a>

## ULearningAgentsPPOTrainer::DoneTraining

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsPPOTrainer.cpp, строка 483 · function

```
void ULearningAgentsPPOTrainer::DoneTraining()
```

AST · строки 483–496

```
485 Если (IsTraining())
487   Вызывает Trainer->Wait()
490   Вызывает Trainer->Terminate()
492   Вызывает UE::Learning::Agents::RevertGameSettings(PreviousGameSettingsState, GetWorld())
494   Записывает в bIsTraining значение false
```

<a id="sym-253401"></a>

## ULearningAgentsPPOTrainer::EndTraining

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsPPOTrainer.cpp, строка 498 · function

```
void ULearningAgentsPPOTrainer::EndTraining()
```

AST · строки 498–506

```
500 Если (IsTraining())
502   Вызывает UE_LOGF(LogLearning, Display, "%ls: Stopping training...", *GetName())
503   Вызывает Trainer->SendStop()
504   Вызывает DoneTraining()
```

<a id="sym-253402"></a>

## ULearningAgentsPPOTrainer::ProcessExperience

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsPPOTrainer.cpp, строка 508 · function

```
void ULearningAgentsPPOTrainer::ProcessExperience(const bool bResetAgentsOnUpdate)
```

AST · строки 508–673

```
510 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ULearningAgentsPPOTrainer::ProcessExperience)
512 Если (!IsSetup())
514   Вызывает UE_LOGF(LogLearning, Error, "%ls: Setup not complete.", *GetName())
515   Завершает вызов без значения
518 Если (!IsTraining())
520   Вызывает UE_LOGF(LogLearning, Error, "%ls: Training not running.", *GetName())
521   Завершает вызов без значения
524 Если (Manager->GetAgentNum() == 0)
526   Вызывает UE_LOGF(LogLearning, Warning, "%ls: No agents added to Manager.", *GetName())
531 Объявляет — TArray<int32> ValidAgentIds;
532 Вызывает ValidAgentIds.Empty(Manager->GetMaxAgentNum())
534 Перебор — for (const int32 AgentId : Manager->GetAllAgentSet())
536   Если (Interactor->GetObservationIteration(AgentId) == 0 || Interactor->GetActionIteration(AgentId) == 0 || Interactor->GetActionModifierIteration(AgentId) == 0 || TrainingEnvironment->GetRewardIteration(AgentId) == 0 || TrainingEnvironment->GetCompletionIteration(AgentId) == 0)
542     Вызывает UE_LOGF(LogLearning, Display, "%ls: Agent with id %i has not completed a full step of observations, action modifiers, actions, rewards, completions and so experience will not be processed for it.", *GetName(), AgentId)
543     Переходит к следующей итерации — continue;
546   Если (Interactor->GetObservationIteration(AgentId) != Interactor->GetActionIteration(AgentId) || Interactor->GetObservationIteration(AgentId) != Interactor->GetActionModifierIteration(AgentId) || Interactor->GetObservationIteration(AgentId) != TrainingEnvironment->GetRewardIteration(AgentId) || Interactor->GetObservationIteration(AgentId) != TrainingEnvironment->GetCompletionIteration(AgentId))
551     Вызывает UE_LOGF(LogLearning, Warning, "%ls: Agent with id %i has non-matching iteration numbers (observation: %lli, action: %lli, action modifiers: %lli, reward: %lli, completion: %lli). Experience will not be processed for it.", *GetName(), AgentId, Interactor->GetObservationIteration(AgentId), Interactor->GetActionIteration(AgentId), Interactor->GetActionModifierIteration(AgentId), TrainingEnvironment->GetRewardIteration(AgentId), TrainingEnvironment->GetCompletionIteration(AgentId))
557     Переходит к следующей итерации — continue;
560   Вызывает ValidAgentIds.Add(AgentId)
563 Объявляет — UE::Learning::FIndexSet ValidAgentSet = ValidAgentIds;
564 Вызывает ValidAgentSet.TryMakeSlice()
568 Перебор — for (const int32 AgentId : ValidAgentSet)
570   Если (TrainingEnvironment->GetAgentCompletion(AgentId) != UE::Learning::ECompletionMode::Running && EpisodeBuffer->GetEpisodeStepNums()[AgentId] == 0)
572     Вызывает UE_LOGF(LogLearning, Warning, "%ls: Agent with id %i has completed episode and will be reset but has not generated any experience.", *GetName(), AgentId)
577 Вызывает EpisodeBuffer->PushObservations(ObservationId, Interactor->GetObservationVectorsArrayView(), ValidAgentSet)
578 Вызывает EpisodeBuffer->PushActions(ActionId, Interactor->GetActionVectorsArrayView(), ValidAgentSet)
579 Вызывает EpisodeBuffer->PushActionModifiers(ActionId, Interactor->GetActionModifierVectorsArrayView(), ValidAgentSet)
580 Вызывает EpisodeBuffer->PushMemoryStates(MemoryStateId, Policy->GetPreEvaluationMemoryState(), ValidAgentSet)
581 Вызывает EpisodeBuffer->PushRewards(RewardId, TrainingEnvironment->GetRewardArrayView(), ValidAgentSet)
582 Вызывает EpisodeBuffer->IncrementEpisodeStepNums(ValidAgentSet)
585 Вызывает UE::Learning::Completion::EvaluateEndOfEpisodeCompletions( TrainingEnvironment->GetEpisodeCompletions(), EpisodeBuffer->GetEpisodeStepNums(), EpisodeBuffer->GetMaxStepNum(), ValidAgentSet)
591 Вызывает TrainingEnvironment->SetAllCompletions(ValidAgentSet)
593 Вызывает TrainingEnvironment->GetResetBuffer().SetResetInstancesFromCompletions(TrainingEnvironment->GetAllCompletions(), ValidAgentSet)
596 Если (TrainingEnvironment->GetResetBuffer().GetResetInstanceNum() == 0)
598   Завершает вызов без значения
602 Вызывает Interactor->GatherObservations(TrainingEnvironment->GetResetBuffer().GetResetInstances(), false)
605 Объявляет — const bool bReplayBufferFull = ReplayBuffer->AddEpisodes( TrainingEnvironment->GetAllCompletions(), { Interactor->GetObservationVectorsArrayView() }, { Policy->GetMemoryState() }, *EpisodeBuffer, TrainingEnvironment->GetResetBuffer().GetResetInstances());
612 Если (bReplayBufferFull)
614   Объявляет — UE::Learning::ETrainerResponse Response = Trainer->SendReplayBuffer(ReplayBufferId, *ReplayBuffer);
616   Если (Response != UE::Learning::ETrainerResponse::Success)
618     Вызывает UE_LOGF(LogLearning, Error, "%ls: Error waiting to push experience to trainer: %ls. Check log for additional errors.", *GetName(), UE::Learning::Trainer::GetResponseString(Response))
619     Записывает в bHasTrainingFailed значение true
620     Вызывает EndTraining()
621     Завершает вызов без значения
624   Вызывает ReplayBuffer->Reset()
626   Объявляет — const TArray<int32> NetworkIds = {PolicyNetworkId, CriticNetworkId, EncoderNetworkId, DecoderNetworkId};
627   Объявляет — const TArray<TObjectPtr<ULearningNeuralNetworkData>> Networks = {Policy->GetPolicyNetworkAsset()->NeuralNetworkData, Critic->GetCriticNetworkAsset()->NeuralNetworkData, Policy->GetEncoderNetworkAsset()->NeuralNetworkData, Policy->GetDecoderNetworkAsset()->NeuralNetworkData};
628   Объявляет — TArray<UE::Learning::ETrainerResponse> NetworkResponses = Trainer->ReceiveNetworks(NetworkIds, Networks);
630   Объявляет — TArray<ULearningAgentsNeuralNetwork*> NetworkAssets = { Policy->GetPolicyNetworkAsset(), Critic->GetCriticNetworkAsset(), Policy->GetEncoderNetworkAsset(), Policy->GetDecoderNetworkAsset() };
631   Перебор — for (ULearningAgentsNeuralNetwork* NetworkAsset : NetworkAssets)
633     Вызывает NetworkAsset->ForceMarkDirty()
636   Цикл — for (int32 i = 0; i < NetworkIds.Num(); i++)
638     Если (NetworkResponses[i] == UE::Learning::ETrainerResponse::Completed)
640       Вызывает UE_LOGF(LogLearning, Display, "%ls: Trainer completed training.", *GetName())
641       Вызывает DoneTraining()
642       Завершает вызов без значения
644     Иначе
644       Если (NetworkResponses[i] != UE::Learning::ETrainerResponse::Success)
646         Вызывает UE_LOGF(LogLearning, Error, "Error receiving network (id=%d) from trainer: %ls. Check log for errors.", NetworkIds[i], UE::Learning::Trainer::GetResponseString(NetworkResponses[i]))
647         Записывает в bHasTrainingFailed значение true
648         Вызывает EndTraining()
649         Завершает вызов без значения
653   Если (bResetAgentsOnUpdate)
656     Вызывает TrainingEnvironment->GetResetBuffer().SetResetInstances(Manager->GetAllAgentSet())
657     Вызывает Manager->ResetAgents(TrainingEnvironment->GetResetBuffer().GetResetInstancesArray())
658     Завершает вызов без значения
664 Вызывает TrainingEnvironment->GetResetBuffer().SetResetInstancesFromCompletions(TrainingEnvironment->GetEpisodeCompletions(), ValidAgentSet)
665 Вызывает EpisodeBuffer->Reset(TrainingEnvironment->GetResetBuffer().GetResetInstances())
668 Вызывает TrainingEnvironment->GetResetBuffer().SetResetInstancesFromCompletions(TrainingEnvironment->GetAgentCompletions(), ValidAgentSet)
669 Если (TrainingEnvironment->GetResetBuffer().GetResetInstanceNum() > 0)
671   Вызывает Manager->ResetAgents(TrainingEnvironment->GetResetBuffer().GetResetInstancesArray())
```

<a id="sym-253403"></a>

## ULearningAgentsPPOTrainer::RunTraining

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsPPOTrainer.cpp, строка 675 · function

```
void ULearningAgentsPPOTrainer::RunTraining(const FLearningAgentsPPOTrainingSettings & TrainingSettings,const FLearningAgentsTrainingGameSettings & TrainingGameSettings,const bool bResetAgentsOnBegin,const bool bResetAgentsOnUpdate)
```

AST · строки 675–719

```
681 Если (!IsSetup())
683   Вызывает UE_LOGF(LogLearning, Error, "%ls: Setup not complete.", *GetName())
684   Завершает вызов без значения
687 Если (bHasTrainingFailed)
689   Вызывает UE_LOGF(LogLearning, Error, "%ls: Training has failed. Check log for errors.", *GetName())
691   Ветка препроцессора — #if !WITH_EDITOR
692     Вызывает FGenericPlatformMisc::RequestExitWithStatus(false, 99)
695   Завершает вызов без значения
699 Если (!IsTraining())
701   Вызывает BeginTraining(TrainingSettings, TrainingGameSettings, bResetAgentsOnBegin)
703   Если (!IsTraining())
706     Завершает вызов без значения
709   Вызывает Policy->RunInference()
712 Иначе
714   Вызывает TrainingEnvironment->GatherCompletions()
715   Вызывает TrainingEnvironment->GatherRewards()
716   Вызывает ProcessExperience(bResetAgentsOnUpdate)
717   Вызывает Policy->RunInference()
```

<a id="sym-253404"></a>

## ULearningAgentsPPOTrainer::GetEpisodeStepNum

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsPPOTrainer.cpp, строка 721 · function

```
int32 ULearningAgentsPPOTrainer::GetEpisodeStepNum(const int32 AgentId) const
```

AST · строки 721–736

```
723 Если (!IsSetup())
725   Вызывает UE_LOGF(LogLearning, Error, "%ls: Setup not complete.", *GetName())
726   Возвращает 0.0f
729 Если (!HasAgent(AgentId))
731   Вызывает UE_LOGF(LogLearning, Error, "%ls: AgentId %d not found in the agents set.", *GetName(), AgentId)
732   Возвращает 0.0f
735 Возвращает EpisodeBuffer->GetEpisodeStepNums()[AgentId]
```

<a id="sym-253405"></a>

## ULearningAgentsPPOTrainer::HasTrainingFailed

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsPPOTrainer.cpp, строка 738 · function

```
bool ULearningAgentsPPOTrainer::HasTrainingFailed() const
```

AST · строки 738–741

```
740 Возвращает bHasTrainingFailed
```

<a id="sym-253406"></a>

## FLearningAgentsRecorderPathSettings::FLearningAgentsRecorderPathSettings

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsRecorder.cpp, строка 19 · function

```
FLearningAgentsRecorderPathSettings::FLearningAgentsRecorderPathSettings()
```

AST · строки 19–22

```
21 Записывает в IntermediateRelativePath.Path значение FPaths::ProjectIntermediateDir()
```

<a id="sym-253407"></a>

## ULearningAgentsRecorder::FAgentRecordBuffer::FAgentRecordBuffer

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsRecorder.cpp, строка 24 · prototype

```
ULearningAgentsRecorder::FAgentRecordBuffer::FAgentRecordBuffer()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-253408"></a>

## ULearningAgentsRecorder::FAgentRecordBuffer::FAgentRecordBuffer

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsRecorder.cpp, строка 26 · function

```
ULearningAgentsRecorder::FAgentRecordBuffer::FAgentRecordBuffer(const int32 InObservationCompatibilityHash,const int32 InActionCompatibilityHash,const UE::Learning::Observation::FSchema InObservationSchema,const UE::Learning::Observation::FSchemaElement InObservationSchemaElement,const UE::Learning::Action::FSchema InActionSchema,const UE::Learning::Action::FSchemaElement InActionSchemaElement)
```

Границы Ctags · строки 26–38

```
38 Пустое тело функции.
```

<a id="sym-253409"></a>

## ULearningAgentsRecorder::FAgentRecordBuffer::GetObservation

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsRecorder.cpp, строка 40 · function

```
TLearningArrayView<1,float> ULearningAgentsRecorder::FAgentRecordBuffer::GetObservation(const int32 SampleIdx)
```

Границы Ctags · строки 40–43

```
42 Возвращает Observations[SampleIdx / ChunkSize][SampleIdx % ChunkSize]
```

<a id="sym-253410"></a>

## ULearningAgentsRecorder::FAgentRecordBuffer::GetAction

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsRecorder.cpp, строка 45 · function

```
TLearningArrayView<1,float> ULearningAgentsRecorder::FAgentRecordBuffer::GetAction(const int32 SampleIdx)
```

Границы Ctags · строки 45–48

```
47 Возвращает Actions[SampleIdx / ChunkSize][SampleIdx % ChunkSize]
```

<a id="sym-253411"></a>

## ULearningAgentsRecorder::FAgentRecordBuffer::GetObservation

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsRecorder.cpp, строка 50 · function

```
TLearningArrayView<1,const float> ULearningAgentsRecorder::FAgentRecordBuffer::GetObservation(const int32 SampleIdx) const
```

Границы Ctags · строки 50–53

```
52 Возвращает Observations[SampleIdx / ChunkSize][SampleIdx % ChunkSize]
```

<a id="sym-253412"></a>

## ULearningAgentsRecorder::FAgentRecordBuffer::GetAction

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsRecorder.cpp, строка 55 · function

```
TLearningArrayView<1,const float> ULearningAgentsRecorder::FAgentRecordBuffer::GetAction(const int32 SampleIdx) const
```

Границы Ctags · строки 55–58

```
57 Возвращает Actions[SampleIdx / ChunkSize][SampleIdx % ChunkSize]
```

<a id="sym-253413"></a>

## ULearningAgentsRecorder::FAgentRecordBuffer::Push

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsRecorder.cpp, строка 60 · function

```
void ULearningAgentsRecorder::FAgentRecordBuffer::Push(const TLearningArrayView<1,const float> Observation,const TLearningArrayView<1,const float> Action)
```

Границы Ctags · строки 60–73

```
64 Если (StepNum % ChunkSize == 0)
66   Вызывает Observations.AddDefaulted_GetRef().SetNumUninitialized({ ChunkSize, Observation.Num() })
67   Вызывает Actions.AddDefaulted_GetRef().SetNumUninitialized({ ChunkSize, Action.Num() })
70 Вызывает UE::Learning::Array::Copy(GetObservation(StepNum), Observation)
71 Вызывает UE::Learning::Array::Copy(GetAction(StepNum), Action)
72 Операция — StepNum++
```

<a id="sym-253414"></a>

## ULearningAgentsRecorder::FAgentRecordBuffer::IsEmpty

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsRecorder.cpp, строка 75 · function

```
bool ULearningAgentsRecorder::FAgentRecordBuffer::IsEmpty() const
```

Результат определяет оператор == для левого операнда StepNum и правого операнда 0.

Границы Ctags · строки 75–78

```
77 Возвращает StepNum == 0
```

<a id="sym-253415"></a>

## ULearningAgentsRecorder::FAgentRecordBuffer::Empty

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsRecorder.cpp, строка 80 · function

```
void ULearningAgentsRecorder::FAgentRecordBuffer::Empty()
```

Границы Ctags · строки 80–85

```
82 Записывает в StepNum значение 0
83 Вызывает Observations.Empty()
84 Вызывает Actions.Empty()
```

<a id="sym-253416"></a>

## ULearningAgentsRecorder::FAgentRecordBuffer::CopyToRecord

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsRecorder.cpp, строка 87 · function

```
void ULearningAgentsRecorder::FAgentRecordBuffer::CopyToRecord(FLearningAgentsRecord & Record) const
```

Границы Ctags · строки 87–107

```
89 Вызывает check(StepNum > 0)
91 Записывает в Record.StepNum значение StepNum
92 Записывает в Record.ObservationDimNum значение GetObservation(0).Num()
93 Записывает в Record.ActionDimNum значение GetAction(0).Num()
94 Записывает в Record.ObservationCompatibilityHash значение ObservationCompatibilityHash
95 Записывает в Record.ActionCompatibilityHash значение ActionCompatibilityHash
96 Вызывает Record.Blob->ObservationData.SetNumUninitialized(StepNum * Record.ObservationDimNum)
97 Вызывает Record.Blob->ActionData.SetNumUninitialized(StepNum * Record.ActionDimNum)
99 Объявляет — TLearningArrayView<2, float> ObservationsView = TLearningArrayView<2, float>(Record.Blob->ObservationData.GetData(), { Record.StepNum, Record.ObservationDimNum });
100 Объявляет — TLearningArrayView<2, float> ActionsView = TLearningArrayView<2, float>(Record.Blob->ActionData.GetData(), { Record.StepNum, Record.ActionDimNum });
102 Цикл — for (int32 StepIdx = 0; StepIdx < StepNum; StepIdx++)
104   Вызывает UE::Learning::Array::Copy(ObservationsView[StepIdx], GetObservation(StepIdx))
105   Вызывает UE::Learning::Array::Copy(ActionsView[StepIdx], GetAction(StepIdx))
```

<a id="sym-253417"></a>

## ULearningAgentsRecorder::ULearningAgentsRecorder

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsRecorder.cpp, строка 109 · function

```
ULearningAgentsRecorder::ULearningAgentsRecorder()
```

AST · строки 109–109

```
109 Инициализирует — : Super(FObjectInitializer::Get())
109 Пустое тело функции.
```

<a id="sym-253418"></a>

## ULearningAgentsRecorder::ULearningAgentsRecorder

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsRecorder.cpp, строка 110 · function

```
ULearningAgentsRecorder::ULearningAgentsRecorder(FVTableHelper & Helper)
```

AST · строки 110–110

```
110 Инициализирует — : Super(Helper)
110 Пустое тело функции.
```

<a id="sym-253419"></a>

## ULearningAgentsRecorder::~ULearningAgentsRecorder

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsRecorder.cpp, строка 111 · prototype

```
ULearningAgentsRecorder::~ULearningAgentsRecorder()
```

Явное объявление · строки 111–111

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-253420"></a>

## ULearningAgentsRecorder::BeginDestroy

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsRecorder.cpp, строка 113 · function

```
void ULearningAgentsRecorder::BeginDestroy()
```

AST · строки 113–121

```
115 Если (IsRecording())
117   Вызывает EndRecording()
120 Вызывает Super::BeginDestroy()
```

<a id="sym-253421"></a>

## ULearningAgentsRecorder::MakeRecorder

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsRecorder.cpp, строка 123 · function

```
ULearningAgentsRecorder * ULearningAgentsRecorder::MakeRecorder(ULearningAgentsManager * & InManager,ULearningAgentsInteractor * & InInteractor,TSubclassOf<ULearningAgentsRecorder> Class,const FName Name,const FLearningAgentsRecorderPathSettings & RecorderPathSettings,ULearningAgentsRecording * RecordingAsset,bool bReinitializeRecording)
```

AST · строки 123–157

```
132 Если (!InManager)
134   Вызывает UE_LOGF(LogLearning, Error, "MakeRecorder: InManager is nullptr.")
135   Возвращает nullptr
138 Если (!Class)
140   Вызывает UE_LOGF(LogLearning, Error, "MakeRecorder: Class is nullptr.")
141   Возвращает nullptr
144 Объявляет — const FName UniqueName = MakeUniqueObjectName(InManager, Class, Name, EUniqueObjectNameOptions::GloballyUnique);
146 Объявляет — ULearningAgentsRecorder* Recorder = NewObject<ULearningAgentsRecorder>(InManager, Class, UniqueName);
147 Если (!Recorder)
147   Возвращает nullptr
149 Вызывает Recorder->SetupRecorder( InManager, InInteractor, RecorderPathSettings, RecordingAsset, bReinitializeRecording)
156 Возвращает Recorder->IsSetup() ? Recorder : nullptr
```

<a id="sym-253422"></a>

## ULearningAgentsRecorder::SetupRecorder

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsRecorder.cpp, строка 159 · function

```
void ULearningAgentsRecorder::SetupRecorder(ULearningAgentsManager * & InManager,ULearningAgentsInteractor * & InInteractor,const FLearningAgentsRecorderPathSettings & RecorderPathSettings,ULearningAgentsRecording * RecordingAsset,bool bReinitializeRecording)
```

AST · строки 159–239

```
166 Если (IsSetup())
168   Вызывает UE_LOGF(LogLearning, Error, "%ls: Setup already performed!", *GetName())
169   Завершает вызов без значения
172 Если (!InManager)
174   Вызывает UE_LOGF(LogLearning, Error, "%ls: InManager is nullptr.", *GetName())
175   Завершает вызов без значения
178 Если (!InInteractor)
180   Вызывает UE_LOGF(LogLearning, Error, "%ls: InInteractor is nullptr.", *GetName())
181   Завершает вызов без значения
184 Если (!InInteractor->IsSetup())
186   Вызывает UE_LOGF(LogLearning, Error, "%ls: %ls's Setup must be run before it can be used.", *GetName(), *InInteractor->GetName())
187   Завершает вызов без значения
190 Записывает в Manager значение InManager
191 Записывает в Interactor значение InInteractor
193 Если (RecordingAsset)
195   Записывает в Recording значение RecordingAsset
197 Иначе
199   Объявляет — const FName UniqueName = MakeUniqueObjectName(this, ULearningAgentsRecording::StaticClass(), TEXT("Recording"), EUniqueObjectNameOptions::GloballyUnique);
200   Записывает в Recording значение NewObject<ULearningAgentsRecording>(this, UniqueName)
203 Если (bReinitializeRecording)
205   Вызывает Recording->ResetRecording()
208 Записывает в RecordingDirectory значение RecorderPathSettings.IntermediateRelativePath.Path / TEXT("LearningAgents") / RecorderPathSettings.RecordingsSubdirectory
212 Объявляет — const int32 ObservationCompatibilityHash = UE::Learning::Observation::GetSchemaObjectsCompatibilityHash(Interactor->GetObservationSchema()->ObservationSchema, Interactor->GetObservationSchemaElement().SchemaElement);
213 Объявляет — const int32 ActionCompatibilityHash = UE::Learning::Action::GetSchemaObjectsCompatibilityHash(Interactor->GetActionSchema()->ActionSchema, Interactor->GetActionSchemaElement().SchemaElement);
217 Вызывает RecordBuffers.Empty(Manager->GetMaxAgentNum())
218 Цикл — for (int32 RecordBufferIdx = 0; RecordBufferIdx < Manager->GetMaxAgentNum(); RecordBufferIdx++)
220   Вызывает RecordBuffers.Emplace( ObservationCompatibilityHash, ActionCompatibilityHash, Interactor->GetObservationSchema()->ObservationSchema, Interactor->GetObservationSchemaElement().SchemaElement, Interactor->GetActionSchema()->ActionSchema, Interactor->GetActionSchemaElement().SchemaElement)
229 Объявляет — FLearningAgentsSchema NewSchema = SaveSchemaConfig();
231 Если (bReinitializeRecording)
233   Вызывает Recording->AddSchema(Recording->NewSchemaName, NewSchema)
236 Записывает в bIsSetup значение true
238 Вызывает Manager->AddListener(this)
```

<a id="sym-253423"></a>

## ULearningAgentsRecorder::OnAgentsRemoved_Implementation

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsRecorder.cpp, строка 241 · function

```
void ULearningAgentsRecorder::OnAgentsRemoved_Implementation(const TArray<int32> & AgentIds)
```

AST · строки 241–262

```
243 Если (!IsSetup())
245   Вызывает UE_LOGF(LogLearning, Error, "%ls: Setup not complete.", *GetName())
246   Завершает вызов без значения
249 Перебор — for (const int32 AgentId : AgentIds)
251   Если (!RecordBuffers[AgentId].IsEmpty())
253     Объявляет — FLearningAgentsRecord& Record = Recording->Records.AddDefaulted_GetRef();
254     Записывает в Record.Blob значение NewObject<ULearningAgentsRecordBlob>(Recording)
255     Записывает в Record.SchemaName значение Recording->NewSchemaName
256     Вызывает Record.Tags.AddTag(Recording->NewTag)
258     Вызывает RecordBuffers[AgentId].CopyToRecord(Record)
259     Вызывает RecordBuffers[AgentId].Empty()
```

<a id="sym-253424"></a>

## ULearningAgentsRecorder::OnAgentsReset_Implementation

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsRecorder.cpp, строка 264 · function

```
void ULearningAgentsRecorder::OnAgentsReset_Implementation(const TArray<int32> & AgentIds)
```

AST · строки 264–285

```
266 Если (!IsSetup())
268   Вызывает UE_LOGF(LogLearning, Error, "%ls: Setup not complete.", *GetName())
269   Завершает вызов без значения
272 Перебор — for (const int32 AgentId : AgentIds)
274   Если (!RecordBuffers[AgentId].IsEmpty())
276     Объявляет — FLearningAgentsRecord& Record = Recording->Records.AddDefaulted_GetRef();
277     Записывает в Record.Blob значение NewObject<ULearningAgentsRecordBlob>(Recording)
278     Записывает в Record.SchemaName значение Recording->NewSchemaName
279     Вызывает Record.Tags.AddTag(Recording->NewTag)
281     Вызывает RecordBuffers[AgentId].CopyToRecord(Record)
282     Вызывает RecordBuffers[AgentId].Empty()
```

<a id="sym-253425"></a>

## ULearningAgentsRecorder::AddExperience

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsRecorder.cpp, строка 287 · function

```
void ULearningAgentsRecorder::AddExperience()
```

AST · строки 287–322

```
289 Если (!IsSetup())
291   Вызывает UE_LOGF(LogLearning, Error, "%ls: Setup not complete.", *GetName())
292   Завершает вызов без значения
295 Если (!IsRecording())
297   Вызывает UE_LOGF(LogLearning, Error, "%ls: Trying to add experience but we aren't currently recording. Call BeginRecording before AddExperience.", *GetName())
298   Завершает вызов без значения
301 Если (Manager->GetAgentNum() == 0)
303   Вызывает UE_LOGF(LogLearning, Warning, "%ls: No agents added to Manager.", *GetName())
306 Перебор — for (const int32 AgentId : Manager->GetAllAgentSet())
308   Если (Interactor->GetObservationIteration(AgentId) == 0 || Interactor->GetActionIteration(AgentId) == 0)
310     Вызывает UE_LOGF(LogLearning, Warning, "%ls: Agent with id %i has not made observations and taken actions so experience will not be recorded for it.", *GetName(), AgentId)
311     Переходит к следующей итерации — continue;
314   Если (Interactor->GetObservationIteration(AgentId) != Interactor->GetActionIteration(AgentId))
316     Вызывает UE_LOGF(LogLearning, Warning, "%ls: Agent with id %i does not have matching iteration numbers for observations and actions so experience will not be recorded for it.", *GetName(), AgentId)
317     Переходит к следующей итерации — continue;
320   Вызывает RecordBuffers[AgentId].Push(Interactor->GetObservationVectorsArrayView()[AgentId], Interactor->GetActionVectorsArrayView()[AgentId])
```

<a id="sym-253426"></a>

## ULearningAgentsRecorder::IsRecording

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsRecorder.cpp, строка 324 · function

```
bool ULearningAgentsRecorder::IsRecording() const
```

AST · строки 324–327

```
326 Возвращает bIsRecording
```

<a id="sym-253427"></a>

## ULearningAgentsRecorder::EndRecording

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsRecorder.cpp, строка 329 · function

```
void ULearningAgentsRecorder::EndRecording()
```

AST · строки 329–362

```
331 Если (!IsSetup())
333   Вызывает UE_LOGF(LogLearning, Error, "%ls: Setup not complete.", *GetName())
334   Завершает вызов без значения
337 Если (!IsRecording())
339   Вызывает UE_LOGF(LogLearning, Error, "%ls: Cannot end recording as we are not currently recording!", *GetName())
340   Завершает вызов без значения
345 Перебор — for (const int32 AgentId : Manager->GetAllAgentSet())
347   Если (!RecordBuffers[AgentId].IsEmpty())
349     Объявляет — FLearningAgentsRecord& Record = Recording->Records.AddDefaulted_GetRef();
350     Записывает в Record.Blob значение NewObject<ULearningAgentsRecordBlob>(Recording)
351     Записывает в Record.SchemaName значение Recording->NewSchemaName
352     Вызывает Record.Tags.AddTag(Recording->NewTag)
354     Вызывает RecordBuffers[AgentId].CopyToRecord(Record)
355     Вызывает RecordBuffers[AgentId].Empty()
359 Записывает в bIsRecording значение false
361 Вызывает OnRecordingEnd.Broadcast()
```

<a id="sym-253428"></a>

## ULearningAgentsRecorder::EndRecordingAndDiscard

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsRecorder.cpp, строка 364 · function

```
void ULearningAgentsRecorder::EndRecordingAndDiscard()
```

AST · строки 364–388

```
366 Если (!IsSetup())
368   Вызывает UE_LOGF(LogLearning, Error, "%ls: Setup not complete.", *GetName())
369   Завершает вызов без значения
372 Если (!IsRecording())
374   Вызывает UE_LOGF(LogLearning, Error, "%ls: Cannot end recording as we are not currently recording!", *GetName())
375   Завершает вызов без значения
380 Перебор — for (const int32 AgentId : Manager->GetAllAgentSet())
382   Вызывает RecordBuffers[AgentId].Empty()
385 Записывает в bIsRecording значение false
387 Вызывает OnRecordingEnd.Broadcast()
```

<a id="sym-253429"></a>

## ULearningAgentsRecorder::BeginRecording

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsRecorder.cpp, строка 390 · function

```
void ULearningAgentsRecorder::BeginRecording()
```

AST · строки 390–412

```
392 Если (!IsSetup())
394   Вызывает UE_LOGF(LogLearning, Error, "%ls: Setup not complete.", *GetName())
395   Завершает вызов без значения
398 Если (IsRecording())
400   Вызывает UE_LOGF(LogLearning, Error, "%ls: Cannot begin recording as we are already Recording!", *GetName())
401   Завершает вызов без значения
404 Перебор — for (const int32 AgentId : Manager->GetAllAgentSet())
406   Вызывает RecordBuffers[AgentId].Empty()
409 Записывает в bIsRecording значение true
411 Вызывает OnRecordingBegin.Broadcast()
```

<a id="sym-253430"></a>

## ULearningAgentsRecorder::GetRecordingAsset

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsRecorder.cpp, строка 414 · function

```
const ULearningAgentsRecording * ULearningAgentsRecorder::GetRecordingAsset() const
```

AST · строки 414–423

```
416 Если (!IsSetup())
418   Вызывает UE_LOGF(LogLearning, Error, "%ls: Setup not complete.", *GetName())
419   Возвращает nullptr
422 Возвращает Recording
```

<a id="sym-253431"></a>

## ULearningAgentsRecorder::GetInteractor

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsRecorder.cpp, строка 425 · function

```
ULearningAgentsInteractor * ULearningAgentsRecorder::GetInteractor() const
```

AST · строки 425–428

```
427 Возвращает Interactor
```

<a id="sym-253432"></a>

## ULearningAgentsRecorder::SaveSchemaConfig

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsRecorder.cpp, строка 430 · function

```
FLearningAgentsSchema ULearningAgentsRecorder::SaveSchemaConfig(const FString & FileName)
```

AST · строки 430–461

```
434 Объявляет — TSharedRef<FJsonObject> ConfigObject = MakeShared<FJsonObject>();
436 Объявляет — TSharedPtr<FJsonObject> ObservationJson = UE::Learning::Trainer::ConvertObservationSchemaToJSON( Interactor->GetObservationSchema()->ObservationSchema, Interactor->GetObservationSchemaElement().SchemaElement);
439 Вызывает ConfigObject->SetObjectField(TEXT("ObservationSchema"), ObservationJson)
441 Объявляет — TSharedPtr<FJsonObject> ActionJson = UE::Learning::Trainer::ConvertActionSchemaToJSON( Interactor->GetActionSchema()->ActionSchema, Interactor->GetActionSchemaElement().SchemaElement);
444 Вызывает ConfigObject->SetObjectField(TEXT("ActionSchema"), ActionJson)
446 Объявляет — FString ConfigString;
447 Объявляет — TSharedRef<TJsonWriter<>> JsonWriter = TJsonWriterFactory<>::Create(&ConfigString, 0);
448 Вызывает FJsonSerializer::Serialize(ConfigObject, JsonWriter, true)
450 Вызывает FFileHelper::SaveStringToFile(ConfigString, *(RecordingDirectory / FileName))
454 Объявляет — FLearningAgentsSchema NewSchema;
455 Объявляет — TSharedRef<TJsonWriter<>> ObservationWriter = TJsonWriterFactory<>::Create(&NewSchema.ObservationSchemaJson);
456 Вызывает FJsonSerializer::Serialize(ObservationJson.ToSharedRef(), ObservationWriter)
457 Объявляет — TSharedRef<TJsonWriter<>> ActionWriter = TJsonWriterFactory<>::Create(&NewSchema.ActionSchemaJson);
458 Вызывает FJsonSerializer::Serialize(ActionJson.ToSharedRef(), ActionWriter)
460 Возвращает NewSchema
```

<a id="sym-253433"></a>

## ULearningAgentsRecording::ULearningAgentsRecording

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsRecording.cpp, строка 21 · prototype

```
ULearningAgentsRecording::ULearningAgentsRecording()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-253434"></a>

## ULearningAgentsRecording::ULearningAgentsRecording

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsRecording.cpp, строка 22 · function

```
ULearningAgentsRecording::ULearningAgentsRecording(FVTableHelper & Helper)
```

AST · строки 22–22

```
22 Инициализирует — : Super(Helper)
22 Пустое тело функции.
```

<a id="sym-253435"></a>

## ULearningAgentsRecording::~ULearningAgentsRecording

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsRecording.cpp, строка 23 · prototype

```
ULearningAgentsRecording::~ULearningAgentsRecording()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-253436"></a>

## UE::Learning::Agents::Recording::GetMagicNumber

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsRecording.cpp, строка 31 · function

```
int32 UE::Learning::Agents::Recording::GetMagicNumber()
```

Границы Ctags · строки 31–34

```
33 Возвращает UE::Learning::Agents::Recording::Private::MagicNumber
```

<a id="sym-253437"></a>

## UE::Learning::Agents::Recording::GetVersionNumber

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsRecording.cpp, строка 36 · function

```
int32 UE::Learning::Agents::Recording::GetVersionNumber()
```

Границы Ctags · строки 36–39

```
38 Возвращает UE::Learning::Agents::Recording::Private::VersionNumber
```

<a id="sym-253438"></a>

## ULearningAgentsRecording::ResetRecording

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsRecording.cpp, строка 41 · function

```
void ULearningAgentsRecording::ResetRecording()
```

AST · строки 41–46

```
43 Вызывает Schemas.Empty()
44 Вызывает Records.Empty()
45 Вызывает ForceMarkDirty()
```

<a id="sym-253439"></a>

## ULearningAgentsRecording::AppendRecording

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsRecording.cpp, строка 48 · function

```
void ULearningAgentsRecording::AppendRecording()
```

Передаёт управление AppendRecordingFromFile с аргументами RecordingFile, NewSchemaName, NewTag. Сам вызов записан как отдельная инструкция.

AST · строки 48–51

```
50 Вызывает AppendRecordingFromFile(RecordingFile, NewSchemaName, NewTag)
```

<a id="sym-253440"></a>

## ULearningAgentsRecording::AppendAllRecordingsFromFolder

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsRecording.cpp, строка 53 · function

```
void ULearningAgentsRecording::AppendAllRecordingsFromFolder()
```

AST · строки 53–104

```
55 Если (RecordingFolder.Path.IsEmpty())
57   Вызывает UE_LOGF(LogLearning, Error, "%ls: RecordingFolder path is empty.", *GetName())
58   Завершает вызов без значения
61 Объявляет — IFileManager& FileManager = IFileManager::Get();
62 Объявляет — FString BasePathAbs = FPaths::ConvertRelativePathToFull(RecordingFolder.Path);
63 Вызывает FPaths::NormalizeDirectoryName(BasePathAbs)
65 Объявляет — TArray<FString> FileNames;
66 Вызывает FileManager.FindFilesRecursive(FileNames, *BasePathAbs, TEXT("*.record"), true, false)
68 Если (FileNames.Num() == 0)
70   Вызывает UE_LOGF(LogLearning, Warning, "%ls: No .record files found in folder: %ls", *GetName(), *BasePathAbs)
71   Завершает вызов без значения
74 Объявляет — TArray<FLearningAgentsRecord> RecordsFromDir;
76 Перебор — for (const FString& FileName : FileNames)
78   Если (!FileManager.FileExists(*FileName))
80     Вызывает UE_LOGF(LogLearning, Warning, "%ls: Skipping missing file discovered earlier: %ls", *GetName(), *FileName)
81     Переходит к следующей итерации — continue;
84   Объявляет — FFilePath FilePath;
85   Записывает в FilePath.FilePath значение FileName
87   Объявляет — TArray<FLearningAgentsRecord> RecordsFromFile;
88   Вызывает LoadRecordingFromFile(FilePath, NewSchemaName, NewTag, RecordsFromFile)
90   Если (!RecordsFromFile.IsEmpty())
92     Вызывает RecordsFromDir.Reserve(RecordsFromDir.Num() + RecordsFromFile.Num())
93     Вызывает RecordsFromDir.Append(MoveTemp(RecordsFromFile))
97 Если (!RecordsFromDir.IsEmpty())
99   Вызывает Records.Reserve(Records.Num() + RecordsFromDir.Num())
100   Вызывает Records.Append(MoveTemp(RecordsFromDir))
103 Вызывает ForceMarkDirty()
```

<a id="sym-253441"></a>

## ULearningAgentsRecording::AppendSchema

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsRecording.cpp, строка 106 · function

```
void ULearningAgentsRecording::AppendSchema()
```

Передаёт управление AppendSchemaFromFile с аргументами NewSchemaName, SchemaFile. Сам вызов записан как отдельная инструкция.

AST · строки 106–109

```
108 Вызывает AppendSchemaFromFile(NewSchemaName, SchemaFile)
```

<a id="sym-253442"></a>

## ULearningAgentsRecording::AppendSchemaFromFile

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsRecording.cpp, строка 111 · function

```
void ULearningAgentsRecording::AppendSchemaFromFile(const FName & SchemaName,const FFilePath & Schema)
```

AST · строки 111–144

```
113 Объявляет — FString FileString;
114 Если (FFileHelper::LoadFileToString(FileString, *Schema.FilePath))
116   Объявляет — TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(FileString);
117   Объявляет — TSharedPtr<FJsonObject> JsonObject;
118   Если (FJsonSerializer::Deserialize(Reader, JsonObject) && JsonObject.IsValid())
120     Объявляет — FLearningAgentsSchema NewSchema;
122     Объявляет — const TSharedPtr<FJsonObject>& ObservationJson = JsonObject->GetObjectField(TEXT("ObservationSchema"));
123     Объявляет — TSharedRef<TJsonWriter<>> ObservationWriter = TJsonWriterFactory<>::Create(&NewSchema.ObservationSchemaJson);
124     Вызывает FJsonSerializer::Serialize(ObservationJson.ToSharedRef(), ObservationWriter)
126     Объявляет — const TSharedPtr<FJsonObject>& ActionJson = JsonObject->GetObjectField(TEXT("ActionSchema"));
127     Объявляет — TSharedRef<TJsonWriter<>> ActionWriter = TJsonWriterFactory<>::Create(&NewSchema.ActionSchemaJson);
128     Вызывает FJsonSerializer::Serialize(ActionJson.ToSharedRef(), ActionWriter)
130     Вызывает AddSchema(SchemaName, NewSchema)
131     Вызывает ForceMarkDirty()
133   Иначе
135     Вызывает UE_LOGF(LogLearning, Error, "%ls: Failed to load schema. Failed to parse JSON from: \"%ls\"", *GetName(), *Schema.FilePath)
136     Завершает вызов без значения
139 Иначе
141   Вызывает UE_LOGF(LogLearning, Error, "%ls: Failed to load schema. File not found: \"%ls\"", *GetName(), *Schema.FilePath)
142   Завершает вызов без значения
```

<a id="sym-253443"></a>

## ULearningAgentsRecording::LoadRecordingFromFile

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsRecording.cpp, строка 146 · function

```
void ULearningAgentsRecording::LoadRecordingFromFile(const FFilePath & File,const FName & SchemaName,const FGameplayTag & Tag,TArray<FLearningAgentsRecord> & OutRecords)
```

AST · строки 146–210

```
148 Объявляет — TArray<uint8> RecordingData;
150 Если (FFileHelper::LoadFileToArray(RecordingData, *File.FilePath))
152   Если (RecordingData.Num() < sizeof(int32) * 3)
154     Вызывает UE_LOGF(LogLearning, Error, "%ls: Failed to load recording. Incorrect Format.", *GetName())
155     Завершает вызов без значения
158   Объявляет — int64 Offset = 0;
160   Объявляет — int32 MagicNumber;
161   Вызывает UE::Learning::DeserializeFromBytes(Offset, RecordingData, MagicNumber)
163   Если (MagicNumber != UE::Learning::Agents::Recording::Private::MagicNumber)
165     Вызывает UE_LOGF(LogLearning, Error, "%ls: Failed to load recording. Incorrect Magic Number.", *GetName())
166     Завершает вызов без значения
169   Объявляет — int32 VersionNumber;
170   Вызывает UE::Learning::DeserializeFromBytes(Offset, RecordingData, VersionNumber)
172   Если (VersionNumber != UE::Learning::Agents::Recording::Private::VersionNumber)
174     Вызывает UE_LOGF(LogLearning, Error, "%ls: Failed to load recording. Unsupported Version Number %i.", *GetName(), VersionNumber)
175     Завершает вызов без значения
178   Объявляет — int32 RecordNum;
179   Вызывает UE::Learning::DeserializeFromBytes(Offset, RecordingData, RecordNum)
180   Вызывает check(RecordNum > 0)
182   Вызывает OutRecords.Reset(RecordNum)
184   Цикл — for (int32 RecordIdx = 0; RecordIdx < RecordNum; RecordIdx++)
186     Объявляет — FLearningAgentsRecord Record;
187     Записывает в Record.Blob значение NewObject<ULearningAgentsRecordBlob>(this)
189     Вызывает UE::Learning::DeserializeFromBytes(Offset, RecordingData, Record.StepNum)
190     Вызывает UE::Learning::DeserializeFromBytes(Offset, RecordingData, Record.ObservationDimNum)
191     Вызывает UE::Learning::DeserializeFromBytes(Offset, RecordingData, Record.ActionDimNum)
192     Вызывает UE::Learning::DeserializeFromBytes(Offset, RecordingData, Record.ObservationCompatibilityHash)
193     Вызывает UE::Learning::DeserializeFromBytes(Offset, RecordingData, Record.ActionCompatibilityHash)
194     Вызывает UE::Learning::Array::DeserializeFromBytes32<2, float>(Offset, RecordingData, Record.Blob->ObservationData)
195     Вызывает UE::Learning::Array::DeserializeFromBytes32<2, float>(Offset, RecordingData, Record.Blob->ActionData)
197     Записывает в Record.Name значение FPaths::GetBaseFilename(File.FilePath)
198     Записывает в Record.SchemaName значение SchemaName
199     Вызывает Record.Tags.AddTag(Tag)
201     Вызывает OutRecords.Add(MoveTemp(Record))
204   Вызывает check(Offset == RecordingData.Num())
206 Иначе
208   Вызывает UE_LOGF(LogLearning, Error, "%ls: Failed to load recording. File not found: \"%ls\"", *GetName(), *File.FilePath)
```

<a id="sym-253444"></a>

## ULearningAgentsRecording::SaveRecordingToFile

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsRecording.cpp, строка 212 · function

```
void ULearningAgentsRecording::SaveRecordingToFile(const FFilePath & File) const
```

AST · строки 212–257

```
214 Объявляет — TArray<uint8> RecordingData;
216 Объявляет — int32 TotalByteNum = sizeof(int32) + // Magic Num sizeof(int32) + // Version Num sizeof(int32);
221 Цикл — for (int32 RecordIdx = 0; RecordIdx < Records.Num(); RecordIdx++)
223   Обновляет TotalByteNum операцией += с sizeof(int32) + // StepNum sizeof(int32) + // ObservationDimNum sizeof(int32) + // ActionDimNum sizeof(int32) + // ObservationCompatibilityHash sizeof(int32) + // ActionCompatibilityHash UE::Learning::Array::SerializationByteNum32<2, float>({ Records[RecordIdx].StepNum, Records[RecordIdx].ObservationDimNum }) + // Observations UE::Learning::Array::SerializationByteNum32<2, float>({ Records[RecordIdx].StepNum, Records[RecordIdx].ActionDimNum })
233 Вызывает RecordingData.SetNumUninitialized(TotalByteNum)
235 Объявляет — int64 Offset = 0;
236 Вызывает UE::Learning::SerializeToBytes(Offset, RecordingData, UE::Learning::Agents::Recording::Private::MagicNumber)
237 Вызывает UE::Learning::SerializeToBytes(Offset, RecordingData, UE::Learning::Agents::Recording::Private::VersionNumber)
238 Вызывает UE::Learning::SerializeToBytes(Offset, RecordingData, Records.Num())
240 Цикл — for (int32 RecordIdx = 0; RecordIdx < Records.Num(); RecordIdx++)
242   Вызывает UE::Learning::SerializeToBytes(Offset, RecordingData, Records[RecordIdx].StepNum)
243   Вызывает UE::Learning::SerializeToBytes(Offset, RecordingData, Records[RecordIdx].ObservationDimNum)
244   Вызывает UE::Learning::SerializeToBytes(Offset, RecordingData, Records[RecordIdx].ActionDimNum)
245   Вызывает UE::Learning::SerializeToBytes(Offset, RecordingData, Records[RecordIdx].ObservationCompatibilityHash)
246   Вызывает UE::Learning::SerializeToBytes(Offset, RecordingData, Records[RecordIdx].ActionCompatibilityHash)
247   Вызывает UE::Learning::Array::SerializeToBytes32<2, float>(Offset, RecordingData, { Records[RecordIdx].StepNum, Records[RecordIdx].ObservationDimNum }, Records[RecordIdx].Blob->ObservationData)
248   Вызывает UE::Learning::Array::SerializeToBytes32<2, float>(Offset, RecordingData, { Records[RecordIdx].StepNum, Records[RecordIdx].ActionDimNum }, Records[RecordIdx].Blob->ActionData)
251 Вызывает check(Offset == RecordingData.Num())
253 Если (!FFileHelper::SaveArrayToFile(RecordingData, *File.FilePath))
255   Вызывает UE_LOGF(LogLearning, Error, "%ls: Failed to save recording to file: \"%ls\"", *GetName(), *File.FilePath)
```

<a id="sym-253445"></a>

## ULearningAgentsRecording::AppendRecordingFromFile

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsRecording.cpp, строка 259 · function

```
void ULearningAgentsRecording::AppendRecordingFromFile(const FFilePath & File,const FName & SchemaName,const FGameplayTag & Tag)
```

AST · строки 259–269

```
261 Объявляет — TArray<FLearningAgentsRecord> RecordsFromFile;
262 Вызывает LoadRecordingFromFile(File, SchemaName, Tag, RecordsFromFile)
263 Если (!RecordsFromFile.IsEmpty())
265   Вызывает Records.Reserve(Records.Num() + RecordsFromFile.Num())
266   Вызывает Records.Append(MoveTemp(RecordsFromFile))
267   Вызывает ForceMarkDirty()
```

<a id="sym-253446"></a>

## ULearningAgentsRecording::LoadRecordingFromAsset

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsRecording.cpp, строка 271 · function

```
void ULearningAgentsRecording::LoadRecordingFromAsset(ULearningAgentsRecording * RecordingAsset)
```

AST · строки 271–287

```
273 Если (!RecordingAsset)
275   Вызывает UE_LOGF(LogLearning, Error, "%ls: Asset is nullptr.", *GetName())
276   Завершает вызов без значения
279 Если (RecordingAsset == this)
281   Вызывает UE_LOGF(LogLearning, Error, "%ls: Asset is same as the current recording.", *GetName())
282   Завершает вызов без значения
285 Записывает в Records значение RecordingAsset->Records
286 Вызывает ForceMarkDirty()
```

<a id="sym-253447"></a>

## ULearningAgentsRecording::SaveRecordingToAsset

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsRecording.cpp, строка 289 · function

```
void ULearningAgentsRecording::SaveRecordingToAsset(ULearningAgentsRecording * RecordingAsset)
```

AST · строки 289–305

```
291 Если (!RecordingAsset)
293   Вызывает UE_LOGF(LogLearning, Error, "%ls: Asset is nullptr.", *GetName())
294   Завершает вызов без значения
297 Если (RecordingAsset == this)
299   Вызывает UE_LOGF(LogLearning, Error, "%ls: Asset is same as the current recording.", *GetName())
300   Завершает вызов без значения
303 Записывает в RecordingAsset->Records значение Records
304 Вызывает RecordingAsset->ForceMarkDirty()
```

<a id="sym-253448"></a>

## ULearningAgentsRecording::AppendRecordingToAsset

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsRecording.cpp, строка 307 · function

```
void ULearningAgentsRecording::AppendRecordingToAsset(ULearningAgentsRecording * RecordingAsset)
```

AST · строки 307–323

```
309 Если (!RecordingAsset)
311   Вызывает UE_LOGF(LogLearning, Error, "%ls: Asset is invalid.", *GetName())
312   Завершает вызов без значения
315 Если (RecordingAsset == this)
317   Вызывает UE_LOGF(LogLearning, Error, "%ls: Asset is same as the current recording.", *GetName())
318   Завершает вызов без значения
321 Вызывает RecordingAsset->Records.Append(Records)
322 Вызывает RecordingAsset->ForceMarkDirty()
```

<a id="sym-253449"></a>

## ULearningAgentsRecording::GetRecordNum

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsRecording.cpp, строка 325 · function

```
int32 ULearningAgentsRecording::GetRecordNum() const
```

Возвращает результат Records.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 325–328

```
327 Возвращает Records.Num()
```

<a id="sym-253450"></a>

## ULearningAgentsRecording::GetRecordStepNum

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsRecording.cpp, строка 330 · function

```
int32 ULearningAgentsRecording::GetRecordStepNum(const int32 Record) const
```

AST · строки 330–339

```
332 Если (Record < 0 || Record >= Records.Num())
334   Вызывает UE_LOGF(LogLearning, Error, "%ls: Record out of range. Asked for record %i but recording only has %i records.", *GetName(), Record, Records.Num())
335   Возвращает 0
338 Возвращает Records[Record].StepNum
```

<a id="sym-253451"></a>

## ULearningAgentsRecording::GetObservationVector

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsRecording.cpp, строка 342 · function

```
void ULearningAgentsRecording::GetObservationVector(TArray<float> & OutObservationVector,int32 & OutObservationCompatibilityHash,const int32 Record,const int32 Step)
```

AST · строки 342–362

```
344 Если (Record < 0 || Record >= Records.Num())
346   Вызывает UE_LOGF(LogLearning, Error, "%ls: Record out of range. Asked for record %i but recording only has %i records.", *GetName(), Record, Records.Num())
347   Вызывает OutObservationVector.Empty()
348   Записывает в OutObservationCompatibilityHash значение 0
349   Завершает вызов без значения
352 Если (Step < 0 || Step >= Records[Record].StepNum)
354   Вызывает UE_LOGF(LogLearning, Error, "%ls: Step out of range. Asked for step %i but recording only has %i steps.", *GetName(), Step, Records[Record].StepNum)
355   Вызывает OutObservationVector.Empty()
356   Записывает в OutObservationCompatibilityHash значение 0
357   Завершает вызов без значения
360 Записывает в OutObservationVector значение MakeArrayView(Records[Record].Blob->ObservationData).Slice(Records[Record].ObservationDimNum * Step, Records[Record].ObservationDimNum)
361 Записывает в OutObservationCompatibilityHash значение Records[Record].ObservationCompatibilityHash
```

<a id="sym-253452"></a>

## ULearningAgentsRecording::GetActionVector

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsRecording.cpp, строка 364 · function

```
void ULearningAgentsRecording::GetActionVector(TArray<float> & OutActionVector,int32 & OutActionCompatibilityHash,const int32 Record,const int32 Step)
```

AST · строки 364–384

```
366 Если (Record < 0 || Record >= Records.Num())
368   Вызывает UE_LOGF(LogLearning, Error, "%ls: Record out of range. Asked for record %i but recording only has %i records.", *GetName(), Record, Records.Num())
369   Вызывает OutActionVector.Empty()
370   Записывает в OutActionCompatibilityHash значение 0
371   Завершает вызов без значения
374 Если (Step < 0 || Step >= Records[Record].StepNum)
376   Вызывает UE_LOGF(LogLearning, Error, "%ls: Step out of range. Asked for step %i but recording only has %i steps.", *GetName(), Step, Records[Record].StepNum)
377   Вызывает OutActionVector.Empty()
378   Записывает в OutActionCompatibilityHash значение 0
379   Завершает вызов без значения
382 Записывает в OutActionVector значение MakeArrayView(Records[Record].Blob->ActionData).Slice(Records[Record].ActionDimNum * Step, Records[Record].ActionDimNum)
383 Записывает в OutActionCompatibilityHash значение Records[Record].ActionCompatibilityHash
```

<a id="sym-253453"></a>

## ULearningAgentsRecording::BuildReplayBuffer

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsRecording.cpp, строка 386 · function

```
TUniquePtr<UE::Learning::FReplayBuffer> ULearningAgentsRecording::BuildReplayBuffer(const ULearningAgentsInteractor * Interactor,const FGameplayTag & RecordingFilterTag,bool bCheckObservationSchemaCompatibility,bool bCheckActionSchemaCompatibility) const
```

AST · строки 386–537

```
392 Объявляет — using namespace UE::Learning;
396 Объявляет — int32 TotalEpisodeNum = 0;
397 Объявляет — int32 TotalStepNum = 0;
398 Перебор — for (const FLearningAgentsRecord& Record : Records)
400   Если (RecordingFilterTag.IsValid() && !Record.Tags.HasTag(RecordingFilterTag))
402     Вызывает UE_LOGF(LogLearning, Log, "Skipping record %ls because its missing tag %ls.", *Record.Name, *RecordingFilterTag.ToString())
403     Переходит к следующей итерации — continue;
406   Если (!Schemas.Contains(Record.SchemaName))
408     Вызывает UE_LOGF(LogLearning, Error, "Schema name %ls not found in schema list. Is the schema added and are the names correct?", *Record.SchemaName.ToString())
409     Переходит к следующей итерации — continue;
412   Если (bCheckObservationSchemaCompatibility && !Trainer::IsObservationSchemaSubsetCompatible(Schemas[Record.SchemaName].ObservationSchemaJson, Interactor->GetObservationSchema()->ObservationSchema, Interactor->GetObservationSchemaElement().SchemaElement))
414     Вызывает UE_LOGF(LogLearning, Warning, "Record has incompatible observation schema.")
415     Переходит к следующей итерации — continue;
418   Если (bCheckActionSchemaCompatibility && !Trainer::IsActionSchemaSubsetCompatible(Schemas[Record.SchemaName].ActionSchemaJson, Interactor->GetActionSchema()->ActionSchema, Interactor->GetActionSchemaElement().SchemaElement))
420     Вызывает UE_LOGF(LogLearning, Warning, "Record has incompatible action schema.")
421     Переходит к следующей итерации — continue;
424   Операция — TotalEpisodeNum++
425   Обновляет TotalStepNum операцией += с Record.StepNum
428 Если (TotalStepNum == 0)
430   Вызывает UE_LOGF(LogLearning, Warning, "Recording contains no valid training data.")
431   Возвращает nullptr
436 Объявляет — const int32 ObservationNum = Interactor->GetObservationVectorSize();
437 Объявляет — const int32 ActionNum = Interactor->GetActionVectorSize();
441 Объявляет — TLearningArray<1, int32> RecordedEpisodeStarts;
442 Объявляет — TLearningArray<1, int32> RecordedEpisodeLengths;
443 Объявляет — TLearningArray<2, float> RecordedObservations;
444 Объявляет — TLearningArray<2, float> RecordedActions;
446 Вызывает RecordedEpisodeStarts.SetNumUninitialized({ TotalEpisodeNum })
447 Вызывает RecordedEpisodeLengths.SetNumUninitialized({ TotalEpisodeNum })
448 Вызывает RecordedObservations.SetNumUninitialized({ TotalStepNum, ObservationNum })
449 Вызывает RecordedActions.SetNumUninitialized({ TotalStepNum, ActionNum })
451 Объявляет — int32 EpisodeIdx = 0;
452 Объявляет — int32 StepIdx = 0;
453 Перебор — for (const FLearningAgentsRecord& Record : Records)
455   Если (RecordingFilterTag.IsValid() && !Record.Tags.HasTag(RecordingFilterTag))
457     Переходит к следующей итерации — continue;
460   Если (!Schemas.Contains(Record.SchemaName))
462     Переходит к следующей итерации — continue;
465   Объявляет — const bool bObservationSchemaSubsetCompatible = (!bCheckObservationSchemaCompatibility) || Trainer::IsObservationSchemaSubsetCompatible(Schemas[Record.SchemaName].ObservationSchemaJson, Interactor->GetObservationSchema()->ObservationSchema, Interactor->GetObservationSchemaElement().SchemaElement);
466   Объявляет — const bool bActionSchemaSubsetCompatible = (!bCheckActionSchemaCompatibility) || Trainer::IsActionSchemaSubsetCompatible(Schemas[Record.SchemaName].ActionSchemaJson, Interactor->GetActionSchema()->ActionSchema, Interactor->GetActionSchemaElement().SchemaElement);
468   Если (Record.ObservationDimNum == ObservationNum && Record.ActionDimNum == ActionNum)
470     Объявляет — TLearningArrayView<2, const float> ObservationsView(Record.Blob->ObservationData.GetData(), { Record.StepNum, Record.ObservationDimNum });
471     Объявляет — TLearningArrayView<2, const float> ActionsView(Record.Blob->ActionData.GetData(), { Record.StepNum, Record.ActionDimNum });
473     Записывает в RecordedEpisodeStarts[EpisodeIdx] значение StepIdx
474     Записывает в RecordedEpisodeLengths[EpisodeIdx] значение Record.StepNum
475     Вызывает Array::Copy(RecordedObservations.Slice(StepIdx, Record.StepNum), ObservationsView)
476     Вызывает Array::Copy(RecordedActions.Slice(StepIdx, Record.StepNum), ActionsView)
478   Иначе
478     Если (bObservationSchemaSubsetCompatible && bActionSchemaSubsetCompatible)
480       Объявляет — TLearningArrayView<2, const float> ObservationsView(Record.Blob->ObservationData.GetData(), { Record.StepNum, Record.ObservationDimNum });
481       Объявляет — TLearningArrayView<2, const float> ActionsView(Record.Blob->ActionData.GetData(), { Record.StepNum, Record.ActionDimNum });
483       Записывает в RecordedEpisodeStarts[EpisodeIdx] значение StepIdx
484       Записывает в RecordedEpisodeLengths[EpisodeIdx] значение Record.StepNum
486       Объявляет — TArray<int32> ObservationIndices = Trainer::ComputeObservationSchemaSubsetIndices( Schemas[Record.SchemaName].ObservationSchemaJson, Interactor->GetObservationSchema()->ObservationSchema, Interactor->GetObservationSchemaElement().SchemaElement);
488       Вызывает check(ObservationIndices.Num() == ObservationNum)
490       Цикл — for (int32 Step = 0; Step < Record.StepNum; Step++)
492         Цикл — for (int32 i = 0; i < ObservationIndices.Num(); i++)
494           Записывает в RecordedObservations[StepIdx + Step][i] значение ObservationsView[Step][ObservationIndices[i]]
498       Объявляет — TArray<int32> ActionIndices = Trainer::ComputeActionSchemaSubsetIndices( Schemas[Record.SchemaName].ActionSchemaJson, Interactor->GetActionSchema()->ActionSchema, Interactor->GetActionSchemaElement().SchemaElement);
500       Вызывает check(ActionIndices.Num() == ActionNum)
502       Цикл — for (int32 Step = 0; Step < Record.StepNum; Step++)
504         Цикл — for (int32 i = 0; i < ActionIndices.Num(); i++)
506           Записывает в RecordedActions[StepIdx + Step][i] значение ActionsView[Step][ActionIndices[i]]
510     Иначе
510       Переходит к следующей итерации — continue;
512   Операция — EpisodeIdx++
513   Обновляет StepIdx операцией += с Record.StepNum
516 Вызывает check(EpisodeIdx == TotalEpisodeNum)
517 Вызывает check(StepIdx == TotalStepNum)
519 Объявляет — const int32 ObservationSchemaId = 0;
520 Объявляет — const int32 ActionSchemaId = 0;
523 Объявляет — TUniquePtr<FReplayBuffer> ReplayBuffer = MakeUnique<FReplayBuffer>();
524 Вызывает ReplayBuffer->AddRecords( TotalEpisodeNum, TotalStepNum, ObservationSchemaId, ObservationNum, ActionSchemaId, ActionNum, RecordedEpisodeStarts, RecordedEpisodeLengths, RecordedObservations, RecordedActions)
536 Возвращает ReplayBuffer
```

<a id="sym-253454"></a>

## ULearningAgentsRecording::ForceMarkDirty

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsRecording.cpp, строка 539 · function

```
void ULearningAgentsRecording::ForceMarkDirty()
```

AST · строки 539–555

```
544 Если (UPackage* Package = GetPackage())
546   Объявляет — const bool bIsDirty = Package->IsDirty();
548   Если (!bIsDirty)
550     Вызывает Package->SetDirtyFlag(true)
553   Вызывает Package->PackageMarkedDirtyEvent.Broadcast(Package, bIsDirty)
```

<a id="sym-253455"></a>

## ULearningAgentsRecording::AddSchema

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsRecording.cpp, строка 557 · function

```
void ULearningAgentsRecording::AddSchema(const FName & SchemaName,FLearningAgentsSchema NewSchema)
```

Передаёт управление Schemas.Add с аргументами SchemaName, NewSchema. Сам вызов записан как отдельная инструкция.

AST · строки 557–560

```
559 Вызывает Schemas.Add(SchemaName, NewSchema)
```

<a id="sym-253456"></a>

## ULearningAgentsRewards::MakeReward

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsRewards.cpp, строка 14 · function

```
float ULearningAgentsRewards::MakeReward(const float RewardValue,const float RewardScale,const FName Tag,const bool bVisualLoggerEnabled,ULearningAgentsManagerListener * VisualLoggerListener,const int32 VisualLoggerAgentId,const FVector VisualLoggerLocation,const FLinearColor VisualLoggerColor)
```

AST · строки 14–44

```
24 Объявляет — const float Reward = RewardValue * RewardScale;
26 Ветка препроцессора — #if UE_LEARNING_AGENTS_ENABLE_VISUAL_LOG
27   Если (bVisualLoggerEnabled && VisualLoggerListener)
29     Объявляет — const ULearningAgentsVisualLoggerObject* VisualLoggerObject = VisualLoggerListener->GetOrAddVisualLoggerObject(Tag);
31     Вызывает UE_LEARNING_AGENTS_VLOG_STRING(VisualLoggerObject, LogLearning, Display, VisualLoggerLocation, VisualLoggerColor.ToFColor(true), TEXT("Listener: %s\nTag: %s\nAgent Id: % 3i\nValue: [% 6.1f]\nScale: [% 6.2f]\nReward: [% 6.2f]"), *VisualLoggerListener->GetName(), *Tag.ToString(), VisualLoggerAgentId, RewardValue, RewardScale, Reward)
43 Возвращает Reward
```

<a id="sym-253457"></a>

## ULearningAgentsRewards::MakeRewardOnCondition

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsRewards.cpp, строка 46 · function

```
float ULearningAgentsRewards::MakeRewardOnCondition(const bool bCondition,const float RewardScale,const FName Tag,const bool bVisualLoggerEnabled,ULearningAgentsManagerListener * VisualLoggerListener,const int32 VisualLoggerAgentId,const FVector VisualLoggerLocation,const FLinearColor VisualLoggerColor)
```

AST · строки 46–76

```
56 Объявляет — const float Reward = bCondition ? RewardScale : 0.0f;
58 Ветка препроцессора — #if UE_LEARNING_AGENTS_ENABLE_VISUAL_LOG
59   Если (bVisualLoggerEnabled && VisualLoggerListener)
61     Объявляет — const ULearningAgentsVisualLoggerObject* VisualLoggerObject = VisualLoggerListener->GetOrAddVisualLoggerObject(Tag);
63     Вызывает UE_LEARNING_AGENTS_VLOG_STRING(VisualLoggerObject, LogLearning, Display, VisualLoggerLocation, VisualLoggerColor.ToFColor(true), TEXT("Listener: %s\nTag: %s\nAgent Id: % 3i\nCondition: [%s]\nScale: [% 6.2f]\nReward: [% 6.2f]"), *VisualLoggerListener->GetName(), *Tag.ToString(), VisualLoggerAgentId, bCondition ? TEXT("true") : TEXT("false"), RewardScale, Reward)
75 Возвращает Reward
```

<a id="sym-253458"></a>

## ULearningAgentsRewards::MakeRewardFromLocationDifference

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsRewards.cpp, строка 78 · function

```
float ULearningAgentsRewards::MakeRewardFromLocationDifference(const FVector LocationA,const FVector LocationB,const float LocationScale,const float RewardScale,const FName Tag,const bool bVisualLoggerEnabled,ULearningAgentsManagerListener * VisualLoggerListener,const int32 VisualLoggerAgentId,const FVector VisualLoggerLocation,const FLinearColor VisualLoggerColor)
```

AST · строки 78–134

```
90 Объявляет — const float Distance = FVector::Dist(LocationA, LocationB);
91 Объявляет — const float Difference = Distance / FMath::Max(LocationScale, UE_SMALL_NUMBER);
92 Объявляет — const float Reward = Difference * RewardScale;
94 Ветка препроцессора — #if UE_LEARNING_AGENTS_ENABLE_VISUAL_LOG
95   Если (bVisualLoggerEnabled && VisualLoggerListener)
97     Объявляет — const ULearningAgentsVisualLoggerObject* VisualLoggerObject = VisualLoggerListener->GetOrAddVisualLoggerObject(Tag);
99     Вызывает UE_LEARNING_AGENTS_VLOG_LOCATION(VisualLoggerObject, LogLearning, Display, LocationA, 10, VisualLoggerColor.ToFColor(true), TEXT(""))
105     Вызывает UE_LEARNING_AGENTS_VLOG_SEGMENT(VisualLoggerObject, LogLearning, Display, LocationA, LocationB, VisualLoggerColor.ToFColor(true), TEXT(""))
111     Вызывает UE_LEARNING_AGENTS_VLOG_LOCATION(VisualLoggerObject, LogLearning, Display, LocationB, 10, VisualLoggerColor.ToFColor(true), TEXT(""))
117     Вызывает UE_LEARNING_AGENTS_VLOG_STRING(VisualLoggerObject, LogLearning, Display, VisualLoggerLocation, VisualLoggerColor.ToFColor(true), TEXT("Listener: %s\nTag: %s\nAgent Id: % 3i\nLocationA: [% 6.1f % 6.1f % 6.1f]\nLocationB: [% 6.1f % 6.1f % 6.1f]\nDistance: [% 6.2f]\nLocationScale: [% 6.2f]\nDifference: [% 6.2f]\nScale: [% 6.2f]\nReward: [% 6.2f]"), *VisualLoggerListener->GetName(), *Tag.ToString(), VisualLoggerAgentId, LocationA.X, LocationA.Y, LocationA.Z, LocationB.X, LocationB.Y, LocationB.Z, Distance, LocationScale, Difference, RewardScale, Reward)
133 Возвращает Reward
```

<a id="sym-253459"></a>

## ULearningAgentsRewards::MakeRewardOnLocationDifferenceBelowThreshold

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsRewards.cpp, строка 136 · function

```
float ULearningAgentsRewards::MakeRewardOnLocationDifferenceBelowThreshold(const FVector LocationA,const FVector LocationB,const float DistanceThreshold,const float RewardScale,const FName Tag,const bool bVisualLoggerEnabled,ULearningAgentsManagerListener * VisualLoggerListener,const int32 VisualLoggerAgentId,const FVector VisualLoggerLocation,const FLinearColor VisualLoggerColor)
```

AST · строки 136–192

```
148 Объявляет — const float Distance = FVector::Distance(LocationA, LocationB);
149 Объявляет — const bool bCondition = Distance < DistanceThreshold;
150 Объявляет — const float Reward = MakeRewardOnCondition(bCondition, RewardScale);
152 Ветка препроцессора — #if UE_LEARNING_AGENTS_ENABLE_VISUAL_LOG
153   Если (bVisualLoggerEnabled && VisualLoggerListener)
155     Объявляет — const ULearningAgentsVisualLoggerObject* VisualLoggerObject = VisualLoggerListener->GetOrAddVisualLoggerObject(Tag);
157     Вызывает UE_LEARNING_AGENTS_VLOG_LOCATION(VisualLoggerObject, LogLearning, Display, LocationA, 10, VisualLoggerColor.ToFColor(true), TEXT(""))
163     Вызывает UE_LEARNING_AGENTS_VLOG_SEGMENT(VisualLoggerObject, LogLearning, Display, LocationA, LocationB, VisualLoggerColor.ToFColor(true), TEXT(""))
169     Вызывает UE_LEARNING_AGENTS_VLOG_LOCATION(VisualLoggerObject, LogLearning, Display, LocationB, 10, VisualLoggerColor.ToFColor(true), TEXT(""))
175     Вызывает UE_LEARNING_AGENTS_VLOG_STRING(VisualLoggerObject, LogLearning, Display, VisualLoggerLocation, VisualLoggerColor.ToFColor(true), TEXT("Listener: %s\nTag: %s\nAgent Id: % 3i\nLocationA: [% 6.1f % 6.1f % 6.1f]\nLocationB: [% 6.1f % 6.1f % 6.1f]\nDistance: [% 6.2f]\nThreshold: [% 6.2f]\nCondition: [%s]\nScale: [% 6.2f]\nReward: [% 6.2f]"), *VisualLoggerListener->GetName(), *Tag.ToString(), VisualLoggerAgentId, LocationA.X, LocationA.Y, LocationA.Z, LocationB.X, LocationB.Y, LocationB.Z, Distance, DistanceThreshold, bCondition ? TEXT("true") : TEXT("false"), RewardScale, Reward)
191 Возвращает Reward
```

<a id="sym-253460"></a>

## ULearningAgentsRewards::MakeRewardOnLocationDifferenceAboveThreshold

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsRewards.cpp, строка 194 · function

```
float ULearningAgentsRewards::MakeRewardOnLocationDifferenceAboveThreshold(const FVector LocationA,const FVector LocationB,const float DistanceThreshold,const float RewardScale,const FName Tag,const bool bVisualLoggerEnabled,ULearningAgentsManagerListener * VisualLoggerListener,const int32 VisualLoggerAgentId,const FVector VisualLoggerLocation,const FLinearColor VisualLoggerColor)
```

AST · строки 194–250

```
206 Объявляет — const float Distance = FVector::Distance(LocationA, LocationB);
207 Объявляет — const bool bCondition = Distance > DistanceThreshold;
208 Объявляет — const float Reward = MakeRewardOnCondition(bCondition, RewardScale);
210 Ветка препроцессора — #if UE_LEARNING_AGENTS_ENABLE_VISUAL_LOG
211   Если (bVisualLoggerEnabled && VisualLoggerListener)
213     Объявляет — const ULearningAgentsVisualLoggerObject* VisualLoggerObject = VisualLoggerListener->GetOrAddVisualLoggerObject(Tag);
215     Вызывает UE_LEARNING_AGENTS_VLOG_LOCATION(VisualLoggerObject, LogLearning, Display, LocationA, 10, VisualLoggerColor.ToFColor(true), TEXT(""))
221     Вызывает UE_LEARNING_AGENTS_VLOG_SEGMENT(VisualLoggerObject, LogLearning, Display, LocationA, LocationB, VisualLoggerColor.ToFColor(true), TEXT(""))
227     Вызывает UE_LEARNING_AGENTS_VLOG_LOCATION(VisualLoggerObject, LogLearning, Display, LocationB, 10, VisualLoggerColor.ToFColor(true), TEXT(""))
233     Вызывает UE_LEARNING_AGENTS_VLOG_STRING(VisualLoggerObject, LogLearning, Display, VisualLoggerLocation, VisualLoggerColor.ToFColor(true), TEXT("Listener: %s\nTag: %s\nAgent Id: % 3i\nLocationA: [% 6.1f % 6.1f % 6.1f]\nLocationB: [% 6.1f % 6.1f % 6.1f]\nDistance: [% 6.2f]\nThreshold: [% 6.2f]\nCondition: [%s]\nScale: [% 6.2f]\nReward: [% 6.2f]"), *VisualLoggerListener->GetName(), *Tag.ToString(), VisualLoggerAgentId, LocationA.X, LocationA.Y, LocationA.Z, LocationB.X, LocationB.Y, LocationB.Z, Distance, DistanceThreshold, bCondition ? TEXT("true") : TEXT("false"), RewardScale, Reward)
249 Возвращает Reward
```

<a id="sym-253461"></a>

## ULearningAgentsRewards::MakeRewardFromLocationSimilarity

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsRewards.cpp, строка 252 · function

```
float ULearningAgentsRewards::MakeRewardFromLocationSimilarity(const FVector LocationA,const FVector LocationB,const float LocationScale,const float RewardScale,const FName Tag,const bool bVisualLoggerEnabled,ULearningAgentsManagerListener * VisualLoggerListener,const int32 VisualLoggerAgentId,const FVector VisualLoggerLocation,const FLinearColor VisualLoggerColor)
```

AST · строки 252–308

```
264 Объявляет — const float LocationDifference = FVector::Dist(LocationA, LocationB);
265 Объявляет — const float Similarity = FMath::InvExpApprox(FMath::Square(LocationDifference / FMath::Max(LocationScale, UE_SMALL_NUMBER)));
266 Объявляет — const float Reward = Similarity * RewardScale;
268 Ветка препроцессора — #if UE_LEARNING_AGENTS_ENABLE_VISUAL_LOG
269   Если (bVisualLoggerEnabled && VisualLoggerListener)
271     Объявляет — const ULearningAgentsVisualLoggerObject* VisualLoggerObject = VisualLoggerListener->GetOrAddVisualLoggerObject(Tag);
273     Вызывает UE_LEARNING_AGENTS_VLOG_LOCATION(VisualLoggerObject, LogLearning, Display, LocationA, 10, VisualLoggerColor.ToFColor(true), TEXT(""))
279     Вызывает UE_LEARNING_AGENTS_VLOG_SEGMENT(VisualLoggerObject, LogLearning, Display, LocationA, LocationB, VisualLoggerColor.ToFColor(true), TEXT(""))
285     Вызывает UE_LEARNING_AGENTS_VLOG_LOCATION(VisualLoggerObject, LogLearning, Display, LocationB, 10, VisualLoggerColor.ToFColor(true), TEXT(""))
291     Вызывает UE_LEARNING_AGENTS_VLOG_STRING(VisualLoggerObject, LogLearning, Display, VisualLoggerLocation, VisualLoggerColor.ToFColor(true), TEXT("Listener: %s\nTag: %s\nAgent Id: % 3i\nLocationA: [% 6.1f % 6.1f % 6.1f]\nLocationB: [% 6.1f % 6.1f % 6.1f]\nDifference: [% 6.2f]\nLocationScale: [% 6.2f]\nSimilarity: [% 6.2f]\nScale: [% 6.2f]\nReward: [% 6.2f]"), *VisualLoggerListener->GetName(), *Tag.ToString(), VisualLoggerAgentId, LocationA.X, LocationA.Y, LocationA.Z, LocationB.X, LocationB.Y, LocationB.Z, LocationDifference, LocationScale, Similarity, RewardScale, Reward)
307 Возвращает Reward
```

<a id="sym-253462"></a>

## ULearningAgentsRewards::MakeRewardFromAngleSimilarity

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsRewards.cpp, строка 310 · function

```
float ULearningAgentsRewards::MakeRewardFromAngleSimilarity(const float AngleA,const float AngleB,const float RewardScale,const FName Tag,const bool bVisualLoggerEnabled,ULearningAgentsManagerListener * VisualLoggerListener,const int32 VisualLoggerAgentId,const FVector VisualLoggerAngleLocationA,const FVector VisualLoggerAngleLocationB,const FVector VisualLoggerLocation,const FLinearColor VisualLoggerColor)
```

AST · строки 310–370

```
323 Объявляет — const float AngleDifference = FMath::FindDeltaAngleDegrees(AngleA, AngleB);
324 Объявляет — const float Similarity = 1.0f - FMath::Abs(AngleDifference) / 180.0f;
325 Объявляет — const float Reward = Similarity * RewardScale;
327 Ветка препроцессора — #if UE_LEARNING_AGENTS_ENABLE_VISUAL_LOG
328   Если (bVisualLoggerEnabled && VisualLoggerListener)
330     Объявляет — const ULearningAgentsVisualLoggerObject* VisualLoggerObject = VisualLoggerListener->GetOrAddVisualLoggerObject(Tag);
332     Вызывает UE_LEARNING_AGENTS_VLOG_ANGLE_DEGREES( VisualLoggerObject, LogLearning, Display, AngleA, 0.0f, VisualLoggerAngleLocationA, 5.0f, VisualLoggerColor.ToFColor(true), TEXT(""))
343     Вызывает UE_LEARNING_AGENTS_VLOG_ANGLE_DEGREES( VisualLoggerObject, LogLearning, Display, AngleB, 0.0f, VisualLoggerAngleLocationB, 5.0f, VisualLoggerColor.ToFColor(true), TEXT(""))
354     Вызывает UE_LEARNING_AGENTS_VLOG_STRING(VisualLoggerObject, LogLearning, Display, VisualLoggerLocation, VisualLoggerColor.ToFColor(true), TEXT("Listener: %s\nTag: %s\nAgent Id: % 3i\nAngleA [% 6.2f]\nAngleB [% 6.2f]\nDifference: [% 6.2f]\nSimilarity: [% 6.2f]\nScale: [% 6.2f]\nReward: [% 6.2f]"), *VisualLoggerListener->GetName(), *Tag.ToString(), VisualLoggerAgentId, AngleA, AngleB, AngleDifference, Similarity, RewardScale, Reward)
369 Возвращает Reward
```

<a id="sym-253463"></a>

## ULearningAgentsRewards::MakeRewardFromRotationSimilarityAsQuats

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsRewards.cpp, строка 372 · function

```
float ULearningAgentsRewards::MakeRewardFromRotationSimilarityAsQuats(const FQuat RotationA,const FQuat RotationB,const float RewardScale,const FName Tag,const bool bVisualLoggerEnabled,ULearningAgentsManagerListener * VisualLoggerListener,const int32 VisualLoggerAgentId,const FVector VisualLoggerRotationLocationA,const FVector VisualLoggerRotationLocationB,const FVector VisualLoggerLocation,const FLinearColor VisualLoggerColor)
```

AST · строки 372–430

```
385 Объявляет — FQuat Difference = RotationA.Inverse() * RotationB;
386 Вызывает Difference.EnforceShortestArcWith(FQuat::Identity)
387 Объявляет — const float AngleDifference = FMath::RadiansToDegrees(Difference.GetAngle());
388 Объявляет — const float Similarity = 1.0f - FMath::Abs(AngleDifference) / 180.0f;
389 Объявляет — const float Reward = Similarity * RewardScale;
391 Ветка препроцессора — #if UE_LEARNING_AGENTS_ENABLE_VISUAL_LOG
392   Если (bVisualLoggerEnabled && VisualLoggerListener)
394     Объявляет — const ULearningAgentsVisualLoggerObject* VisualLoggerObject = VisualLoggerListener->GetOrAddVisualLoggerObject(Tag);
396     Вызывает UE_LEARNING_AGENTS_VLOG_TRANSFORM( VisualLoggerObject, LogLearning, Display, VisualLoggerRotationLocationA, RotationA, VisualLoggerColor.ToFColor(true), TEXT(""))
405     Вызывает UE_LEARNING_AGENTS_VLOG_TRANSFORM( VisualLoggerObject, LogLearning, Display, VisualLoggerRotationLocationB, RotationB, VisualLoggerColor.ToFColor(true), TEXT(""))
414     Вызывает UE_LEARNING_AGENTS_VLOG_STRING(VisualLoggerObject, LogLearning, Display, VisualLoggerLocation, VisualLoggerColor.ToFColor(true), TEXT("Listener: %s\nTag: %s\nAgent Id: % 3i\nRotationA [% 6.2f % 6.2f % 6.2f % 6.2f]\nRotationB [% 6.2f % 6.2f % 6.2f % 6.2f]\nDifference: [% 6.2f]\nSimilarity: [% 6.2f]\nScale: [% 6.2f]\nReward: [% 6.2f]"), *VisualLoggerListener->GetName(), *Tag.ToString(), VisualLoggerAgentId, RotationA.X, RotationA.Y, RotationA.Z, RotationA.W, RotationB.X, RotationB.Y, RotationB.Z, RotationB.W, AngleDifference, Similarity, RewardScale, Reward)
429 Возвращает Reward
```

<a id="sym-253464"></a>

## ULearningAgentsRewards::MakeRewardFromRotationSimilarity

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsRewards.cpp, строка 432 · function

```
float ULearningAgentsRewards::MakeRewardFromRotationSimilarity(const FRotator RotationA,const FRotator RotationB,const float RewardScale,const FName Tag,const bool bVisualLoggerEnabled,ULearningAgentsManagerListener * VisualLoggerListener,const int32 VisualLoggerAgentId,const FVector VisualLoggerRotationLocationA,const FVector VisualLoggerRotationLocationB,const FVector VisualLoggerLocation,const FLinearColor VisualLoggerColor)
```

AST · строки 432–457

```
445 Возвращает MakeRewardFromRotationSimilarityAsQuats( RotationA.Quaternion(), RotationB.Quaternion(), RewardScale, Tag, bVisualLoggerEnabled, VisualLoggerListener, VisualLoggerAgentId, VisualLoggerRotationLocationA, VisualLoggerRotationLocationB, VisualLoggerLocation, VisualLoggerColor)
```

<a id="sym-253465"></a>

## ULearningAgentsRewards::MakeRewardFromDirectionSimilarity

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsRewards.cpp, строка 459 · function

```
float ULearningAgentsRewards::MakeRewardFromDirectionSimilarity(const FVector DirectionA,const FVector DirectionB,const float RewardScale,const FName Tag,const bool bVisualLoggerEnabled,ULearningAgentsManagerListener * VisualLoggerListener,const int32 VisualLoggerAgentId,const FVector VisualLoggerDirectionLocationA,const FVector VisualLoggerDirectionLocationB,const FVector VisualLoggerLocation,const float VisualLoggerArrowLength,const FLinearColor VisualLoggerColor)
```

AST · строки 459–516

```
473 Объявляет — const float AngleDifference = FMath::RadiansToDegrees(FMath::Acos(DirectionA.GetSafeNormal(UE_SMALL_NUMBER, FVector::ForwardVector).Dot(DirectionB.GetSafeNormal(UE_SMALL_NUMBER, FVector::ForwardVector))));
474 Объявляет — const float Similarity = 1.0f - FMath::Abs(AngleDifference) / 180.0f;
475 Объявляет — const float Reward = Similarity * RewardScale;
477 Ветка препроцессора — #if UE_LEARNING_AGENTS_ENABLE_VISUAL_LOG
478   Если (bVisualLoggerEnabled && VisualLoggerListener)
480     Объявляет — const ULearningAgentsVisualLoggerObject* VisualLoggerObject = VisualLoggerListener->GetOrAddVisualLoggerObject(Tag);
482     Вызывает UE_LEARNING_AGENTS_VLOG_ARROW( VisualLoggerObject, LogLearning, Display, VisualLoggerDirectionLocationA, VisualLoggerDirectionLocationA + VisualLoggerArrowLength * DirectionA, VisualLoggerColor.ToFColor(true), TEXT(""))
491     Вызывает UE_LEARNING_AGENTS_VLOG_ARROW( VisualLoggerObject, LogLearning, Display, VisualLoggerDirectionLocationB, VisualLoggerDirectionLocationB + VisualLoggerArrowLength * DirectionB, VisualLoggerColor.ToFColor(true), TEXT(""))
500     Вызывает UE_LEARNING_AGENTS_VLOG_STRING(VisualLoggerObject, LogLearning, Display, VisualLoggerLocation, VisualLoggerColor.ToFColor(true), TEXT("Listener: %s\nTag: %s\nAgent Id: % 3i\nDirectionA [% 6.2f % 6.2f % 6.2f]\nDirectionB [% 6.2f % 6.2f % 6.2f]\nDifference: [% 6.2f]\nSimilarity: [% 6.2f]\nScale: [% 6.2f]\nReward: [% 6.2f]"), *VisualLoggerListener->GetName(), *Tag.ToString(), VisualLoggerAgentId, DirectionA.X, DirectionA.Y, DirectionA.Z, DirectionB.X, DirectionB.Y, DirectionB.Z, AngleDifference, Similarity, RewardScale, Reward)
515 Возвращает Reward
```

<a id="sym-253466"></a>

## ULearningAgentsRewards::MakeRewardFromVelocityAlongSpline

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsRewards.cpp, строка 520 · function

```
float ULearningAgentsRewards::MakeRewardFromVelocityAlongSpline(const USplineComponent * SplineComponent,const FVector Location,const FVector Velocity,const float VelocityScale,const float RewardScale,const float FiniteDifferenceDelta,const FName Tag,const bool bVisualLoggerEnabled,ULearningAgentsManagerListener * VisualLoggerListener,const int32 VisualLoggerAgentId,const FVector VisualLoggerLocation,const FLinearColor VisualLoggerColor)
```

AST · строки 520–604

```
534 Если (!SplineComponent)
536   Вызывает UE_LOGF(LogLearning, Error, "MakeRewardFromVelocityAlongSpline: SplineComponent is nullptr.")
537   Возвращает 0.0f
540 Объявляет — float FiniteDiff = FiniteDifferenceDelta;
542 Если (FiniteDiff < UE_KINDA_SMALL_NUMBER)
544   Вызывает UE_LOGF(LogLearning, Warning, "MakeRewardFromVelocityAlongSpline: FiniteDifferenceDelta is too small (%6.4f). Clamping to %6.4f.", FiniteDifferenceDelta, UE_KINDA_SMALL_NUMBER)
545   Записывает в FiniteDiff значение UE_KINDA_SMALL_NUMBER
548 Объявляет — const float RawDistance0 = SplineComponent->GetDistanceAlongSplineAtLocation(Location, ESplineCoordinateSpace::World);
549 Объявляет — const float RawDistance1 = SplineComponent->GetDistanceAlongSplineAtLocation(Location + FiniteDiff * Velocity.GetSafeNormal(), ESplineCoordinateSpace::World);
551 Объявляет — float Distance0 = RawDistance0, Distance1 = RawDistance1;
553 Если (SplineComponent->IsClosedLoop())
555   Объявляет — const float SplineDistance = SplineComponent->GetSplineLength();
557   Если (FMath::Abs(Distance0 - (Distance1 + SplineDistance)) < FMath::Abs(Distance0 - Distance1))
559     Записывает в Distance1 значение Distance1 + SplineDistance
561   Иначе
561     Если (FMath::Abs((Distance0 + SplineDistance) - Distance1) < FMath::Abs(Distance0 - Distance1))
563       Записывает в Distance0 значение Distance0 + SplineDistance
567 Объявляет — const float SplineVelocity = ((Distance1 - Distance0) / FiniteDiff) * Velocity.Length();
568 Объявляет — const float Reward = RewardScale * (SplineVelocity / FMath::Max(VelocityScale, UE_SMALL_NUMBER));
570 Ветка препроцессора — #if UE_LEARNING_AGENTS_ENABLE_VISUAL_LOG
571   Если (bVisualLoggerEnabled && VisualLoggerListener)
573     Объявляет — const FVector SplineLocation0 = SplineComponent->GetLocationAtDistanceAlongSpline(RawDistance0, ESplineCoordinateSpace::World);
574     Объявляет — const FVector SplineLocation1 = SplineComponent->GetLocationAtDistanceAlongSpline(RawDistance1, ESplineCoordinateSpace::World);
575     Объявляет — const FVector SplineVelocityDirection = (SplineLocation1 - SplineLocation0).GetSafeNormal(UE_SMALL_NUMBER, FVector::ForwardVector);
577     Объявляет — const ULearningAgentsVisualLoggerObject* VisualLoggerObject = VisualLoggerListener->GetOrAddVisualLoggerObject(Tag);
579     Вызывает UE_LEARNING_AGENTS_VLOG_ARROW( VisualLoggerObject, LogLearning, Display, SplineLocation0, SplineLocation0 + FMath::Abs(SplineVelocity) * SplineVelocityDirection, VisualLoggerColor.ToFColor(true), TEXT(""))
588     Вызывает UE_LEARNING_AGENTS_VLOG_STRING(VisualLoggerObject, LogLearning, Display, VisualLoggerLocation, VisualLoggerColor.ToFColor(true), TEXT("Listener: %s\nTag: %s\nAgent Id: % 3i\nLocation [% 6.2f % 6.2f % 6.2f]\nVelocity [% 6.2f % 6.2f % 6.2f]\nVelocity Along Spline: [% 6.2f]\nVelocity Scale: [% 6.2f]\nScale: [% 6.2f]\nReward: [% 6.2f]"), *VisualLoggerListener->GetName(), *Tag.ToString(), VisualLoggerAgentId, Location.X, Location.Y, Location.Z, Velocity.X, Velocity.Y, Velocity.Z, SplineVelocity, VelocityScale, RewardScale, Reward)
603 Возвращает Reward
```

<a id="sym-253467"></a>

## UE::Learning::Agents::GetLearningAgentsTrainingDevice

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsTrainer.cpp, строка 21 · function

```
ELearningAgentsTrainingDevice UE::Learning::Agents::GetLearningAgentsTrainingDevice(const ETrainerDevice Device)
```

AST · строки 21–29

```
23 Выбор ветви — switch (Device)
25   Ветка ETrainerDevice::CPU
25     Возвращает ELearningAgentsTrainingDevice::CPU
26   Ветка ETrainerDevice::GPU
26     Возвращает ELearningAgentsTrainingDevice::GPU
27   Ветка default
27     Вызывает UE_LOGF(LogLearning, Error, "Unknown Trainer Device.")
27     Возвращает ELearningAgentsTrainingDevice::CPU
```

<a id="sym-253468"></a>

## UE::Learning::Agents::GetTrainingDevice

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsTrainer.cpp, строка 31 · function

```
ETrainerDevice UE::Learning::Agents::GetTrainingDevice(const ELearningAgentsTrainingDevice Device)
```

AST · строки 31–39

```
33 Выбор ветви — switch (Device)
35   Ветка ELearningAgentsTrainingDevice::CPU
35     Возвращает ETrainerDevice::CPU
36   Ветка ELearningAgentsTrainingDevice::GPU
36     Возвращает ETrainerDevice::GPU
37   Ветка default
37     Вызывает UE_LOGF(LogLearning, Error, "Unknown Trainer Device.")
37     Возвращает ETrainerDevice::CPU
```

<a id="sym-253469"></a>

## UE::Learning::Agents::ApplyGameSettings

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsTrainer.cpp, строка 41 · function

```
void UE::Learning::Agents::ApplyGameSettings(const FLearningAgentsTrainingGameSettings & Settings,const UWorld * World,FGameSettingsState & OutGameSettingsState)
```

AST · строки 41–127

```
45 Записывает в OutGameSettingsState.bFixedTimestepUsed значение FApp::UseFixedTimeStep()
46 Записывает в OutGameSettingsState.FixedTimeStepDeltaTime значение FApp::GetFixedDeltaTime()
48 Объявляет — UGameUserSettings* GameSettings = UGameUserSettings::GetGameUserSettings();
49 Если (GameSettings)
51   Записывает в OutGameSettingsState.bVSyncEnabled значение GameSettings->IsVSyncEnabled()
54 Объявляет — UPhysicsSettings* PhysicsSettings = UPhysicsSettings::Get();
55 Если (PhysicsSettings)
57   Записывает в OutGameSettingsState.MaxPhysicsStep значение PhysicsSettings->MaxPhysicsDeltaTime
60 Объявляет — IConsoleVariable* MaxFPSCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("t.MaxFPS"));
61 Если (MaxFPSCVar)
63   Записывает в OutGameSettingsState.MaxFPS значение MaxFPSCVar->GetInt()
66 Объявляет — UGameViewportClient* ViewportClient = World ? World->GetGameViewport() : nullptr;
67 Если (ViewportClient)
69   Записывает в OutGameSettingsState.ViewModeIndex значение ViewportClient->ViewModeIndex
72 Ветка препроцессора — #if WITH_EDITOR
73   Объявляет — UEditorPerformanceSettings* EditorPerformanceSettings = GetMutableDefault<UEditorPerformanceSettings>();
74   Если (EditorPerformanceSettings)
76     Записывает в OutGameSettingsState.bUseLessCPUInTheBackground значение EditorPerformanceSettings->bThrottleCPUWhenNotForeground
77     Записывает в OutGameSettingsState.bEditorVSyncEnabled значение EditorPerformanceSettings->bEnableVSync
83 Вызывает FApp::SetUseFixedTimeStep(Settings.bUseFixedTimeStep)
85 Если (Settings.FixedTimeStepFrequency > UE_SMALL_NUMBER)
87   Вызывает FApp::SetFixedDeltaTime(1.0f / Settings.FixedTimeStepFrequency)
88   Если (Settings.bSetMaxPhysicsStepToFixedTimeStep && PhysicsSettings)
90     Записывает в PhysicsSettings->MaxPhysicsDeltaTime значение 1.0f / Settings.FixedTimeStepFrequency
93 Иначе
95   Вызывает UE_LOGF(LogLearning, Warning, "Provided invalid FixedTimeStepFrequency: %0.5f", Settings.FixedTimeStepFrequency)
98 Если (Settings.bDisableMaxFPS && MaxFPSCVar)
100   Вызывает MaxFPSCVar->Set(0)
103 Если (Settings.bDisableVSync && GameSettings)
105   Вызывает GameSettings->SetVSyncEnabled(false)
106   Вызывает GameSettings->ApplySettings(false)
109 Если (Settings.bUseUnlitViewportRendering && ViewportClient)
111   Записывает в ViewportClient->ViewModeIndex значение EViewModeIndex::VMI_Unlit
114 Ветка препроцессора — #if WITH_EDITOR
115   Если (Settings.bDisableUseLessCPUInTheBackground && EditorPerformanceSettings)
117     Записывает в EditorPerformanceSettings->bThrottleCPUWhenNotForeground значение false
118     Вызывает EditorPerformanceSettings->PostEditChange()
121   Если (Settings.bDisableEditorVSync && EditorPerformanceSettings)
123     Записывает в EditorPerformanceSettings->bEnableVSync значение false
124     Вызывает EditorPerformanceSettings->PostEditChange()
```

<a id="sym-253470"></a>

## UE::Learning::Agents::RevertGameSettings

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsTrainer.cpp, строка 129 · function

```
void UE::Learning::Agents::RevertGameSettings(const FGameSettingsState & Settings,const UWorld * World)
```

AST · строки 129–167

```
131 Вызывает FApp::SetUseFixedTimeStep(Settings.bFixedTimestepUsed)
132 Вызывает FApp::SetFixedDeltaTime(Settings.FixedTimeStepDeltaTime)
133 Объявляет — UGameUserSettings* GameSettings = UGameUserSettings::GetGameUserSettings();
134 Если (GameSettings)
136   Вызывает GameSettings->SetVSyncEnabled(Settings.bVSyncEnabled)
137   Вызывает GameSettings->ApplySettings(true)
140 Объявляет — UPhysicsSettings* PhysicsSettings = UPhysicsSettings::Get();
141 Если (PhysicsSettings)
143   Записывает в PhysicsSettings->MaxPhysicsDeltaTime значение Settings.MaxPhysicsStep
146 Объявляет — IConsoleVariable* MaxFPSCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("t.MaxFPS"));
147 Если (MaxFPSCVar)
149   Вызывает MaxFPSCVar->Set(Settings.MaxFPS)
152 Объявляет — UGameViewportClient* ViewportClient = World ? World->GetGameViewport() : nullptr;
153 Если (ViewportClient)
155   Записывает в ViewportClient->ViewModeIndex значение Settings.ViewModeIndex
158 Ветка препроцессора — #if WITH_EDITOR
159   Объявляет — UEditorPerformanceSettings* EditorPerformanceSettings = GetMutableDefault<UEditorPerformanceSettings>();
160   Если (EditorPerformanceSettings)
162     Записывает в EditorPerformanceSettings->bThrottleCPUWhenNotForeground значение Settings.bUseLessCPUInTheBackground
163     Записывает в EditorPerformanceSettings->bEnableVSync значение Settings.bEditorVSyncEnabled
164     Вызывает EditorPerformanceSettings->PostEditChange()
```

<a id="sym-253471"></a>

## FLearningAgentsTrainerProcessSettings::FLearningAgentsTrainerProcessSettings

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsTrainer.cpp, строка 170 · function

```
FLearningAgentsTrainerProcessSettings::FLearningAgentsTrainerProcessSettings()
```

AST · строки 170–174

```
172 Записывает в EditorEngineRelativePath.Path значение FPaths::EngineDir()
173 Записывает в EditorIntermediateRelativePath.Path значение FPaths::ProjectIntermediateDir()
```

<a id="sym-253472"></a>

## FLearningAgentsTrainerProcessSettings::GetEditorEnginePath

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsTrainer.cpp, строка 176 · function

```
FString FLearningAgentsTrainerProcessSettings::GetEditorEnginePath() const
```

AST · строки 176–196

```
178 Объявляет — FString CmdLineEnginePath;
179 Объявляет — bool bEnginePathOverridden = FParse::Value(FCommandLine::Get(), TEXT("LearningAgentsEnginePath="), CmdLineEnginePath);
180 Если (bEnginePathOverridden)
182   Вызывает UE_LOGF(LogLearning, Display, "Overriding Engine Path with value from the cmdline: %ls", *CmdLineEnginePath)
183   Возвращает CmdLineEnginePath
186 Ветка препроцессора — #if WITH_EDITOR
187   Возвращает EditorEngineRelativePath.Path
188   Ветка препроцессора — #else
189     Если (NonEditorEngineRelativePath.IsEmpty())
191       Вызывает UE_LOGF(LogLearning, Warning, "GetEditorEnginePath: NonEditorEngineRelativePath not set")
194     Возвращает NonEditorEngineRelativePath
```

<a id="sym-253473"></a>

## FLearningAgentsTrainerProcessSettings::GetIntermediatePath

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsTrainer.cpp, строка 198 · function

```
FString FLearningAgentsTrainerProcessSettings::GetIntermediatePath() const
```

AST · строки 198–218

```
200 Объявляет — FString CmdLineIntermediatePath;
201 Объявляет — bool bIntermediatePathOverridden = FParse::Value(FCommandLine::Get(), TEXT("LearningAgentsIntermediatePath="), CmdLineIntermediatePath);
202 Если (bIntermediatePathOverridden)
204   Вызывает UE_LOGF(LogLearning, Display, "Overriding Intermediate Path with value from the cmdline: %ls", *CmdLineIntermediatePath)
205   Возвращает CmdLineIntermediatePath
208 Ветка препроцессора — #if WITH_EDITOR
209   Возвращает EditorIntermediateRelativePath.Path
210   Ветка препроцессора — #else
211     Если (NonEditorIntermediateRelativePath.IsEmpty())
213       Вызывает UE_LOGF(LogLearning, Warning, "GetIntermediatePath: NonEditorIntermediateRelativePath not set")
216     Возвращает NonEditorIntermediateRelativePath
```

<a id="sym-253474"></a>

## FLearningAgentsTrainerProcessSettings::GetCustomTrainerModulePath

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsTrainer.cpp, строка 220 · function

```
FString FLearningAgentsTrainerProcessSettings::GetCustomTrainerModulePath() const
```

AST · строки 220–240

```
222 Объявляет — FString CmdLineCustomTrainerPath;
223 Объявляет — bool bCustomTrainerPathOverridden = FParse::Value(FCommandLine::Get(), TEXT("LearningAgentsCustomTrainerPath="), CmdLineCustomTrainerPath);
224 Если (bCustomTrainerPathOverridden)
226   Вызывает UE_LOGF(LogLearning, Display, "Overriding Custom Trainer Module Path with value from the cmdline: %ls", *CmdLineCustomTrainerPath)
227   Возвращает CmdLineCustomTrainerPath
230 Ветка препроцессора — #if WITH_EDITOR
231   Возвращает CustomTrainerModulePath.Path
232   Ветка препроцессора — #else
233     Если (NonEditorCustomTrainerModulePath.IsEmpty())
235       Вызывает UE_LOGF(LogLearning, Warning, "GetCustomTrainerModulePath: NonEditorCustomTrainerModulePath not set")
238     Возвращает NonEditorCustomTrainerModulePath
```

<a id="sym-253475"></a>

## FLearningAgentsTrainerProcessSettings::GetNneCpuContentPath

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsTrainer.cpp, строка 242 · function

```
FString FLearningAgentsTrainerProcessSettings::GetNneCpuContentPath() const
```

AST · строки 242–259

```
244 Объявляет — FString CmdLineNneCpuPath;
245 Если (FParse::Value(FCommandLine::Get(), TEXT("LearningAgentsNneCpuPath="), CmdLineNneCpuPath))
247   Вызывает UE_LOGF(LogLearning, Display, "Overriding NNE CPU Path with value from the cmdline: %ls", *CmdLineNneCpuPath)
248   Возвращает CmdLineNneCpuPath
251 Объявляет — TSharedPtr<IPlugin> NNERuntimeBasicCpuPlugin = IPluginManager::Get().FindEnabledPlugin(TEXT("NNERuntimeBasicCpu"));
252 Если (NNERuntimeBasicCpuPlugin.IsValid())
254   Возвращает FPaths::Combine(NNERuntimeBasicCpuPlugin->GetContentDir(), TEXT("Python"))
257 Вызывает UE_LOGF(LogLearning, Error, "GetNneCpuContentPath: NNERuntimeBasicCpu plugin not found")
258 Возвращает FString()
```

<a id="sym-253476"></a>

## FLearningAgentsTrainingModule::StartupModule

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsTraining.cpp, строка 5 · function

```
void FLearningAgentsTrainingModule::StartupModule()
```

AST · строки 5–8

```
6 Пустое тело функции.
```

<a id="sym-253477"></a>

## FLearningAgentsTrainingModule::ShutdownModule

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsTraining.cpp, строка 10 · function

```
void FLearningAgentsTrainingModule::ShutdownModule()
```

AST · строки 10–14

```
11 Пустое тело функции.
```

<a id="sym-253478"></a>

## ULearningAgentsTrainingEnvironment::ULearningAgentsTrainingEnvironment

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsTrainingEnvironment.cpp, строка 11 · function

```
ULearningAgentsTrainingEnvironment::ULearningAgentsTrainingEnvironment()
```

AST · строки 11–11

```
11 Инициализирует — : Super(FObjectInitializer::Get())
11 Пустое тело функции.
```

<a id="sym-253479"></a>

## ULearningAgentsTrainingEnvironment::ULearningAgentsTrainingEnvironment

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsTrainingEnvironment.cpp, строка 12 · function

```
ULearningAgentsTrainingEnvironment::ULearningAgentsTrainingEnvironment(FVTableHelper & Helper)
```

AST · строки 12–12

```
12 Инициализирует — : Super(Helper)
12 Пустое тело функции.
```

<a id="sym-253480"></a>

## ULearningAgentsTrainingEnvironment::~ULearningAgentsTrainingEnvironment

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsTrainingEnvironment.cpp, строка 13 · prototype

```
ULearningAgentsTrainingEnvironment::~ULearningAgentsTrainingEnvironment()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-253481"></a>

## ULearningAgentsTrainingEnvironment::MakeTrainingEnvironment

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsTrainingEnvironment.cpp, строка 15 · function

```
ULearningAgentsTrainingEnvironment * ULearningAgentsTrainingEnvironment::MakeTrainingEnvironment(ULearningAgentsManager * & InManager,TSubclassOf<ULearningAgentsTrainingEnvironment> Class,const FName Name)
```

AST · строки 15–40

```
20 Если (!InManager)
22   Вызывает UE_LOGF(LogLearning, Error, "MakeTrainer: InManager is nullptr.")
23   Возвращает nullptr
26 Если (!Class)
28   Вызывает UE_LOGF(LogLearning, Error, "MakeTrainer: Class is nullptr.")
29   Возвращает nullptr
32 Объявляет — const FName UniqueName = MakeUniqueObjectName(InManager, Class, Name, EUniqueObjectNameOptions::GloballyUnique);
34 Объявляет — ULearningAgentsTrainingEnvironment* TrainingEnvironment = NewObject<ULearningAgentsTrainingEnvironment>(InManager, Class, UniqueName);
35 Если (!TrainingEnvironment)
35   Возвращает nullptr
37 Вызывает TrainingEnvironment->SetupTrainingEnvironment(InManager)
39 Возвращает TrainingEnvironment->IsSetup() ? TrainingEnvironment : nullptr
```

<a id="sym-253482"></a>

## ULearningAgentsTrainingEnvironment::SetupTrainingEnvironment

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsTrainingEnvironment.cpp, строка 42 · function

```
void ULearningAgentsTrainingEnvironment::SetupTrainingEnvironment(ULearningAgentsManager * & InManager)
```

AST · строки 42–83

```
44 Если (IsSetup())
46   Вызывает UE_LOGF(LogLearning, Error, "%ls: Setup already run!", *GetName())
47   Завершает вызов без значения
50 Если (!InManager)
52   Вызывает UE_LOGF(LogLearning, Error, "%ls: InManager is nullptr.", *GetName())
53   Завершает вызов без значения
56 Записывает в Manager значение InManager
59 Записывает в ResetBuffer значение MakeUnique<UE::Learning::FResetInstanceBuffer>()
60 Вызывает ResetBuffer->Reserve(Manager->GetMaxAgentNum())
63 Вызывает Rewards.SetNumUninitialized({ Manager->GetMaxAgentNum() })
64 Вызывает AgentCompletions.SetNumUninitialized({ Manager->GetMaxAgentNum() })
65 Вызывает EpisodeCompletions.SetNumUninitialized({ Manager->GetMaxAgentNum() })
66 Вызывает AllCompletions.SetNumUninitialized({ Manager->GetMaxAgentNum() })
67 Вызывает EpisodeTimes.SetNumUninitialized({ Manager->GetMaxAgentNum() })
68 Вызывает UE::Learning::Array::Set<1, float>(Rewards, FLT_MAX)
69 Вызывает UE::Learning::Array::Set<1, UE::Learning::ECompletionMode>(AgentCompletions, UE::Learning::ECompletionMode::Terminated)
70 Вызывает UE::Learning::Array::Set<1, UE::Learning::ECompletionMode>(EpisodeCompletions, UE::Learning::ECompletionMode::Terminated)
71 Вызывает UE::Learning::Array::Set<1, UE::Learning::ECompletionMode>(AllCompletions, UE::Learning::ECompletionMode::Terminated)
72 Вызывает UE::Learning::Array::Set<1, float>(EpisodeTimes, FLT_MAX)
75 Вызывает RewardIteration.SetNumUninitialized({ Manager->GetMaxAgentNum() })
76 Вызывает CompletionIteration.SetNumUninitialized({ Manager->GetMaxAgentNum() })
77 Вызывает UE::Learning::Array::Set<1, uint64>(RewardIteration, INDEX_NONE)
78 Вызывает UE::Learning::Array::Set<1, uint64>(CompletionIteration, INDEX_NONE)
80 Записывает в bIsSetup значение true
82 Вызывает Manager->AddListener(this)
```

<a id="sym-253483"></a>

## ULearningAgentsTrainingEnvironment::OnAgentsAdded_Implementation

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsTrainingEnvironment.cpp, строка 85 · function

```
void ULearningAgentsTrainingEnvironment::OnAgentsAdded_Implementation(const TArray<int32> & AgentIds)
```

AST · строки 85–100

```
87 Если (!IsSetup())
89   Вызывает UE_LOGF(LogLearning, Error, "%ls: Setup not complete.", *GetName())
90   Завершает вызов без значения
93 Вызывает UE::Learning::Array::Set<1, float>(Rewards, 0.0f, AgentIds)
94 Вызывает UE::Learning::Array::Set<1, UE::Learning::ECompletionMode>(AgentCompletions, UE::Learning::ECompletionMode::Running, AgentIds)
95 Вызывает UE::Learning::Array::Set<1, UE::Learning::ECompletionMode>(EpisodeCompletions, UE::Learning::ECompletionMode::Running, AgentIds)
96 Вызывает UE::Learning::Array::Set<1, UE::Learning::ECompletionMode>(AllCompletions, UE::Learning::ECompletionMode::Running, AgentIds)
97 Вызывает UE::Learning::Array::Set<1, uint64>(RewardIteration, 0, AgentIds)
98 Вызывает UE::Learning::Array::Set<1, uint64>(CompletionIteration, 0, AgentIds)
99 Вызывает UE::Learning::Array::Set<1, float>(EpisodeTimes, 0.0f, AgentIds)
```

<a id="sym-253484"></a>

## ULearningAgentsTrainingEnvironment::OnAgentsRemoved_Implementation

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsTrainingEnvironment.cpp, строка 102 · function

```
void ULearningAgentsTrainingEnvironment::OnAgentsRemoved_Implementation(const TArray<int32> & AgentIds)
```

AST · строки 102–117

```
104 Если (!IsSetup())
106   Вызывает UE_LOGF(LogLearning, Error, "%ls: Setup not complete.", *GetName())
107   Завершает вызов без значения
110 Вызывает UE::Learning::Array::Set<1, float>(Rewards, FLT_MAX, AgentIds)
111 Вызывает UE::Learning::Array::Set<1, UE::Learning::ECompletionMode>(AgentCompletions, UE::Learning::ECompletionMode::Terminated, AgentIds)
112 Вызывает UE::Learning::Array::Set<1, UE::Learning::ECompletionMode>(EpisodeCompletions, UE::Learning::ECompletionMode::Terminated, AgentIds)
113 Вызывает UE::Learning::Array::Set<1, UE::Learning::ECompletionMode>(AllCompletions, UE::Learning::ECompletionMode::Terminated, AgentIds)
114 Вызывает UE::Learning::Array::Set<1, uint64>(RewardIteration, INDEX_NONE, AgentIds)
115 Вызывает UE::Learning::Array::Set<1, uint64>(CompletionIteration, INDEX_NONE, AgentIds)
116 Вызывает UE::Learning::Array::Set<1, float>(EpisodeTimes, FLT_MAX, AgentIds)
```

<a id="sym-253485"></a>

## ULearningAgentsTrainingEnvironment::OnAgentsReset_Implementation

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsTrainingEnvironment.cpp, строка 119 · function

```
void ULearningAgentsTrainingEnvironment::OnAgentsReset_Implementation(const TArray<int32> & AgentIds)
```

AST · строки 119–136

```
121 Если (!IsSetup())
123   Вызывает UE_LOGF(LogLearning, Error, "%ls: Setup not complete.", *GetName())
124   Завершает вызов без значения
127 Вызывает ResetAgentEpisodes(AgentIds)
129 Вызывает UE::Learning::Array::Set<1, float>(Rewards, 0.0f, AgentIds)
130 Вызывает UE::Learning::Array::Set<1, UE::Learning::ECompletionMode>(AgentCompletions, UE::Learning::ECompletionMode::Running, AgentIds)
131 Вызывает UE::Learning::Array::Set<1, UE::Learning::ECompletionMode>(EpisodeCompletions, UE::Learning::ECompletionMode::Running, AgentIds)
132 Вызывает UE::Learning::Array::Set<1, UE::Learning::ECompletionMode>(AllCompletions, UE::Learning::ECompletionMode::Running, AgentIds)
133 Вызывает UE::Learning::Array::Set<1, uint64>(RewardIteration, 0, AgentIds)
134 Вызывает UE::Learning::Array::Set<1, uint64>(CompletionIteration, 0, AgentIds)
135 Вызывает UE::Learning::Array::Set<1, float>(EpisodeTimes, 0.0f, AgentIds)
```

<a id="sym-253486"></a>

## ULearningAgentsTrainingEnvironment::OnAgentsManagerTick_Implementation

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsTrainingEnvironment.cpp, строка 138 · function

```
void ULearningAgentsTrainingEnvironment::OnAgentsManagerTick_Implementation(const TArray<int32> & AgentIds,const float DeltaTime)
```

AST · строки 138–150

```
140 Если (!IsSetup())
142   Вызывает UE_LOGF(LogLearning, Error, "%ls: Setup not complete.", *GetName())
143   Завершает вызов без значения
146 Перебор — for (const int32 AgentId : AgentIds)
148   Обновляет EpisodeTimes[AgentId] операцией += с DeltaTime
```

<a id="sym-253487"></a>

## ULearningAgentsTrainingEnvironment::GatherAgentReward_Implementation

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsTrainingEnvironment.cpp, строка 152 · function

```
void ULearningAgentsTrainingEnvironment::GatherAgentReward_Implementation(float & OutReward,const int32 AgentId)
```

AST · строки 152–156

```
154 Вызывает UE_LOGF(LogLearning, Error, "%ls: GatherAgentReward function must be overridden!", *GetName())
155 Записывает в OutReward значение 0.0f
```

<a id="sym-253488"></a>

## ULearningAgentsTrainingEnvironment::GatherAgentRewards_Implementation

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsTrainingEnvironment.cpp, строка 158 · function

```
void ULearningAgentsTrainingEnvironment::GatherAgentRewards_Implementation(TArray<float> & OutRewards,const TArray<int32> & AgentIds)
```

AST · строки 158–168

```
161 Вызывает OutRewards.Empty(AgentIds.Num())
162 Перебор — for (const int32 AgentId : AgentIds)
164   Объявляет — float OutReward = 0.0f;
165   Вызывает GatherAgentReward(OutReward, AgentId)
166   Вызывает OutRewards.Add(OutReward)
```

<a id="sym-253489"></a>

## ULearningAgentsTrainingEnvironment::GatherAgentCompletion_Implementation

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsTrainingEnvironment.cpp, строка 170 · function

```
void ULearningAgentsTrainingEnvironment::GatherAgentCompletion_Implementation(ELearningAgentsCompletion & OutCompletion,const int32 AgentId)
```

AST · строки 170–174

```
172 Вызывает UE_LOGF(LogLearning, Error, "%ls: GatherAgentCompletion function must be overridden!", *GetName())
173 Записывает в OutCompletion значение ELearningAgentsCompletion::Running
```

<a id="sym-253490"></a>

## ULearningAgentsTrainingEnvironment::GatherAgentCompletions_Implementation

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsTrainingEnvironment.cpp, строка 176 · function

```
void ULearningAgentsTrainingEnvironment::GatherAgentCompletions_Implementation(TArray<ELearningAgentsCompletion> & OutCompletions,const TArray<int32> & AgentIds)
```

AST · строки 176–186

```
179 Вызывает OutCompletions.Empty(AgentIds.Num())
180 Перебор — for (const int32 AgentId : AgentIds)
182   Объявляет — ELearningAgentsCompletion OutCompletion = ELearningAgentsCompletion::Running;
183   Вызывает GatherAgentCompletion(OutCompletion, AgentId)
184   Вызывает OutCompletions.Add(OutCompletion)
```

<a id="sym-253491"></a>

## ULearningAgentsTrainingEnvironment::ResetAgentEpisode_Implementation

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsTrainingEnvironment.cpp, строка 188 · function

```
void ULearningAgentsTrainingEnvironment::ResetAgentEpisode_Implementation(const int32 AgentId)
```

AST · строки 188–191

```
190 Вызывает UE_LOGF(LogLearning, Error, "%ls: ResetAgentEpisode function must be overridden!", *GetName())
```

<a id="sym-253492"></a>

## ULearningAgentsTrainingEnvironment::ResetAgentEpisodes_Implementation

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsTrainingEnvironment.cpp, строка 193 · function

```
void ULearningAgentsTrainingEnvironment::ResetAgentEpisodes_Implementation(const TArray<int32> & AgentIds)
```

AST · строки 193–199

```
195 Перебор — for (const int32 AgentId : AgentIds)
197   Вызывает ResetAgentEpisode(AgentId)
```

<a id="sym-253493"></a>

## ULearningAgentsTrainingEnvironment::GatherRewards

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsTrainingEnvironment.cpp, строка 201 · function

```
void ULearningAgentsTrainingEnvironment::GatherRewards()
```

AST · строки 201–243

```
203 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ULearningAgentsTrainingEnvironment::GatherRewards)
205 Если (!IsSetup())
207   Вызывает UE_LOGF(LogLearning, Error, "%ls: Setup not complete.", *GetName())
208   Завершает вызов без значения
211 Если (Manager->GetAgentNum() == 0)
213   Вызывает UE_LOGF(LogLearning, Warning, "%ls: No agents added to Manager.", *GetName())
216 Объявляет — TArray<int32> ValidAgentIds = Manager->GetAllAgentIds();
217 Объявляет — UE::Learning::FIndexSet ValidAgentSet = Manager->GetAllAgentSet();
219 Вызывает RewardBuffer.Empty(Manager->GetMaxAgentNum())
220 Вызывает GatherAgentRewards(RewardBuffer, ValidAgentIds)
222 Если (ValidAgentSet.Num() != RewardBuffer.Num())
224   Вызывает UE_LOGF(LogLearning, Warning, "%ls: Not enough rewards added by GetAgentRewards. Expected %i, Got %i.", *GetName(), ValidAgentSet.Num(), RewardBuffer.Num())
225   Завершает вызов без значения
228 Цикл — for (int32 AgentIdx = 0; AgentIdx < RewardBuffer.Num(); AgentIdx++)
230   Объявляет — const float RewardValue = RewardBuffer[AgentIdx];
232   Если (FMath::IsFinite(RewardValue) && RewardValue != MAX_flt && RewardValue != -MAX_flt)
234     Записывает в Rewards[ValidAgentSet[AgentIdx]] значение RewardValue
235     Операция — RewardIteration[ValidAgentSet[AgentIdx]]++
237   Иначе
239     Вызывает UE_LOGF(LogLearning, Warning, "%ls: Got invalid reward for agent %i: %f.", *GetName(), ValidAgentSet[AgentIdx], RewardValue)
240     Переходит к следующей итерации — continue;
```

<a id="sym-253494"></a>

## ULearningAgentsTrainingEnvironment::GatherCompletions

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsTrainingEnvironment.cpp, строка 245 · function

```
void ULearningAgentsTrainingEnvironment::GatherCompletions()
```

AST · строки 245–277

```
247 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ULearningAgentsTrainingEnvironment::GatherCompletions)
249 Если (!IsSetup())
251   Вызывает UE_LOGF(LogLearning, Error, "%ls: Setup not complete.", *GetName())
252   Завершает вызов без значения
255 Если (Manager->GetAgentNum() == 0)
257   Вызывает UE_LOGF(LogLearning, Warning, "%ls: No agents added to Manager.", *GetName())
260 Объявляет — TArray<int32> ValidAgentIds = Manager->GetAllAgentIds();
261 Объявляет — UE::Learning::FIndexSet ValidAgentSet = Manager->GetAllAgentSet();
263 Вызывает CompletionBuffer.Empty(Manager->GetMaxAgentNum())
264 Вызывает GatherAgentCompletions(CompletionBuffer, ValidAgentIds)
266 Если (ValidAgentSet.Num() != CompletionBuffer.Num())
268   Вызывает UE_LOGF(LogLearning, Warning, "%ls: Not enough completions added by GetAgentCompletions. Expected %i, Got %i.", *GetName(), ValidAgentSet.Num(), CompletionBuffer.Num())
269   Завершает вызов без значения
272 Цикл — for (int32 AgentIdx = 0; AgentIdx < CompletionBuffer.Num(); AgentIdx++)
274   Записывает в AgentCompletions[ValidAgentSet[AgentIdx]] значение UE::Learning::Agents::GetCompletionMode(CompletionBuffer[AgentIdx])
275   Операция — CompletionIteration[ValidAgentSet[AgentIdx]]++
```

<a id="sym-253495"></a>

## ULearningAgentsTrainingEnvironment::HasReward

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsTrainingEnvironment.cpp, строка 279 · function

```
bool ULearningAgentsTrainingEnvironment::HasReward(const int32 AgentId) const
```

AST · строки 279–294

```
281 Если (!IsSetup())
283   Вызывает UE_LOGF(LogLearning, Error, "%ls: Setup not complete.", *GetName())
284   Возвращает false
287 Если (!HasAgent(AgentId))
289   Вызывает UE_LOGF(LogLearning, Error, "%ls: AgentId %d not found in the agents set.", *GetName(), AgentId)
290   Возвращает false
293 Возвращает RewardIteration[AgentId] > 0
```

<a id="sym-253496"></a>

## ULearningAgentsTrainingEnvironment::HasCompletion

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsTrainingEnvironment.cpp, строка 296 · function

```
bool ULearningAgentsTrainingEnvironment::HasCompletion(const int32 AgentId) const
```

AST · строки 296–311

```
298 Если (!IsSetup())
300   Вызывает UE_LOGF(LogLearning, Error, "%ls: Setup not complete.", *GetName())
301   Возвращает false
304 Если (!HasAgent(AgentId))
306   Вызывает UE_LOGF(LogLearning, Error, "%ls: AgentId %d not found in the agents set.", *GetName(), AgentId)
307   Возвращает false
310 Возвращает CompletionIteration[AgentId] > 0
```

<a id="sym-253497"></a>

## ULearningAgentsTrainingEnvironment::GetReward

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsTrainingEnvironment.cpp, строка 313 · function

```
float ULearningAgentsTrainingEnvironment::GetReward(const int32 AgentId) const
```

AST · строки 313–334

```
315 Если (!IsSetup())
317   Вызывает UE_LOGF(LogLearning, Error, "%ls: Setup not complete.", *GetName())
318   Возвращает 0.0f
321 Если (!HasAgent(AgentId))
323   Вызывает UE_LOGF(LogLearning, Error, "%ls: AgentId %d not found in the agents set.", *GetName(), AgentId)
324   Возвращает 0.0f
327 Если (RewardIteration[AgentId] == 0)
329   Вызывает UE_LOGF(LogLearning, Error, "%ls: Agent with id %d has not evaluated rewards. Did you run EvaluateRewards?", *GetName(), AgentId)
330   Возвращает 0.0f
333 Возвращает Rewards[AgentId]
```

<a id="sym-253498"></a>

## ULearningAgentsTrainingEnvironment::GetCompletion

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsTrainingEnvironment.cpp, строка 336 · function

```
ELearningAgentsCompletion ULearningAgentsTrainingEnvironment::GetCompletion(const int32 AgentId) const
```

AST · строки 336–357

```
338 Если (!IsSetup())
340   Вызывает UE_LOGF(LogLearning, Error, "%ls: Setup not complete.", *GetName())
341   Возвращает ELearningAgentsCompletion::Running
344 Если (!HasAgent(AgentId))
346   Вызывает UE_LOGF(LogLearning, Error, "%ls: AgentId %d not found in the agents set.", *GetName(), AgentId)
347   Возвращает ELearningAgentsCompletion::Running
350 Если (CompletionIteration[AgentId] == 0)
352   Вызывает UE_LOGF(LogLearning, Error, "%ls: Agent with id %d has not evaluated completions. Did you run EvaluateCompletions?", *GetName(), AgentId)
353   Возвращает ELearningAgentsCompletion::Running
356 Возвращает UE::Learning::Agents::GetLearningAgentsCompletion(AgentCompletions[AgentId])
```

<a id="sym-253499"></a>

## ULearningAgentsTrainingEnvironment::GetEpisodeTime

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsTrainingEnvironment.cpp, строка 359 · function

```
float ULearningAgentsTrainingEnvironment::GetEpisodeTime(const int32 AgentId) const
```

AST · строки 359–374

```
361 Если (!IsSetup())
363   Вызывает UE_LOGF(LogLearning, Error, "%ls: Setup not complete.", *GetName())
364   Возвращает 0.0f
367 Если (!HasAgent(AgentId))
369   Вызывает UE_LOGF(LogLearning, Error, "%ls: AgentId %d not found in the agents set.", *GetName(), AgentId)
370   Возвращает 0.0f
373 Возвращает EpisodeTimes[AgentId]
```

<a id="sym-253500"></a>

## ULearningAgentsTrainingEnvironment::GetRewardArrayView

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsTrainingEnvironment.cpp, строка 376 · function

```
const TLearningArrayView<1,const float> ULearningAgentsTrainingEnvironment::GetRewardArrayView() const
```

AST · строки 376–379

```
378 Возвращает Rewards
```

<a id="sym-253501"></a>

## ULearningAgentsTrainingEnvironment::GetRewardIteration

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsTrainingEnvironment.cpp, строка 381 · function

```
uint64 ULearningAgentsTrainingEnvironment::GetRewardIteration(const int32 AgentId) const
```

Возвращает результат индексирования RewardIteration значением AgentId. Проверка допустимости индекса внутри оператора [] зависит от типа RewardIteration.

AST · строки 381–384

```
383 Возвращает RewardIteration[AgentId]
```

<a id="sym-253502"></a>

## ULearningAgentsTrainingEnvironment::GetAgentCompletion

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsTrainingEnvironment.cpp, строка 386 · function

```
UE::Learning::ECompletionMode ULearningAgentsTrainingEnvironment::GetAgentCompletion(const int32 AgentId) const
```

Возвращает результат индексирования AgentCompletions значением AgentId. Проверка допустимости индекса внутри оператора [] зависит от типа AgentCompletions.

AST · строки 386–389

```
388 Возвращает AgentCompletions[AgentId]
```

<a id="sym-253503"></a>

## ULearningAgentsTrainingEnvironment::GetAgentCompletions

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsTrainingEnvironment.cpp, строка 391 · function

```
const TLearningArrayView<1,const UE::Learning::ECompletionMode> ULearningAgentsTrainingEnvironment::GetAgentCompletions() const
```

AST · строки 391–394

```
393 Возвращает AgentCompletions
```

<a id="sym-253504"></a>

## ULearningAgentsTrainingEnvironment::GetAllCompletions

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsTrainingEnvironment.cpp, строка 396 · function

```
const TLearningArrayView<1,const UE::Learning::ECompletionMode> ULearningAgentsTrainingEnvironment::GetAllCompletions() const
```

AST · строки 396–399

```
398 Возвращает AllCompletions
```

<a id="sym-253505"></a>

## ULearningAgentsTrainingEnvironment::SetAllCompletions

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsTrainingEnvironment.cpp, строка 401 · function

```
void ULearningAgentsTrainingEnvironment::SetAllCompletions(UE::Learning::FIndexSet AgentSet)
```

AST · строки 401–407

```
403 Перебор — for (const int32 AgentIdx : AgentSet)
405   Записывает в AllCompletions[AgentIdx] значение UE::Learning::Completion::Or(AgentCompletions[AgentIdx], EpisodeCompletions[AgentIdx])
```

<a id="sym-253506"></a>

## ULearningAgentsTrainingEnvironment::GetEpisodeCompletions

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsTrainingEnvironment.cpp, строка 409 · function

```
TLearningArrayView<1,UE::Learning::ECompletionMode> ULearningAgentsTrainingEnvironment::GetEpisodeCompletions()
```

AST · строки 409–412

```
411 Возвращает EpisodeCompletions
```

<a id="sym-253507"></a>

## ULearningAgentsTrainingEnvironment::GetCompletionIteration

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsTrainingEnvironment.cpp, строка 414 · function

```
uint64 ULearningAgentsTrainingEnvironment::GetCompletionIteration(const int32 AgentId) const
```

Возвращает результат индексирования CompletionIteration значением AgentId. Проверка допустимости индекса внутри оператора [] зависит от типа CompletionIteration.

AST · строки 414–417

```
416 Возвращает CompletionIteration[AgentId]
```

<a id="sym-253508"></a>

## ULearningAgentsTrainingEnvironment::GetResetBuffer

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Private/LearningAgentsTrainingEnvironment.cpp, строка 419 · function

```
UE::Learning::FResetInstanceBuffer & ULearningAgentsTrainingEnvironment::GetResetBuffer() const
```

Границы Ctags · строки 419–422

```
421 Возвращает *ResetBuffer
```

<a id="sym-253509"></a>

## ULearningAgentsCommunicatorLibrary::MakeSharedMemoryTrainingProcess

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsCommunicator.h, строка 130 · prototype

```
UE_API FLearningAgentsCommunicator ULearningAgentsCommunicatorLibrary::MakeSharedMemoryTrainingProcess(const FLearningAgentsTrainerProcessSettings & TrainerProcessSettings=FLearningAgentsTrainerProcessSettings (),const FLearningAgentsSharedMemoryCommunicatorSettings & SharedMemorySettings=FLearningAgentsSharedMemoryCommunicatorSettings ())
```

[Разбор связанной реализации](symbols-0254.md#sym-253296)

Комментарий исходника

```
Start and connect to a training sub-process which will communicate via shared memory. Shared memory has the least
communication overhead so prefer this for local development.

This must be called on game thread!

You can use this in place of calling "SpawnSharedMemoryTrainingProcess" followed by "MakeSharedMemoryCommunicator"
for most use-cases. 

If you wish to connect to an externally launched trainer (for debugging or scale-out reasons, etc.), you can use
the following command-line options to override some settings:
	-LearningAgentsUseExternalTrainingProcess	If present, spawning a sub-process will be skipped.
	-LearningAgentsControlsGuid={guid}			This optional guid will override the SharedMemorySettings, so you
												can attach to shared memory control created by the trainer.

@param TrainerProcessSettings							Settings universal to all trainer processes.
@param FLearningAgentsSharedMemoryCommunicatorSettings	Settings specific to shared memory communicators.
```

<a id="sym-253510"></a>

## ULearningAgentsCommunicatorLibrary::SpawnSharedMemoryTrainingProcess

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsCommunicator.h, строка 144 · prototype

```
UE_API FLearningAgentsSharedMemoryTrainerProcess ULearningAgentsCommunicatorLibrary::SpawnSharedMemoryTrainingProcess(const FLearningAgentsTrainerProcessSettings & TrainerProcessSettings=FLearningAgentsTrainerProcessSettings (),const FLearningAgentsSharedMemoryCommunicatorSettings & SharedMemorySettings=FLearningAgentsSharedMemoryCommunicatorSettings ())
```

[Разбор связанной реализации](symbols-0254.md#sym-253297)

Комментарий исходника

```
Start a local python training sub-process which will communicate via shared memory. Shared memory has the least
communication overhead so prefer this for local development.

This must be called on game thread!

@param TrainerProcessSettings							Settings universal to all trainer processes.
@param FLearningAgentsSharedMemoryCommunicatorSettings	Settings specific to shared memory communicators.
```

<a id="sym-253511"></a>

## ULearningAgentsCommunicatorLibrary::MakeSharedMemoryCommunicator

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsCommunicator.h, строка 156 · prototype

```
UE_API FLearningAgentsCommunicator ULearningAgentsCommunicatorLibrary::MakeSharedMemoryCommunicator(FLearningAgentsSharedMemoryTrainerProcess TrainerProcess,const FLearningAgentsTrainerProcessSettings & TrainerProcessSettings=FLearningAgentsTrainerProcessSettings (),const FLearningAgentsSharedMemoryCommunicatorSettings & SharedMemorySettings=FLearningAgentsSharedMemoryCommunicatorSettings ())
```

[Разбор связанной реализации](symbols-0254.md#sym-253298)

Комментарий исходника

```
Create a communicator which can be used to interact with a previously started shared memory trainer process.

@param TrainerProcess									The shared memory trainer process to communicate with.
@param TrainerProcessSettings							Settings universal to all trainer processes.
@param FLearningAgentsSharedMemoryCommunicatorSettings	Settings specific to shared memory communicators.
```

<a id="sym-253512"></a>

## ULearningAgentsCommunicatorLibrary::MakeSocketTrainingProcess

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsCommunicator.h, строка 178 · prototype

```
UE_API FLearningAgentsCommunicator ULearningAgentsCommunicatorLibrary::MakeSocketTrainingProcess(const FLearningAgentsTrainerProcessSettings & TrainerProcessSettings=FLearningAgentsTrainerProcessSettings (),const FLearningAgentsSocketCommunicatorSettings & SocketSettings=FLearningAgentsSocketCommunicatorSettings ())
```

[Разбор связанной реализации](symbols-0254.md#sym-253299)

Комментарий исходника

```
Start and connect to a training sub-process which will communicate via sockets. Sockets have some overhead
compared to shared memory but can work over networked connects. This provides no encryption so do not use on
public internet if privacy is a concern.

This must be called on game thread!

If you wish to connect to an externally launched trainer (for debugging or scale-out reasons, etc.), you can use
the following command-line options to override some settings:
	-LearningAgentsUseExternalTrainingProcess	If present, spawning a sub-process will be skipped.
	-LearningAgentsIpAddress=					This optional IP address will override the SocketSettings
	-LearningAgentsPort=						This optional Port will override the SocketSettings

@param TrainerProcessSettings					Settings universal to all trainer processes.
@param FLearningAgentsSocketCommunicatorSettings	Settings specific to socket communicators.
```

<a id="sym-253513"></a>

## ULearningAgentsCommunicatorLibrary::SpawnSocketTrainingProcess

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsCommunicator.h, строка 193 · prototype

```
UE_API FLearningAgentsSocketTrainerProcess ULearningAgentsCommunicatorLibrary::SpawnSocketTrainingProcess(const FLearningAgentsTrainerProcessSettings & TrainerProcessSettings=FLearningAgentsTrainerProcessSettings (),const FLearningAgentsSocketCommunicatorSettings & SocketSettings=FLearningAgentsSocketCommunicatorSettings ())
```

[Разбор связанной реализации](symbols-0254.md#sym-253300)

Комментарий исходника

```
Start a local python training sub-process which will communicate via sockets. Sockets have some overhead
compared to shared memory but can work over networked connects. This provides no encryption so do not use on
public internet if privacy is a concern.

This must be called on game thread!

@param TrainerProcessSettings					Settings universal to all trainer processes.
@param FLearningAgentsSocketCommunicatorSettings	Settings specific to socket communicators.
```

<a id="sym-253514"></a>

## ULearningAgentsCommunicatorLibrary::MakeSocketCommunicator

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsCommunicator.h, строка 205 · prototype

```
UE_API FLearningAgentsCommunicator ULearningAgentsCommunicatorLibrary::MakeSocketCommunicator(FLearningAgentsSocketTrainerProcess TrainerProcess,const FLearningAgentsSocketCommunicatorSettings & SocketSettings=FLearningAgentsSocketCommunicatorSettings ())
```

[Разбор связанной реализации](symbols-0254.md#sym-253301)

Комментарий исходника

```
Create a communicator which can be used to interact with a previously started socket trainer process.

@param TrainerProcess							The socket trainer process to communicate with (optional).
@param TrainerProcessSettings					Settings universal to all trainer processes.
@param FLearningAgentsSocketCommunicatorSettings	Settings specific to socket communicators.
```

<a id="sym-253515"></a>

## UE::Learning::Agents::GetLearningAgentsCompletion

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsCompletions.h, строка 35 · prototype

```
ELearningAgentsCompletion UE::Learning::Agents::GetLearningAgentsCompletion(const ECompletionMode CompletionMode)
```

[Разбор связанной реализации](symbols-0254.md#sym-253302)

Комментарий исходника

```
Get the learning agents completion from the UE::Learning completion.
```

<a id="sym-253516"></a>

## UE::Learning::Agents::GetCompletionMode

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsCompletions.h, строка 38 · prototype

```
ECompletionMode UE::Learning::Agents::GetCompletionMode(const ELearningAgentsCompletion Completion)
```

[Разбор связанной реализации](symbols-0254.md#sym-253303)

Комментарий исходника

```
Get the UE::Learning completion from the learning agents completion.
```

<a id="sym-253517"></a>

## ULearningAgentsCompletions::IsCompletionRunning

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsCompletions.h, строка 50 · prototype

```
UE_API bool ULearningAgentsCompletions::IsCompletionRunning(const ELearningAgentsCompletion Completion)
```

[Разбор связанной реализации](symbols-0254.md#sym-253305)

Комментарий исходника

```
Returns true if a completion is running, otherwise false.
```

<a id="sym-253518"></a>

## ULearningAgentsCompletions::IsCompletionCompleted

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsCompletions.h, строка 54 · prototype

```
UE_API bool ULearningAgentsCompletions::IsCompletionCompleted(const ELearningAgentsCompletion Completion)
```

[Разбор связанной реализации](symbols-0254.md#sym-253306)

Комментарий исходника

```
Returns true if a completion is either truncated or terminated, otherwise false.
```

<a id="sym-253519"></a>

## ULearningAgentsCompletions::IsCompletionTruncation

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsCompletions.h, строка 58 · prototype

```
UE_API bool ULearningAgentsCompletions::IsCompletionTruncation(const ELearningAgentsCompletion Completion)
```

[Разбор связанной реализации](symbols-0254.md#sym-253307)

Комментарий исходника

```
Returns true if a completion is truncated, otherwise false.
```

<a id="sym-253520"></a>

## ULearningAgentsCompletions::IsCompletionTermination

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsCompletions.h, строка 62 · prototype

```
UE_API bool ULearningAgentsCompletions::IsCompletionTermination(const ELearningAgentsCompletion Completion)
```

[Разбор связанной реализации](symbols-0254.md#sym-253308)

Комментарий исходника

```
Returns true if a completion is terminated, otherwise false.
```

<a id="sym-253521"></a>

## ULearningAgentsCompletions::CompletionOr

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsCompletions.h, строка 67 · prototype

```
UE_API ELearningAgentsCompletion ULearningAgentsCompletions::CompletionOr(ELearningAgentsCompletion A,ELearningAgentsCompletion B)
```

[Разбор связанной реализации](symbols-0254.md#sym-253309)

Комментарий исходника

```
Returns a termination if either input is a termination, otherwise a truncation if either input is a truncation, otherwise returns running.
```

<a id="sym-253522"></a>

## ULearningAgentsCompletions::CompletionAnd

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsCompletions.h, строка 71 · prototype

```
UE_API ELearningAgentsCompletion ULearningAgentsCompletions::CompletionAnd(ELearningAgentsCompletion A,ELearningAgentsCompletion B)
```

[Разбор связанной реализации](symbols-0254.md#sym-253310)

Комментарий исходника

```
Returns a termination if both inputs are a termination, otherwise a truncation if both inputs are either a truncation or termination, otherwise returns running.
```

<a id="sym-253523"></a>

## ULearningAgentsCompletions::CompletionNot

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsCompletions.h, строка 75 · prototype

```
UE_API ELearningAgentsCompletion ULearningAgentsCompletions::CompletionNot(ELearningAgentsCompletion A,ELearningAgentsCompletion NotRunningType=ELearningAgentsCompletion::Termination)
```

[Разбор связанной реализации](symbols-0254.md#sym-253311)

Комментарий исходника

```
Returns running if the input A is either a termination or truncation, otherwise returns the completion specified by NotRunningType
```

<a id="sym-253524"></a>

## ULearningAgentsCompletions::MakeCompletion

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsCompletions.h, строка 90 · prototype

```
UE_API ELearningAgentsCompletion ULearningAgentsCompletions::MakeCompletion(const ELearningAgentsCompletion CompletionType=ELearningAgentsCompletion::Termination,const FName Tag=TEXT ("Completion"),const bool bVisualLoggerEnabled=false,ULearningAgentsManagerListener * VisualLoggerListener=nullptr,const int32 VisualLoggerAgentId=-1,const FVector VisualLoggerLocation=FVector::ZeroVector,const FLinearColor VisualLoggerColor=FLinearColor::Yellow)
```

[Разбор связанной реализации](symbols-0254.md#sym-253312)

Комментарий исходника

```
Make a completion.

@param CompletionType The type of completion to make.
@param Tag The tag for the completion. Used for debugging.
@param bVisualLoggerEnabled When true, debug data will be sent to the visual logger.
@param VisualLoggerListener The listener object which is making this completion. This must be set to use logging.
@param VisualLoggerAgentId The agent id associated with this completion.
@param VisualLoggerLocation A location for the visual logger information in the world.
@param VisualLoggerColor The color for the visual logger display.
@return The resulting completion.
```

<a id="sym-253525"></a>

## ULearningAgentsCompletions::MakeCompletionOnCondition

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsCompletions.h, строка 113 · prototype

```
UE_API ELearningAgentsCompletion ULearningAgentsCompletions::MakeCompletionOnCondition(const bool bCondition,const ELearningAgentsCompletion CompletionType=ELearningAgentsCompletion::Termination,const FName Tag=TEXT ("ConditionCompletion"),const bool bVisualLoggerEnabled=false,ULearningAgentsManagerListener * VisualLoggerListener=nullptr,const int32 VisualLoggerAgentId=-1,const FVector VisualLoggerLocation=FVector::ZeroVector,const FLinearColor VisualLoggerColor=FLinearColor::Yellow)
```

[Разбор связанной реализации](symbols-0254.md#sym-253313)

Комментарий исходника

```
Make a completion based on some condition.

@param bCondition When true, returns the given CompletionType, otherwise returns Running.
@param CompletionType The type of completion to make.
@param Tag The tag for the completion. Used for debugging.
@param bVisualLoggerEnabled When true, debug data will be sent to the visual logger.
@param VisualLoggerListener The listener object which is making this completion. This must be set to use logging.
@param VisualLoggerAgentId The agent id associated with this completion.
@param VisualLoggerLocation A location for the visual logger information in the world.
@param VisualLoggerColor The color for the visual logger display.
@return The resulting completion.
```

<a id="sym-253526"></a>

## ULearningAgentsCompletions::MakeCompletionOnTimeElapsed

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsCompletions.h, строка 138 · prototype

```
UE_API ELearningAgentsCompletion ULearningAgentsCompletions::MakeCompletionOnTimeElapsed(const float Time,const float TimeThreshold=10.0f,const ELearningAgentsCompletion CompletionType=ELearningAgentsCompletion::Truncation,const FName Tag=TEXT ("TimeElapsedCompletion"),const bool bVisualLoggerEnabled=false,ULearningAgentsManagerListener * VisualLoggerListener=nullptr,const int32 VisualLoggerAgentId=-1,const FVector VisualLoggerLocation=FVector::ZeroVector,const FLinearColor VisualLoggerColor=FLinearColor::Yellow)
```

[Разбор связанной реализации](symbols-0254.md#sym-253314)

Комментарий исходника

```
Make a completion when a time goes above a threshold.

@param Time The current time.
@param TimeThreshold The time threshold above which to complete with the given CompletionType.
@param CompletionType The type of completion to make
@param Tag The tag for the completion. Used for debugging.
@param bVisualLoggerEnabled When true, debug data will be sent to the visual logger.
@param VisualLoggerListener The listener object which is making this completion. This must be set to use logging.
@param VisualLoggerAgentId The agent id associated with this completion.
@param VisualLoggerLocation A location for the visual logger information in the world.
@param VisualLoggerColor The color for the visual logger display.
@return The resulting completion.
```

<a id="sym-253527"></a>

## ULearningAgentsCompletions::MakeCompletionOnEpisodeStepsRecorded

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsCompletions.h, строка 164 · prototype

```
UE_API ELearningAgentsCompletion ULearningAgentsCompletions::MakeCompletionOnEpisodeStepsRecorded(const int32 EpisodeSteps,const int32 MaxEpisodeSteps=64,const ELearningAgentsCompletion CompletionType=ELearningAgentsCompletion::Truncation,const FName Tag=TEXT ("EpisodeStepsRecordedCompletion"),const bool bVisualLoggerEnabled=false,ULearningAgentsManagerListener * VisualLoggerListener=nullptr,const int32 VisualLoggerAgentId=-1,const FVector VisualLoggerLocation=FVector::ZeroVector,const FLinearColor VisualLoggerColor=FLinearColor::Yellow)
```

[Разбор связанной реализации](symbols-0254.md#sym-253315)

Комментарий исходника

```
Make a completion when the number of episode steps recorded exceeds some threshold.

@param EpisodeSteps The number of steps recorded.
@param MaxEpisodeSteps The step threshold above which to complete with the given CompletionType.
@param CompletionType The type of completion to make
@param Tag The tag for the completion. Used for debugging.
@param bVisualLoggerEnabled When true, debug data will be sent to the visual logger.
@param VisualLoggerListener The listener object which is making this completion. This must be set to use logging.
@param VisualLoggerAgentId The agent id associated with this completion.
@param VisualLoggerLocation A location for the visual logger information in the world.
@param VisualLoggerColor The color for the visual logger display.
@return The resulting completion.
```

<a id="sym-253528"></a>

## ULearningAgentsCompletions::MakeCompletionOnLocationDifferenceBelowThreshold

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsCompletions.h, строка 191 · prototype

```
UE_API ELearningAgentsCompletion ULearningAgentsCompletions::MakeCompletionOnLocationDifferenceBelowThreshold(const FVector LocationA,const FVector LocationB,const float DistanceThreshold=100.0f,const ELearningAgentsCompletion CompletionType=ELearningAgentsCompletion::Termination,const FName Tag=TEXT ("LocationDifferenceBelowThresholdCompletion"),const bool bVisualLoggerEnabled=false,ULearningAgentsManagerListener * VisualLoggerListener=nullptr,const int32 VisualLoggerAgentId=-1,const FVector VisualLoggerLocation=FVector::ZeroVector,const FLinearColor VisualLoggerColor=FLinearColor::Yellow)
```

[Разбор связанной реализации](symbols-0254.md#sym-253316)

Комментарий исходника

```
Make a completion when the distance between two locations is below some threshold.

@param LocationA The first location.
@param LocationB The second location.
@param DistanceThreshold The distance threshold.
@param CompletionType The type of completion to make
@param Tag The tag for the completion. Used for debugging.
@param bVisualLoggerEnabled When true, debug data will be sent to the visual logger.
@param VisualLoggerListener The listener object which is making this completion. This must be set to use logging.
@param VisualLoggerAgentId The agent id associated with this completion.
@param VisualLoggerLocation A location for the visual logger information in the world.
@param VisualLoggerColor The color for the visual logger display.
@return The resulting completion.
```

<a id="sym-253529"></a>

## ULearningAgentsCompletions::MakeCompletionOnLocationDifferenceAboveThreshold

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsCompletions.h, строка 219 · prototype

```
UE_API ELearningAgentsCompletion ULearningAgentsCompletions::MakeCompletionOnLocationDifferenceAboveThreshold(const FVector LocationA,const FVector LocationB,const float DistanceThreshold=100.0f,const ELearningAgentsCompletion CompletionType=ELearningAgentsCompletion::Termination,const FName Tag=TEXT ("LocationDifferenceAboveThresholdCompletion"),const bool bVisualLoggerEnabled=false,ULearningAgentsManagerListener * VisualLoggerListener=nullptr,const int32 VisualLoggerAgentId=-1,const FVector VisualLoggerLocation=FVector::ZeroVector,const FLinearColor VisualLoggerColor=FLinearColor::Yellow)
```

[Разбор связанной реализации](symbols-0254.md#sym-253317)

Комментарий исходника

```
Make a completion when the distance between two locations is above some threshold.

@param LocationA The first location.
@param LocationB The second location.
@param DistanceThreshold The distance threshold.
@param CompletionType The type of completion to make
@param Tag The tag for the completion. Used for debugging.
@param bVisualLoggerEnabled When true, debug data will be sent to the visual logger.
@param VisualLoggerListener The listener object which is making this completion. This must be set to use logging.
@param VisualLoggerAgentId The agent id associated with this completion.
@param VisualLoggerLocation A location for the visual logger information in the world.
@param VisualLoggerColor The color for the visual logger display.
@return The resulting completion.
```

<a id="sym-253530"></a>

## ULearningAgentsCompletions::MakeCompletionOnLocationOutsideBounds

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsCompletions.h, строка 248 · prototype

```
UE_API ELearningAgentsCompletion ULearningAgentsCompletions::MakeCompletionOnLocationOutsideBounds(const FVector Location,const FTransform BoundsTransform=FTransform (),const FVector BoundsMins=FVector (-100.0f,-100.0f,-100.0f),const FVector BoundsMaxs=FVector (+100.0f,+100.0f,+100.0f),const ELearningAgentsCompletion CompletionType=ELearningAgentsCompletion::Termination,const FName Tag=TEXT ("LocationOutsideBoundsCompletion"),const bool bVisualLoggerEnabled=false,ULearningAgentsManagerListener * VisualLoggerListener=nullptr,const int32 VisualLoggerAgentId=-1,const FVector VisualLoggerLocation=FVector::ZeroVector,const FLinearColor VisualLoggerColor=FLinearColor::Yellow)
```

[Разбор связанной реализации](symbols-0254.md#sym-253318)

Комментарий исходника

```
Make a completion when a location moves outside of sound bounds.

@param Location The location.
@param BoundsTransform The transform of the bounds object.
@param BoundsMins The minimums of the bounds object.
@param BoundsMaxs The maximums of the bounds object.
@param CompletionType The type of completion to make
@param Tag The tag for the completion. Used for debugging.
@param bVisualLoggerEnabled When true, debug data will be sent to the visual logger.
@param VisualLoggerListener The listener object which is making this completion. This must be set to use logging.
@param VisualLoggerAgentId The agent id associated with this completion.
@param VisualLoggerLocation A location for the visual logger information in the world.
@param VisualLoggerColor The color for the visual logger display.
@return The resulting completion.
```

<a id="sym-253531"></a>

## ULearningAgentsEntitiesManagerComponent::InitializeLearningComponent

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsEntitiesManagerComponent.h, строка 69 · prototype

```
UE_API void ULearningAgentsEntitiesManagerComponent::InitializeLearningComponent()
```

[Разбор связанной реализации](symbols-0254.md#sym-253319)

Комментарий исходника

```
Initializes the entities that the component manages.
```

<a id="sym-253532"></a>

## ULearningAgentsEntitiesManagerComponent::ResetLearningComponent

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsEntitiesManagerComponent.h, строка 72 · prototype

```
UE_API void ULearningAgentsEntitiesManagerComponent::ResetLearningComponent()
```

[Разбор связанной реализации](symbols-0254.md#sym-253320)

Комментарий исходника

```
Resets entities that the component manages.
```

<a id="sym-253533"></a>

## ULearningAgentsEntitiesManagerComponent::SpawnEntitiesAtRandomLocations

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsEntitiesManagerComponent.h, строка 76 · prototype

```
UE_API TScriptInterface<ILearningAgentsEntityInterface> ULearningAgentsEntitiesManagerComponent::SpawnEntitiesAtRandomLocations(TSubclassOf<AActor> EntityClass,float EntitySpawnZOffset,int32 SpawnCount)
```

[Разбор связанной реализации](symbols-0254.md#sym-253321)

Комментарий исходника

```
Spawns pooled entities at random locations.
```

<a id="sym-253534"></a>

## ULearningAgentsEntitiesManagerComponent::SpawnEntityAtProjectedLocation

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsEntitiesManagerComponent.h, строка 80 · prototype

```
UE_API TScriptInterface<ILearningAgentsEntityInterface> ULearningAgentsEntitiesManagerComponent::SpawnEntityAtProjectedLocation(TSubclassOf<AActor> EntityClass,float EntitySpawnZOffset,const FTransform & Transform)
```

[Разбор связанной реализации](symbols-0254.md#sym-253322)

Комментарий исходника

```
Spawns a single pooled entity with a specified transform projected in the gym.
```

<a id="sym-253535"></a>

## ULearningAgentsEntitiesManagerComponent::SpawnEntities

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsEntitiesManagerComponent.h, строка 84 · prototype

```
UE_API TArray<TScriptInterface<ILearningAgentsEntityInterface>> ULearningAgentsEntitiesManagerComponent::SpawnEntities(TSubclassOf<AActor> EntityClass,float EntitySpawnZOffset,int32 SpawnCount,const FTransform & Transform)
```

[Разбор связанной реализации](symbols-0254.md#sym-253323)

Комментарий исходника

```
Spawns multiple pooled entities.
```

<a id="sym-253536"></a>

## ULearningAgentsEntitiesManagerComponent::BeginPlay

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsEntitiesManagerComponent.h, строка 87 · prototype

```
UE_API void ULearningAgentsEntitiesManagerComponent::BeginPlay()
```

[Разбор связанной реализации](symbols-0254.md#sym-253324)

<a id="sym-253537"></a>

## ULearningAgentsEntitiesManagerComponent::ProjectTransform

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsEntitiesManagerComponent.h, строка 93 · prototype

```
UE_API void ULearningAgentsEntitiesManagerComponent::ProjectTransform(FTransform & Transform) const
```

[Разбор связанной реализации](symbols-0254.md#sym-253325)

<a id="sym-253538"></a>

## ULearningAgentsEntitiesManagerComponent::RandomizeTransform

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsEntitiesManagerComponent.h, строка 95 · prototype

```
UE_API void ULearningAgentsEntitiesManagerComponent::RandomizeTransform(FTransform & OutTransform,float LocationZOffset) const
```

[Разбор связанной реализации](symbols-0254.md#sym-253326)

<a id="sym-253539"></a>

## ULearningAgentsEntitiesManagerComponent::CheckEntityClasses

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsEntitiesManagerComponent.h, строка 97 · prototype

```
UE_API bool ULearningAgentsEntitiesManagerComponent::CheckEntityClasses() const
```

[Разбор связанной реализации](symbols-0254.md#sym-253327)

<a id="sym-253540"></a>

## ILearningAgentsEntityTrainingInterface::InitializeEntity

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsEntityInterface.h, строка 30 · prototype

```
UE_API void ILearningAgentsEntityTrainingInterface::InitializeEntity(ALearningAgentsGymBase * InGym)
```

Явное объявление · строки 30–30

```
30 Событие ILearningAgentsEntityTrainingInterface::InitializeEntity допускает переопределение в Blueprint. Нативная точка реализации — InitializeEntity_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

<a id="sym-253541"></a>

## ILearningAgentsEntityTrainingInterface::ResetEntity

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsEntityInterface.h, строка 34 · prototype

```
UE_API void ILearningAgentsEntityTrainingInterface::ResetEntity(ALearningAgentsGymBase * InGym)
```

Явное объявление · строки 34–34

```
34 Событие ILearningAgentsEntityTrainingInterface::ResetEntity допускает переопределение в Blueprint. Нативная точка реализации — ResetEntity_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

<a id="sym-253542"></a>

## ILearningAgentsEntityTrainingInterface::GetGym

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsEntityInterface.h, строка 38 · prototype

```
UE_API ALearningAgentsGymBase * ILearningAgentsEntityTrainingInterface::GetGym() const
```

Явное объявление · строки 38–38

```
38 Событие ILearningAgentsEntityTrainingInterface::GetGym допускает переопределение в Blueprint. Нативная точка реализации — GetGym_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

<a id="sym-253543"></a>

## ILearningAgentsEntityInterface::EnableEntity

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsEntityInterface.h, строка 59 · prototype

```
UE_API void ILearningAgentsEntityInterface::EnableEntity()
```

Явное объявление · строки 59–59

```
59 Событие ILearningAgentsEntityInterface::EnableEntity допускает переопределение в Blueprint. Нативная точка реализации — EnableEntity_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

<a id="sym-253544"></a>

## ILearningAgentsEntityInterface::DisableEntity

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsEntityInterface.h, строка 63 · prototype

```
UE_API void ILearningAgentsEntityInterface::DisableEntity()
```

Явное объявление · строки 63–63

```
63 Событие ILearningAgentsEntityInterface::DisableEntity допускает переопределение в Blueprint. Нативная точка реализации — DisableEntity_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

<a id="sym-253545"></a>

## ILearningAgentsEntityInterface::IsEntityEnabled

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsEntityInterface.h, строка 67 · prototype

```
UE_API bool ILearningAgentsEntityInterface::IsEntityEnabled() const
```

Явное объявление · строки 67–67

```
67 Событие ILearningAgentsEntityInterface::IsEntityEnabled допускает переопределение в Blueprint. Нативная точка реализации — IsEntityEnabled_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

<a id="sym-253546"></a>

## FLearningAgentsFlowMatchingTrainerTrainingSettings::AsJsonConfig

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsFlowMatchingTrainer.h, строка 169 · prototype

```
UE_API TSharedRef<FJsonObject> FLearningAgentsFlowMatchingTrainerTrainingSettings::AsJsonConfig() const
```

[Разбор связанной реализации](symbols-0254.md#sym-253328)

<a id="sym-253547"></a>

## ULearningAgentsFlowMatchingTrainer::ULearningAgentsFlowMatchingTrainer

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsFlowMatchingTrainer.h, строка 188 · prototype

```
UE_API ULearningAgentsFlowMatchingTrainer::ULearningAgentsFlowMatchingTrainer()
```

[Разбор связанной реализации](symbols-0254.md#sym-253329)

Комментарий исходника

```
These constructors/destructors are needed to make forward declarations happy
```

<a id="sym-253548"></a>

## ULearningAgentsFlowMatchingTrainer::ULearningAgentsFlowMatchingTrainer

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsFlowMatchingTrainer.h, строка 189 · prototype

```
UE_API ULearningAgentsFlowMatchingTrainer::ULearningAgentsFlowMatchingTrainer(FVTableHelper & Helper)
```

[Разбор связанной реализации](symbols-0254.md#sym-253330)

<a id="sym-253549"></a>

## ULearningAgentsFlowMatchingTrainer::~ULearningAgentsFlowMatchingTrainer

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsFlowMatchingTrainer.h, строка 190 · prototype

```
UE_API ULearningAgentsFlowMatchingTrainer::~ULearningAgentsFlowMatchingTrainer()
```

[Разбор связанной реализации](symbols-0254.md#sym-253331)

<a id="sym-253550"></a>

## ULearningAgentsFlowMatchingTrainer::BeginDestroy

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsFlowMatchingTrainer.h, строка 193 · prototype

```
UE_API void ULearningAgentsFlowMatchingTrainer::BeginDestroy()
```

[Разбор связанной реализации](symbols-0254.md#sym-253332)

Комментарий исходника

```
Will automatically call EndTraining if training is still in-progress when the object is destroyed.
```

<a id="sym-253551"></a>

## ULearningAgentsFlowMatchingTrainer::MakeFlowMatchingTrainer

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsFlowMatchingTrainer.h, строка 206 · prototype

```
UE_API ULearningAgentsFlowMatchingTrainer * ULearningAgentsFlowMatchingTrainer::MakeFlowMatchingTrainer(ULearningAgentsManager * & InManager,ULearningAgentsInteractor * & InInteractor,ULearningAgentsFlowMatching * & InFlowMatchingModel,const FLearningAgentsCommunicator & Communicator,TSubclassOf<ULearningAgentsFlowMatchingTrainer> Class,const FName Name=TEXT ("FlowMatchingTrainer"))
```

[Разбор связанной реализации](symbols-0254.md#sym-253333)

Комментарий исходника

```
Constructs the flow matching trainer and runs the setup functions.

@param InManager			The agent manager we are using.
@param InInteractor		The agent interactor we are recording with.
@param InFlowMatchingModel	The flow matching model we are using.
@param Communicator		The communicator.
@param Class				The trainer class.
@param Name				The trainer name.
```

<a id="sym-253552"></a>

## ULearningAgentsFlowMatchingTrainer::SetupFlowMatchingTrainer

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsFlowMatchingTrainer.h, строка 222 · prototype

```
UE_API void ULearningAgentsFlowMatchingTrainer::SetupFlowMatchingTrainer(ULearningAgentsManager * InManager,ULearningAgentsInteractor * InInteractor,ULearningAgentsFlowMatching * InFlowMatchingModel,const FLearningAgentsCommunicator & Communicator)
```

[Разбор связанной реализации](symbols-0254.md#sym-253334)

Комментарий исходника

```
Initializes the flow matching trainer and runs the setup functions.

@param InManager			The agent manager we are using.
@param InInteractor		The agent interactor we are recording with.
@param InFlowMatchingModel The flow matching model we are using.
@param InCommunicator	The communicator.
```

<a id="sym-253553"></a>

## ULearningAgentsFlowMatchingTrainer::IsTraining

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsFlowMatchingTrainer.h, строка 230 · prototype

```
UE_API bool ULearningAgentsFlowMatchingTrainer::IsTraining() const
```

[Разбор связанной реализации](symbols-0254.md#sym-253346)

Комментарий исходника

```
Returns true if the trainer is currently training; Otherwise, false.
```

<a id="sym-253554"></a>

## ULearningAgentsFlowMatchingTrainer::HasTrainingFailed

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsFlowMatchingTrainer.h, строка 239 · prototype

```
UE_API bool ULearningAgentsFlowMatchingTrainer::HasTrainingFailed() const
```

[Разбор связанной реализации](symbols-0254.md#sym-253347)

Комментарий исходника

```
Returns true if the trainer has failed to communicate with the external training process. This can be used in
combination with RunTraining to avoid filling the logs with errors.

@returns				True if the training has failed. Otherwise, false.
```

<a id="sym-253555"></a>

## ULearningAgentsFlowMatchingTrainer::BeginTraining

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsFlowMatchingTrainer.h, строка 250 · prototype

```
UE_API void ULearningAgentsFlowMatchingTrainer::BeginTraining(const ULearningAgentsRecording * Recording,const FLearningAgentsFlowMatchingTrainerSettings & FlowMatchingTrainerSettings=FLearningAgentsFlowMatchingTrainerSettings (),const FLearningAgentsFlowMatchingTrainerTrainingSettings & FlowMatchingTrainerTrainingSettings=FLearningAgentsFlowMatchingTrainerTrainingSettings (),const FLearningAgentsTrainerProcessSettings & FlowMatchingTrainerPathSettings=FLearningAgentsTrainerProcessSettings ())
```

[Разбор связанной реализации](symbols-0254.md#sym-253335)

Комментарий исходника

```
Begins the training process with the provided settings.

@param Recording								The data to train on.
@param FlowMatchingTrainerSettings			The settings for this trainer.
@param FlowMatchingTrainerTrainingSettings	The training settings for this network.
@param FlowMatchingTrainerPathSettings		The path settings used by the flow matching trainer.
```

<a id="sym-253556"></a>

## ULearningAgentsFlowMatchingTrainer::EndTraining

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsFlowMatchingTrainer.h, строка 258 · prototype

```
UE_API void ULearningAgentsFlowMatchingTrainer::EndTraining()
```

[Разбор связанной реализации](symbols-0254.md#sym-253343)

Комментарий исходника

```
Stops the training process.
```

<a id="sym-253557"></a>

## ULearningAgentsFlowMatchingTrainer::IterateTraining

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsFlowMatchingTrainer.h, строка 262 · prototype

```
UE_API void ULearningAgentsFlowMatchingTrainer::IterateTraining()
```

[Разбор связанной реализации](symbols-0254.md#sym-253344)

Комментарий исходника

```
Iterates the training process and gets the updated Denoiser network.
```

<a id="sym-253558"></a>

## ULearningAgentsFlowMatchingTrainer::RunTraining

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsFlowMatchingTrainer.h, строка 274 · prototype

```
UE_API void ULearningAgentsFlowMatchingTrainer::RunTraining(const ULearningAgentsRecording * Recording,const FLearningAgentsFlowMatchingTrainerSettings & FlowMatchingTrainerSettings=FLearningAgentsFlowMatchingTrainerSettings (),const FLearningAgentsFlowMatchingTrainerTrainingSettings & FlowMatchingTrainerTrainingSettings=FLearningAgentsFlowMatchingTrainerTrainingSettings (),const FLearningAgentsTrainerProcessSettings & FlowMatchingTrainerPathSettings=FLearningAgentsTrainerProcessSettings ())
```

[Разбор связанной реализации](symbols-0254.md#sym-253345)

Комментарий исходника

```
Convenience function that runs a basic training loop. If training has not been started, it will start it. On
each following call to this function, it will call IterateTraining.

@param Recording								The data to train on.
@param FlowMatchingTrainerSettings			The settings for this trainer.
@param FlowMatchingTrainerTrainingSettings	The training settings for this network.
@param FlowMatchingTrainerPathSettings		The path settings used by the flow matching trainer.
```

<a id="sym-253559"></a>

## ULearningAgentsFlowMatchingTrainer::ExportToFile

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsFlowMatchingTrainer.h, строка 289 · prototype

```
UE_API void ULearningAgentsFlowMatchingTrainer::ExportToFile(UE::Learning::FFileTrainer & FileTrainer,const ULearningAgentsRecording * Recording,const FLearningAgentsFlowMatchingTrainerSettings & FlowMatchingTrainerSettings,const FLearningAgentsFlowMatchingTrainerTrainingSettings & FlowMatchingTrainerTrainingSettings,UE::Learning::ETrainerExportFlags ExportFlags)
```

[Разбор связанной реализации](symbols-0254.md#sym-253336)

Комментарий исходника

```
Exports training materials to file, only performing work needed for the requested export flags.
Skips expensive replay buffer construction when not exporting replay buffers.

@param Recording							The data to export.
@param FlowMatchingTrainerSettings		The settings for this trainer.
@param FlowMatchingTrainerTrainingSettings	The training settings for this network.
@param ExportFlags						Which sections to export.
```

<a id="sym-253560"></a>

## ULearningAgentsFlowMatchingTrainer::CreateSchemaConfig

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsFlowMatchingTrainer.h, строка 318 · prototype

```
UE_API TSharedRef<FJsonObject> ULearningAgentsFlowMatchingTrainer::CreateSchemaConfig(const int32 ObservationSchemaId=0,const int32 ActionSchemaId=0) const
```

[Разбор связанной реализации](symbols-0254.md#sym-253337)

<a id="sym-253561"></a>

## ULearningAgentsFlowMatchingTrainer::CreateDataConfig

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsFlowMatchingTrainer.h, строка 319 · prototype

```
UE_API TSharedRef<FJsonObject> ULearningAgentsFlowMatchingTrainer::CreateDataConfig() const
```

[Разбор связанной реализации](symbols-0254.md#sym-253338)

<a id="sym-253562"></a>

## ULearningAgentsFlowMatchingTrainer::CreateModelConfig

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsFlowMatchingTrainer.h, строка 320 · prototype

```
UE_API TSharedRef<FJsonObject> ULearningAgentsFlowMatchingTrainer::CreateModelConfig() const
```

[Разбор связанной реализации](symbols-0254.md#sym-253339)

<a id="sym-253563"></a>

## ULearningAgentsFlowMatchingTrainer::CreateTrainerConfig

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsFlowMatchingTrainer.h, строка 321 · prototype

```
UE_API TSharedRef<FJsonObject> ULearningAgentsFlowMatchingTrainer::CreateTrainerConfig(const FLearningAgentsFlowMatchingTrainerTrainingSettings & TrainingSettings) const
```

[Разбор связанной реализации](symbols-0254.md#sym-253340)

<a id="sym-253564"></a>

## ULearningAgentsFlowMatchingTrainer::SendConfigs

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsFlowMatchingTrainer.h, строка 322 · prototype

```
UE_API void ULearningAgentsFlowMatchingTrainer::SendConfigs(const TSharedRef<FJsonObject> & DataConfigObject,const TSharedRef<FJsonObject> & ModelConfigObject,const TSharedRef<FJsonObject> & TrainerConfigObject)
```

[Разбор связанной реализации](symbols-0254.md#sym-253341)

<a id="sym-253565"></a>

## ULearningAgentsFlowMatchingTrainer::DoneTraining

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsFlowMatchingTrainer.h, строка 324 · prototype

```
UE_API void ULearningAgentsFlowMatchingTrainer::DoneTraining()
```

[Разбор связанной реализации](symbols-0254.md#sym-253342)

<a id="sym-253566"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsGym.h, строка 15 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FOnGymInitializedSignature)
```

Явное объявление · строки 15–15

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnGymInitializedSignature). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-253567"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsGym.h, строка 16 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FOnBeginGymResetSignature)
```

Явное объявление · строки 16–16

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnBeginGymResetSignature). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-253568"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsGym.h, строка 17 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FOnPostGymResetSignature)
```

Явное объявление · строки 17–17

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPostGymResetSignature). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-253569"></a>

## ALearningAgentsGymBase::ALearningAgentsGymBase

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsGym.h, строка 30 · prototype

```
UE_API ALearningAgentsGymBase::ALearningAgentsGymBase()
```

[Разбор связанной реализации](symbols-0254.md#sym-253348)

<a id="sym-253570"></a>

## ALearningAgentsGymBase::Initialize

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsGym.h, строка 34 · prototype

```
UE_API void ALearningAgentsGymBase::Initialize()
```

[Разбор связанной реализации](symbols-0254.md#sym-253349)

Комментарий исходника

```
Initializes the gym at the start of training.
```

<a id="sym-253571"></a>

## ALearningAgentsGymBase::Reset

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsGym.h, строка 38 · prototype

```
UE_API void ALearningAgentsGymBase::Reset()
```

[Разбор связанной реализации](symbols-0254.md#sym-253350)

Комментарий исходника

```
Resets the gym for a new training episode.
```

<a id="sym-253572"></a>

## ALearningAgentsGymBase::GetRandomStream

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsGym.h, строка 56 · prototype

```
UE_API void ALearningAgentsGymBase::GetRandomStream(FRandomStream & OutRandomStream) const
```

[Разбор связанной реализации](symbols-0254.md#sym-253351)

Комментарий исходника

```
Retrieves the current random stream used by the Gym.
```

<a id="sym-253573"></a>

## ALearningAgentsGymBase::GetRandomStream

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsGym.h, строка 59 · prototype

```
UE_API TSharedPtr<FRandomStream> ALearningAgentsGymBase::GetRandomStream() const
```

[Разбор связанной реализации](symbols-0254.md#sym-253352)

Комментарий исходника

```
Retrieves the current random stream used by the Gym.
```

<a id="sym-253574"></a>

## ALearningAgentsGymBase::SetRandomStream

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsGym.h, строка 62 · prototype

```
UE_API void ALearningAgentsGymBase::SetRandomStream(const TSharedPtr<FRandomStream> & InRandomStream)
```

[Разбор связанной реализации](symbols-0254.md#sym-253353)

Комментарий исходника

```
Sets the random stream used by the Gym.
```

<a id="sym-253575"></a>

## ALearningAgentsGymBase::IsMemberOfGym

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsGym.h, строка 65 · prototype

```
UE_API bool ALearningAgentsGymBase::IsMemberOfGym(TObjectPtr<AActor> Actor) const
```

[Разбор связанной реализации](symbols-0254.md#sym-253354)

Комментарий исходника

```
Checks if an actor is training in this gym.
```

<a id="sym-253576"></a>

## ALearningAgentsGymBase::GenerateRandomRotationInGym

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsGym.h, строка 68 · prototype

```
FRotator ALearningAgentsGymBase::GenerateRandomRotationInGym() const
```

Явное объявление · строки 68–68

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-253577"></a>

## ALearningAgentsGymBase::GenerateRandomLocationInGym

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsGym.h, строка 71 · prototype

```
FVector ALearningAgentsGymBase::GenerateRandomLocationInGym() const
```

Явное объявление · строки 71–71

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-253578"></a>

## ALearningAgentsGymBase::ProjectPointToGym

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsGym.h, строка 74 · prototype

```
FVector ALearningAgentsGymBase::ProjectPointToGym(const FVector & InPoint) const
```

Явное объявление · строки 74–74

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-253579"></a>

## ALearningAgentsGymBase::GetGymExtents

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsGym.h, строка 77 · prototype

```
void ALearningAgentsGymBase::GetGymExtents(FVector & OutMinExtents,FVector & OutMaxExtents) const
```

Явное объявление · строки 77–77

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-253580"></a>

## ALearningAgentsGymBase::PopulateLearningComponents

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsGym.h, строка 89 · prototype

```
UE_API void ALearningAgentsGymBase::PopulateLearningComponents()
```

[Разбор связанной реализации](symbols-0254.md#sym-253355)

<a id="sym-253581"></a>

## ALearningAgentsGymSimple::ALearningAgentsGymSimple

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsGymSimple.h, строка 22 · prototype

```
UE_API ALearningAgentsGymSimple::ALearningAgentsGymSimple()
```

[Разбор связанной реализации](symbols-0254.md#sym-253356)

<a id="sym-253582"></a>

## ALearningAgentsGymSimple::GetGymExtents

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsGymSimple.h, строка 27 · prototype

```
UE_API void ALearningAgentsGymSimple::GetGymExtents(FVector & OutMinExtents,FVector & OutMaxExtents) const
```

[Разбор связанной реализации](symbols-0254.md#sym-253357)

<a id="sym-253583"></a>

## ALearningAgentsGymSimple::GenerateRandomRotationInGym

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsGymSimple.h, строка 29 · prototype

```
UE_API FRotator ALearningAgentsGymSimple::GenerateRandomRotationInGym() const
```

[Разбор связанной реализации](symbols-0254.md#sym-253358)

<a id="sym-253584"></a>

## ALearningAgentsGymSimple::GenerateRandomLocationInGym

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsGymSimple.h, строка 31 · prototype

```
UE_API FVector ALearningAgentsGymSimple::GenerateRandomLocationInGym() const
```

[Разбор связанной реализации](symbols-0254.md#sym-253359)

<a id="sym-253585"></a>

## ALearningAgentsGymSimple::ProjectPointToGym

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsGymSimple.h, строка 33 · prototype

```
UE_API FVector ALearningAgentsGymSimple::ProjectPointToGym(const FVector & InPoint) const
```

[Разбор связанной реализации](symbols-0254.md#sym-253360)

<a id="sym-253586"></a>

## FSpawnGymInfo::GetCount

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsGymsManager.h, строка 30 · function

```
int32 FSpawnGymInfo::GetCount() const
```

AST · строки 30–33

```
32 Возвращает (SpawnCount < 0) ? 0 : SpawnCount
```

<a id="sym-253587"></a>

## ALearningAgentsGymsManager::ALearningAgentsGymsManager

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsGymsManager.h, строка 45 · prototype

```
UE_API ALearningAgentsGymsManager::ALearningAgentsGymsManager()
```

[Разбор связанной реализации](symbols-0254.md#sym-253361)

<a id="sym-253588"></a>

## ALearningAgentsGymsManager::Start

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsGymsManager.h, строка 58 · prototype

```
UE_API void ALearningAgentsGymsManager::Start()
```

[Разбор связанной реализации](symbols-0254.md#sym-253365)

Комментарий исходника

```
Spawns and initializes gym instances.
```

<a id="sym-253589"></a>

## ALearningAgentsGymsManager::GetGymsCount

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsGymsManager.h, строка 62 · prototype

```
UE_API int32 ALearningAgentsGymsManager::GetGymsCount() const
```

[Разбор связанной реализации](symbols-0254.md#sym-253363)

Комментарий исходника

```
Get the number of gyms managed by the GymsManager.
```

<a id="sym-253590"></a>

## ALearningAgentsGymsManager::InitializeRandomStream

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsGymsManager.h, строка 72 · prototype

```
UE_API void ALearningAgentsGymsManager::InitializeRandomStream()
```

[Разбор связанной реализации](symbols-0254.md#sym-253364)

<a id="sym-253591"></a>

## ALearningAgentsGymsManager::SpawnGyms

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsGymsManager.h, строка 74 · prototype

```
UE_API void ALearningAgentsGymsManager::SpawnGyms()
```

[Разбор связанной реализации](symbols-0254.md#sym-253362)

<a id="sym-253592"></a>

## FLearningAgentsImitationTrainerTrainingSettings::AsJsonConfig

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsImitationTrainer.h, строка 212 · prototype

```
UE_API TSharedRef<FJsonObject> FLearningAgentsImitationTrainerTrainingSettings::AsJsonConfig() const
```

[Разбор связанной реализации](symbols-0254.md#sym-253366)

<a id="sym-253593"></a>

## ULearningAgentsImitationTrainer::ULearningAgentsImitationTrainer

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsImitationTrainer.h, строка 233 · prototype

```
UE_API ULearningAgentsImitationTrainer::ULearningAgentsImitationTrainer()
```

[Разбор связанной реализации](symbols-0254.md#sym-253367)

Комментарий исходника

```
These constructors/destructors are needed to make forward declarations happy
```

<a id="sym-253594"></a>

## ULearningAgentsImitationTrainer::ULearningAgentsImitationTrainer

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsImitationTrainer.h, строка 234 · prototype

```
UE_API ULearningAgentsImitationTrainer::ULearningAgentsImitationTrainer(FVTableHelper & Helper)
```

[Разбор связанной реализации](symbols-0254.md#sym-253368)

<a id="sym-253595"></a>

## ULearningAgentsImitationTrainer::~ULearningAgentsImitationTrainer

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsImitationTrainer.h, строка 235 · prototype

```
UE_API ULearningAgentsImitationTrainer::~ULearningAgentsImitationTrainer()
```

[Разбор связанной реализации](symbols-0254.md#sym-253369)

<a id="sym-253596"></a>

## ULearningAgentsImitationTrainer::BeginDestroy

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsImitationTrainer.h, строка 238 · prototype

```
UE_API void ULearningAgentsImitationTrainer::BeginDestroy()
```

[Разбор связанной реализации](symbols-0254.md#sym-253370)

Комментарий исходника

```
Will automatically call EndTraining if training is still in-progress when the object is destroyed.
```

<a id="sym-253597"></a>

## ULearningAgentsImitationTrainer::MakeImitationTrainer

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsImitationTrainer.h, строка 251 · prototype

```
UE_API ULearningAgentsImitationTrainer * ULearningAgentsImitationTrainer::MakeImitationTrainer(ULearningAgentsManager * & InManager,ULearningAgentsInteractor * & InInteractor,ULearningAgentsPolicy * & InPolicy,const FLearningAgentsCommunicator & Communicator,TSubclassOf<ULearningAgentsImitationTrainer> Class,const FName Name=TEXT ("ImitationTrainer"))
```

[Разбор связанной реализации](symbols-0254.md#sym-253371)

Комментарий исходника

```
Constructs the imitation trainer and runs the setup functions.

@param InManager			The agent manager we are using.
@param InInteractor		The agent interactor we are recording with.
@param InPolicy			The policy we are using.
@param Communicator		The communicator.
@param Class				The trainer class.
@param Name				The trainer name.
```

<a id="sym-253598"></a>

## ULearningAgentsImitationTrainer::SetupImitationTrainer

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsImitationTrainer.h, строка 267 · prototype

```
UE_API void ULearningAgentsImitationTrainer::SetupImitationTrainer(ULearningAgentsManager * InManager,ULearningAgentsInteractor * InInteractor,ULearningAgentsPolicy * InPolicy,const FLearningAgentsCommunicator & Communicator)
```

[Разбор связанной реализации](symbols-0254.md#sym-253372)

Комментарий исходника

```
Initializes the imitation trainer and runs the setup functions.

@param InManager			The agent manager we are using.
@param InInteractor		The agent interactor we are recording with.
@param InPolicy			The policy we are using.
@param InCommunicator	The communicator.
```

<a id="sym-253599"></a>

## ULearningAgentsImitationTrainer::IsTraining

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsImitationTrainer.h, строка 275 · prototype

```
UE_API bool ULearningAgentsImitationTrainer::IsTraining() const
```

[Разбор связанной реализации](symbols-0254.md#sym-253383)

Комментарий исходника

```
Returns true if the trainer is currently training; Otherwise, false.
```

<a id="sym-253600"></a>

## ULearningAgentsImitationTrainer::HasTrainingFailed

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsImitationTrainer.h, строка 284 · prototype

```
UE_API bool ULearningAgentsImitationTrainer::HasTrainingFailed() const
```

[Разбор связанной реализации](symbols-0254.md#sym-253384)

Комментарий исходника

```
Returns true if the trainer has failed to communicate with the external training process. This can be used in
combination with RunTraining to avoid filling the logs with errors.

@returns				True if the training has failed. Otherwise, false.
```

<a id="sym-253601"></a>

## ULearningAgentsImitationTrainer::BeginTraining

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsImitationTrainer.h, строка 295 · prototype

```
UE_API void ULearningAgentsImitationTrainer::BeginTraining(const ULearningAgentsRecording * Recording,const FLearningAgentsImitationTrainerSettings & ImitationTrainerSettings=FLearningAgentsImitationTrainerSettings (),const FLearningAgentsImitationTrainerTrainingSettings & ImitationTrainerTrainingSettings=FLearningAgentsImitationTrainerTrainingSettings (),const FLearningAgentsTrainerProcessSettings & ImitationTrainerPathSettings=FLearningAgentsTrainerProcessSettings ())
```

[Разбор связанной реализации](symbols-0254.md#sym-253373)

Комментарий исходника

```
Begins the training process with the provided settings.

@param Recording							The data to train on.
@param ImitationTrainerSettings			The settings for this trainer.
@param ImitationTrainerTrainingSettings	The training settings for this network.
@param ImitationTrainerPathSettings		The path settings used by the imitation trainer.
```

<a id="sym-253602"></a>

## ULearningAgentsImitationTrainer::EndTraining

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsImitationTrainer.h, строка 303 · prototype

```
UE_API void ULearningAgentsImitationTrainer::EndTraining()
```

[Разбор связанной реализации](symbols-0254.md#sym-253380)

Комментарий исходника

```
Stops the training process.
```

<a id="sym-253603"></a>

## ULearningAgentsImitationTrainer::IterateTraining

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsImitationTrainer.h, строка 307 · prototype

```
UE_API void ULearningAgentsImitationTrainer::IterateTraining()
```

[Разбор связанной реализации](symbols-0254.md#sym-253381)

Комментарий исходника

```
Iterates the training process and gets the updated policy network.
```

<a id="sym-253604"></a>

## ULearningAgentsImitationTrainer::RunTraining

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsImitationTrainer.h, строка 319 · prototype

```
UE_API void ULearningAgentsImitationTrainer::RunTraining(const ULearningAgentsRecording * Recording,const FLearningAgentsImitationTrainerSettings & ImitationTrainerSettings=FLearningAgentsImitationTrainerSettings (),const FLearningAgentsImitationTrainerTrainingSettings & ImitationTrainerTrainingSettings=FLearningAgentsImitationTrainerTrainingSettings (),const FLearningAgentsTrainerProcessSettings & ImitationTrainerPathSettings=FLearningAgentsTrainerProcessSettings ())
```

[Разбор связанной реализации](symbols-0254.md#sym-253382)

Комментарий исходника

```
Convenience function that runs a basic training loop. If training has not been started, it will start it. On 
each following call to this function, it will call IterateTraining.

@param Recording							The data to train on.
@param ImitationTrainerSettings			The settings for this trainer.
@param ImitationTrainerTrainingSettings	The training settings for this network.
@param ImitationTrainerPathSettings		The path settings used by the imitation trainer.
```

<a id="sym-253605"></a>

## ULearningAgentsImitationTrainer::ExportToFile

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsImitationTrainer.h, строка 334 · prototype

```
UE_API void ULearningAgentsImitationTrainer::ExportToFile(UE::Learning::FFileTrainer & FileTrainer,const ULearningAgentsRecording * Recording,const FLearningAgentsImitationTrainerSettings & ImitationTrainerSettings,const FLearningAgentsImitationTrainerTrainingSettings & ImitationTrainerTrainingSettings,UE::Learning::ETrainerExportFlags ExportFlags)
```

[Разбор связанной реализации](symbols-0254.md#sym-253374)

Комментарий исходника

```
Exports training materials to file, only performing work needed for the requested export flags.
Skips expensive replay buffer construction when not exporting replay buffers.

@param Recording							The data to export.
@param ImitationTrainerSettings			The settings for this trainer.
@param ImitationTrainerTrainingSettings	The training settings for this network.
@param ExportFlags						Which sections to export.
```

<a id="sym-253606"></a>

## ULearningAgentsImitationTrainer::CreateDataConfig

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsImitationTrainer.h, строка 363 · prototype

```
UE_API TSharedRef<FJsonObject> ULearningAgentsImitationTrainer::CreateDataConfig() const
```

[Разбор связанной реализации](symbols-0254.md#sym-253375)

<a id="sym-253607"></a>

## ULearningAgentsImitationTrainer::CreateModelConfig

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsImitationTrainer.h, строка 364 · prototype

```
UE_API TSharedRef<FJsonObject> ULearningAgentsImitationTrainer::CreateModelConfig() const
```

[Разбор связанной реализации](symbols-0254.md#sym-253376)

<a id="sym-253608"></a>

## ULearningAgentsImitationTrainer::CreateTrainerConfig

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsImitationTrainer.h, строка 365 · prototype

```
UE_API TSharedRef<FJsonObject> ULearningAgentsImitationTrainer::CreateTrainerConfig(const FLearningAgentsImitationTrainerTrainingSettings & TrainingSettings) const
```

[Разбор связанной реализации](symbols-0254.md#sym-253377)

<a id="sym-253609"></a>

## ULearningAgentsImitationTrainer::SendConfigs

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsImitationTrainer.h, строка 366 · prototype

```
UE_API void ULearningAgentsImitationTrainer::SendConfigs(const TSharedRef<FJsonObject> & DataConfigObject,const TSharedRef<FJsonObject> & ModelConfigObject,const TSharedRef<FJsonObject> & TrainerConfigObject)
```

[Разбор связанной реализации](symbols-0254.md#sym-253378)

<a id="sym-253610"></a>

## ULearningAgentsImitationTrainer::DoneTraining

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsImitationTrainer.h, строка 368 · prototype

```
UE_API void ULearningAgentsImitationTrainer::DoneTraining()
```

[Разбор связанной реализации](symbols-0254.md#sym-253379)

<a id="sym-253611"></a>

## ILearningAgentsLearningComponentInterface::InitializeLearningComponent

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsLearningComponentInterface.h, строка 24 · prototype

```
void ILearningAgentsLearningComponentInterface::InitializeLearningComponent()
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-253612"></a>

## ILearningAgentsLearningComponentInterface::ResetLearningComponent

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsLearningComponentInterface.h, строка 28 · prototype

```
void ILearningAgentsLearningComponentInterface::ResetLearningComponent()
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-253613"></a>

## FLearningAgentsPPOTrainingSettings::AsJsonConfig

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsPPOTrainer.h, строка 259 · prototype

```
UE_API TSharedRef<FJsonObject> FLearningAgentsPPOTrainingSettings::AsJsonConfig() const
```

[Разбор связанной реализации](symbols-0254.md#sym-253388)

<a id="sym-253614"></a>

## ULearningAgentsPPOTrainer::ULearningAgentsPPOTrainer

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsPPOTrainer.h, строка 271 · prototype

```
UE_API ULearningAgentsPPOTrainer::ULearningAgentsPPOTrainer()
```

[Разбор связанной реализации](symbols-0254.md#sym-253385)

Комментарий исходника

```
These constructors/destructors are needed to make forward declarations happy
```

<a id="sym-253615"></a>

## ULearningAgentsPPOTrainer::ULearningAgentsPPOTrainer

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsPPOTrainer.h, строка 272 · prototype

```
UE_API ULearningAgentsPPOTrainer::ULearningAgentsPPOTrainer(FVTableHelper & Helper)
```

[Разбор связанной реализации](symbols-0254.md#sym-253386)

<a id="sym-253616"></a>

## ULearningAgentsPPOTrainer::~ULearningAgentsPPOTrainer

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsPPOTrainer.h, строка 273 · prototype

```
UE_API ULearningAgentsPPOTrainer::~ULearningAgentsPPOTrainer()
```

[Разбор связанной реализации](symbols-0254.md#sym-253387)

<a id="sym-253617"></a>

## ULearningAgentsPPOTrainer::BeginDestroy

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsPPOTrainer.h, строка 276 · prototype

```
UE_API void ULearningAgentsPPOTrainer::BeginDestroy()
```

[Разбор связанной реализации](symbols-0254.md#sym-253389)

Комментарий исходника

```
Will automatically call EndTraining if training is still in-progress when the object is destroyed.
```

<a id="sym-253618"></a>

## ULearningAgentsPPOTrainer::MakePPOTrainer

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsPPOTrainer.h, строка 292 · prototype

```
UE_API ULearningAgentsPPOTrainer * ULearningAgentsPPOTrainer::MakePPOTrainer(ULearningAgentsManager * & InManager,ULearningAgentsInteractor * & InInteractor,ULearningAgentsTrainingEnvironment * & InTrainingEnvironment,ULearningAgentsPolicy * & InPolicy,ULearningAgentsCritic * & InCritic,const FLearningAgentsCommunicator & Communicator,TSubclassOf<ULearningAgentsPPOTrainer> Class,const FName Name=TEXT ("PPOTrainer"),const FLearningAgentsPPOTrainerSettings & TrainerSettings=FLearningAgentsPPOTrainerSettings ())
```

[Разбор связанной реализации](symbols-0254.md#sym-253390)

Комментарий исходника

```
Constructs the trainer.

@param InManager				The agent manager we are using.
@param InInteractor			The agent interactor we are training with.
@param InTrainingEnvironment	The training environment.
@param InPolicy				The policy to be trained.
@param InCritic				The critic to be trained.
@param Communicator			The communicator.
@param Class					The trainer class.
@param Name					The trainer name.
@param TrainerSettings		The trainer settings to use.
```

<a id="sym-253619"></a>

## ULearningAgentsPPOTrainer::SetupPPOTrainer

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsPPOTrainer.h, строка 315 · prototype

```
UE_API void ULearningAgentsPPOTrainer::SetupPPOTrainer(ULearningAgentsManager * & InManager,ULearningAgentsInteractor * & InInteractor,ULearningAgentsTrainingEnvironment * & InTrainingEnvironment,ULearningAgentsPolicy * & InPolicy,ULearningAgentsCritic * & InCritic,const FLearningAgentsCommunicator & Communicator,const FLearningAgentsPPOTrainerSettings & TrainerSettings=FLearningAgentsPPOTrainerSettings ())
```

[Разбор связанной реализации](symbols-0254.md#sym-253391)

Комментарий исходника

```
Initializes the trainer.

@param InManager				The agent manager we are using.
@param InInteractor			The agent interactor we are training with.
@param InTrainingEnvironment	The training environment.
@param InPolicy				The policy to be trained.
@param InCritic				The critic to be trained.
@param InCommunicator		The communicator.
@param TrainerSettings		The trainer settings to use.
```

<a id="sym-253620"></a>

## ULearningAgentsPPOTrainer::OnAgentsAdded_Implementation

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsPPOTrainer.h, строка 327 · prototype

```
UE_API void ULearningAgentsPPOTrainer::OnAgentsAdded_Implementation(const TArray<int32> & AgentIds)
```

[Разбор связанной реализации](symbols-0254.md#sym-253392)

Комментарий исходника

```
~ Begin ULearningAgentsManagerListener Interface
```

<a id="sym-253621"></a>

## ULearningAgentsPPOTrainer::OnAgentsRemoved_Implementation

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsPPOTrainer.h, строка 328 · prototype

```
UE_API void ULearningAgentsPPOTrainer::OnAgentsRemoved_Implementation(const TArray<int32> & AgentIds)
```

[Разбор связанной реализации](symbols-0254.md#sym-253393)

<a id="sym-253622"></a>

## ULearningAgentsPPOTrainer::OnAgentsReset_Implementation

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsPPOTrainer.h, строка 329 · prototype

```
UE_API void ULearningAgentsPPOTrainer::OnAgentsReset_Implementation(const TArray<int32> & AgentIds)
```

[Разбор связанной реализации](symbols-0254.md#sym-253394)

<a id="sym-253623"></a>

## ULearningAgentsPPOTrainer::IsTraining

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsPPOTrainer.h, строка 337 · prototype

```
UE_API const bool ULearningAgentsPPOTrainer::IsTraining() const
```

[Разбор связанной реализации](symbols-0254.md#sym-253395)

Комментарий исходника

```
Returns true if the trainer is currently training; Otherwise, false.
```

<a id="sym-253624"></a>

## ULearningAgentsPPOTrainer::BeginTraining

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsPPOTrainer.h, строка 347 · prototype

```
UE_API void ULearningAgentsPPOTrainer::BeginTraining(const FLearningAgentsPPOTrainingSettings & TrainerTrainingSettings=FLearningAgentsPPOTrainingSettings (),const FLearningAgentsTrainingGameSettings & TrainingGameSettings=FLearningAgentsTrainingGameSettings (),const bool bResetAgentsOnBegin=true)
```

[Разбор связанной реализации](symbols-0254.md#sym-253396)

Комментарий исходника

```
Begins the training process with the provided settings.

@param TrainerTrainingSettings	The settings for this training run.
@param TrainingGameSettings		The settings that will affect the game's simulation.
@param bResetAgentsOnBegin		If true, reset all agents at the beginning of training.
```

<a id="sym-253625"></a>

## ULearningAgentsPPOTrainer::EndTraining

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsPPOTrainer.h, строка 354 · prototype

```
UE_API void ULearningAgentsPPOTrainer::EndTraining()
```

[Разбор связанной реализации](symbols-0254.md#sym-253401)

Комментарий исходника

```
Stops the training process.
```

<a id="sym-253626"></a>

## ULearningAgentsPPOTrainer::ProcessExperience

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsPPOTrainer.h, строка 365 · prototype

```
UE_API void ULearningAgentsPPOTrainer::ProcessExperience(const bool bResetAgentsOnUpdate=true)
```

[Разбор связанной реализации](symbols-0254.md#sym-253402)

Комментарий исходника

```
Call this function at the end of each step of your training loop. This takes the current observations/actions/
rewards and moves them into the episode experience buffer. All agents with full episode buffers or those which
have been signaled complete will be reset. If enough experience is gathered, it will be sent to the training
process and an iteration of training will be run and the updated policy will be synced back.

@param bResetAgentsOnUpdate				If true, reset all agents whenever an updated policy is received.
```

<a id="sym-253627"></a>

## ULearningAgentsPPOTrainer::RunTraining

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsPPOTrainer.h, строка 378 · prototype

```
UE_API void ULearningAgentsPPOTrainer::RunTraining(const FLearningAgentsPPOTrainingSettings & TrainerTrainingSettings=FLearningAgentsPPOTrainingSettings (),const FLearningAgentsTrainingGameSettings & TrainingGameSettings=FLearningAgentsTrainingGameSettings (),const bool bResetAgentsOnBegin=true,const bool bResetAgentsOnUpdate=true)
```

[Разбор связанной реализации](symbols-0254.md#sym-253403)

Комментарий исходника

```
Convenience function that runs a basic training loop. If training has not been started, it will start it, and
then call RunInference. On each following call to this function, it will call GatherRewards,
GatherCompletions, and ProcessExperience, followed by RunInference.

@param TrainerTrainingSettings			The settings for this training run.
@param TrainingGameSettings				The settings that will affect the game's simulation.
@param bResetAgentsOnBegin				If true, reset all agents at the beginning of training.
@param bResetAgentsOnUpdate				If true, reset all agents whenever an updated policy is received.
```

<a id="sym-253628"></a>

## ULearningAgentsPPOTrainer::GetEpisodeStepNum

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsPPOTrainer.h, строка 391 · prototype

```
UE_API int32 ULearningAgentsPPOTrainer::GetEpisodeStepNum(const int32 AgentId) const
```

[Разбор связанной реализации](symbols-0254.md#sym-253404)

Комментарий исходника

```
Gets the number of step recorded in an episode for the given agent.

@param AgentId	The AgentId to look-up the number of recorded episode steps for
@returns			The number of recorded episode steps
```

<a id="sym-253629"></a>

## ULearningAgentsPPOTrainer::HasTrainingFailed

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsPPOTrainer.h, строка 400 · prototype

```
UE_API bool ULearningAgentsPPOTrainer::HasTrainingFailed() const
```

[Разбор связанной реализации](symbols-0254.md#sym-253405)

Комментарий исходника

```
Returns true if the trainer has failed to communicate with the external training process. This can be used in
combination with RunTraining to avoid filling the logs with errors.

@returns				True if the training has failed. Otherwise, false.
```

<a id="sym-253630"></a>

## ULearningAgentsPPOTrainer::CreateDataConfig

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsPPOTrainer.h, строка 440 · prototype

```
UE_API TSharedRef<FJsonObject> ULearningAgentsPPOTrainer::CreateDataConfig() const
```

[Разбор связанной реализации](symbols-0254.md#sym-253397)

Комментарий исходника

```
The data config contains the info needed to create the neural network models and the supporting data buffers.
These need to stay synchronized between UE and the trainer process, otherwise we will run into memory errors.
```

<a id="sym-253631"></a>

## ULearningAgentsPPOTrainer::CreateTrainerConfig

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsPPOTrainer.h, строка 446 · prototype

```
UE_API TSharedRef<FJsonObject> ULearningAgentsPPOTrainer::CreateTrainerConfig(const FLearningAgentsPPOTrainingSettings & TrainingSettings) const
```

[Разбор связанной реализации](symbols-0254.md#sym-253398)

Комментарий исходника

```
The trainer config contains the info needed run our specific training algorithm.
In theory, most of these values can be easily overridden on the trainer process side without causing any errors.
```

<a id="sym-253632"></a>

## ULearningAgentsPPOTrainer::SendConfigs

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsPPOTrainer.h, строка 448 · prototype

```
UE_API void ULearningAgentsPPOTrainer::SendConfigs(const TSharedRef<FJsonObject> & DataConfigObject,const TSharedRef<FJsonObject> & TrainerConfigObject)
```

[Разбор связанной реализации](symbols-0254.md#sym-253399)

<a id="sym-253633"></a>

## ULearningAgentsPPOTrainer::DoneTraining

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsPPOTrainer.h, строка 450 · prototype

```
UE_API void ULearningAgentsPPOTrainer::DoneTraining()
```

[Разбор связанной реализации](symbols-0254.md#sym-253400)

<a id="sym-253634"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsRecorder.h, строка 19 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FOnRecordingBeginSignature)
```

Явное объявление · строки 19–19

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnRecordingBeginSignature). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-253635"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsRecorder.h, строка 20 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FOnRecordingEndSignature)
```

Явное объявление · строки 20–20

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnRecordingEndSignature). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-253636"></a>

## FLearningAgentsRecorderPathSettings::FLearningAgentsRecorderPathSettings

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsRecorder.h, строка 33 · prototype

```
UE_API FLearningAgentsRecorderPathSettings::FLearningAgentsRecorderPathSettings()
```

[Разбор связанной реализации](symbols-0254.md#sym-253406)

<a id="sym-253637"></a>

## ULearningAgentsRecorder::ULearningAgentsRecorder

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsRecorder.h, строка 54 · prototype

```
UE_API ULearningAgentsRecorder::ULearningAgentsRecorder()
```

[Разбор связанной реализации](symbols-0254.md#sym-253417)

Комментарий исходника

```
These constructors/destructors are needed to make forward declarations happy
```

<a id="sym-253638"></a>

## ULearningAgentsRecorder::ULearningAgentsRecorder

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsRecorder.h, строка 55 · prototype

```
UE_API ULearningAgentsRecorder::ULearningAgentsRecorder(FVTableHelper & Helper)
```

[Разбор связанной реализации](symbols-0254.md#sym-253418)

<a id="sym-253639"></a>

## ULearningAgentsRecorder::~ULearningAgentsRecorder

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsRecorder.h, строка 56 · prototype

```
UE_API ULearningAgentsRecorder::~ULearningAgentsRecorder()
```

[Разбор связанной реализации](symbols-0254.md#sym-253419)

<a id="sym-253640"></a>

## ULearningAgentsRecorder::BeginDestroy

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsRecorder.h, строка 59 · prototype

```
UE_API void ULearningAgentsRecorder::BeginDestroy()
```

[Разбор связанной реализации](symbols-0254.md#sym-253420)

Комментарий исходника

```
Will automatically call EndRecording if recording is still in-progress when the object is destroyed.
```

<a id="sym-253641"></a>

## ULearningAgentsRecorder::MakeRecorder

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsRecorder.h, строка 74 · prototype

```
UE_API ULearningAgentsRecorder * ULearningAgentsRecorder::MakeRecorder(ULearningAgentsManager * & InManager,ULearningAgentsInteractor * & InInteractor,TSubclassOf<ULearningAgentsRecorder> Class,const FName Name=TEXT ("Recorder"),const FLearningAgentsRecorderPathSettings & RecorderPathSettings=FLearningAgentsRecorderPathSettings (),ULearningAgentsRecording * RecordingAsset=nullptr,bool bReinitializeRecording=true)
```

[Разбор связанной реализации](symbols-0254.md#sym-253421)

Комментарий исходника

```
Constructs this object and runs the setup functions for the underlying data storage.

@param InManager					The agent manager we are using.
@param InInteractor				The agent interactor we are recording with.
@param Class						The recorder class
@param Name						The recorder class
@param RecorderPathSettings		The path settings used by the recorder.
@param RecordingAsset			Optional recording asset to use. If not provided or bReinitializeRecording is 
								set then a new recording object will be created.
@pram bReinitializeRecording		If to reinitialize the recording asset
```

<a id="sym-253642"></a>

## ULearningAgentsRecorder::SetupRecorder

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsRecorder.h, строка 94 · prototype

```
UE_API void ULearningAgentsRecorder::SetupRecorder(ULearningAgentsManager * & InManager,ULearningAgentsInteractor * & InInteractor,const FLearningAgentsRecorderPathSettings & RecorderPathSettings=FLearningAgentsRecorderPathSettings (),ULearningAgentsRecording * RecordingAsset=nullptr,bool bReinitializeRecording=true)
```

[Разбор связанной реализации](symbols-0254.md#sym-253422)

Комментарий исходника

```
Initializes this object and runs the setup functions for the underlying data storage.

@param InManager					The agent manager we are using.
@param InInteractor				The agent interactor we are recording with.
@param RecorderPathSettings		The path settings used by the recorder.
@param RecordingAsset			Optional recording asset to use. If not provided or bReinitializeRecording is
								set then a new recording object will be created.
@pram bReinitializeRecording		If to reinitialize the recording asset
```

<a id="sym-253643"></a>

## ULearningAgentsRecorder::OnAgentsRemoved_Implementation

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsRecorder.h, строка 104 · prototype

```
UE_API void ULearningAgentsRecorder::OnAgentsRemoved_Implementation(const TArray<int32> & AgentIds)
```

[Разбор связанной реализации](symbols-0254.md#sym-253423)

Комментарий исходника

```
~ Begin ULearningAgentsManagerListener Interface
```

<a id="sym-253644"></a>

## ULearningAgentsRecorder::OnAgentsReset_Implementation

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsRecorder.h, строка 105 · prototype

```
UE_API void ULearningAgentsRecorder::OnAgentsReset_Implementation(const TArray<int32> & AgentIds)
```

[Разбор связанной реализации](symbols-0254.md#sym-253424)

<a id="sym-253645"></a>

## ULearningAgentsRecorder::BeginRecording

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsRecorder.h, строка 113 · prototype

```
UE_API void ULearningAgentsRecorder::BeginRecording()
```

[Разбор связанной реализации](symbols-0254.md#sym-253429)

Комментарий исходника

```
Begins the recording of the observations and actions of each added agent.
```

<a id="sym-253646"></a>

## ULearningAgentsRecorder::EndRecording

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsRecorder.h, строка 117 · prototype

```
UE_API void ULearningAgentsRecorder::EndRecording()
```

[Разбор связанной реализации](symbols-0254.md#sym-253427)

Комментарий исходника

```
Ends the recording of the observations and actions of each agent and stores them in the current recording object.
```

<a id="sym-253647"></a>

## ULearningAgentsRecorder::EndRecordingAndDiscard

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsRecorder.h, строка 121 · prototype

```
UE_API void ULearningAgentsRecorder::EndRecordingAndDiscard()
```

[Разбор связанной реализации](symbols-0254.md#sym-253428)

Комментарий исходника

```
Ends the recording of the observations and actions of each agent and discards them.
```

<a id="sym-253648"></a>

## ULearningAgentsRecorder::IsRecording

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsRecorder.h, строка 125 · prototype

```
UE_API bool ULearningAgentsRecorder::IsRecording() const
```

[Разбор связанной реализации](symbols-0254.md#sym-253426)

Комментарий исходника

```
Returns true if recording is active; Otherwise, false.
```

<a id="sym-253649"></a>

## ULearningAgentsRecorder::AddExperience

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsRecorder.h, строка 141 · prototype

```
UE_API void ULearningAgentsRecorder::AddExperience()
```

[Разбор связанной реализации](symbols-0254.md#sym-253425)

Комментарий исходника

```
While recording, adds the current buffered observations and actions of the added agents to the internal buffer. Call this after 
GatherObservations and either EvaluateAgentController (if recording a human/AI demonstration) or DecodeAndSampleActions (if recording from 
another policy).
```

<a id="sym-253650"></a>

## ULearningAgentsRecorder::GetRecordingAsset

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsRecorder.h, строка 145 · prototype

```
UE_API const ULearningAgentsRecording * ULearningAgentsRecorder::GetRecordingAsset() const
```

[Разбор связанной реализации](symbols-0254.md#sym-253430)

Комментарий исходника

```
Gets the current recording object. Note: this may be empty until EndRecording has been called.
```

<a id="sym-253651"></a>

## ULearningAgentsRecorder::GetInteractor

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsRecorder.h, строка 149 · prototype

```
UE_API ULearningAgentsInteractor * ULearningAgentsRecorder::GetInteractor() const
```

[Разбор связанной реализации](symbols-0254.md#sym-253431)

<a id="sym-253652"></a>

## ULearningAgentsRecorder::SaveSchemaConfig

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsRecorder.h, строка 156 · prototype

```
UE_API FLearningAgentsSchema ULearningAgentsRecorder::SaveSchemaConfig(const FString & FileName=TEXT ("schema-config.json"))
```

[Разбор связанной реализации](symbols-0254.md#sym-253432)

Комментарий исходника

```
Saves the schema config JSON to the recording directory with the given filename.
Defaults to "schema-config.json".
```

<a id="sym-253653"></a>

## ULearningAgentsRecorder::FAgentRecordBuffer::FAgentRecordBuffer

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsRecorder.h, строка 182 · prototype

```
ULearningAgentsRecorder::FAgentRecordBuffer::FAgentRecordBuffer()
```

[Разбор связанной реализации](symbols-0254.md#sym-253407)

<a id="sym-253654"></a>

## ULearningAgentsRecorder::FAgentRecordBuffer::FAgentRecordBuffer

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsRecorder.h, строка 183 · prototype

```
ULearningAgentsRecorder::FAgentRecordBuffer::FAgentRecordBuffer(const int32 InObservationCompatibilityHash,const int32 InActionCompatibilityHash,const UE::Learning::Observation::FSchema InObservationSchema,const UE::Learning::Observation::FSchemaElement InObservationSchemaElement,const UE::Learning::Action::FSchema InActionSchema,const UE::Learning::Action::FSchemaElement InActionSchemaElement)
```

[Разбор связанной реализации](symbols-0254.md#sym-253408)

<a id="sym-253655"></a>

## ULearningAgentsRecorder::FAgentRecordBuffer::GetObservation

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsRecorder.h, строка 202 · prototype

```
TLearningArrayView<1,float> ULearningAgentsRecorder::FAgentRecordBuffer::GetObservation(const int32 SampleIdx)
```

[Разбор связанной реализации](symbols-0254.md#sym-253409)

<a id="sym-253656"></a>

## ULearningAgentsRecorder::FAgentRecordBuffer::GetAction

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsRecorder.h, строка 203 · prototype

```
TLearningArrayView<1,float> ULearningAgentsRecorder::FAgentRecordBuffer::GetAction(const int32 SampleIdx)
```

[Разбор связанной реализации](symbols-0254.md#sym-253410)

<a id="sym-253657"></a>

## ULearningAgentsRecorder::FAgentRecordBuffer::GetObservation

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsRecorder.h, строка 204 · prototype

```
TLearningArrayView<1,const float> ULearningAgentsRecorder::FAgentRecordBuffer::GetObservation(const int32 SampleIdx) const
```

[Разбор связанной реализации](symbols-0254.md#sym-253411)

<a id="sym-253658"></a>

## ULearningAgentsRecorder::FAgentRecordBuffer::GetAction

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsRecorder.h, строка 205 · prototype

```
TLearningArrayView<1,const float> ULearningAgentsRecorder::FAgentRecordBuffer::GetAction(const int32 SampleIdx) const
```

[Разбор связанной реализации](symbols-0254.md#sym-253412)

<a id="sym-253659"></a>

## ULearningAgentsRecorder::FAgentRecordBuffer::IsEmpty

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsRecorder.h, строка 207 · prototype

```
bool ULearningAgentsRecorder::FAgentRecordBuffer::IsEmpty() const
```

[Разбор связанной реализации](symbols-0254.md#sym-253414)

<a id="sym-253660"></a>

## ULearningAgentsRecorder::FAgentRecordBuffer::Empty

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsRecorder.h, строка 209 · prototype

```
void ULearningAgentsRecorder::FAgentRecordBuffer::Empty()
```

[Разбор связанной реализации](symbols-0254.md#sym-253415)

<a id="sym-253661"></a>

## ULearningAgentsRecorder::FAgentRecordBuffer::Push

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsRecorder.h, строка 211 · prototype

```
void ULearningAgentsRecorder::FAgentRecordBuffer::Push(const TLearningArrayView<1,const float> Observation,const TLearningArrayView<1,const float> Action)
```

[Разбор связанной реализации](symbols-0254.md#sym-253413)

<a id="sym-253662"></a>

## ULearningAgentsRecorder::FAgentRecordBuffer::CopyToRecord

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsRecorder.h, строка 215 · prototype

```
void ULearningAgentsRecorder::FAgentRecordBuffer::CopyToRecord(FLearningAgentsRecord & Record) const
```

[Разбор связанной реализации](symbols-0254.md#sym-253416)

<a id="sym-253663"></a>

## UE::Learning::Agents::Recording::GetMagicNumber

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsRecording.h, строка 25 · prototype

```
UE_API int32 UE::Learning::Agents::Recording::GetMagicNumber()
```

[Разбор связанной реализации](symbols-0254.md#sym-253436)

<a id="sym-253664"></a>

## UE::Learning::Agents::Recording::GetVersionNumber

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsRecording.h, строка 26 · prototype

```
UE_API int32 UE::Learning::Agents::Recording::GetVersionNumber()
```

[Разбор связанной реализации](symbols-0254.md#sym-253437)

<a id="sym-253665"></a>

## ULearningAgentsRecording::ULearningAgentsRecording

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsRecording.h, строка 114 · prototype

```
UE_API ULearningAgentsRecording::ULearningAgentsRecording()
```

[Разбор связанной реализации](symbols-0254.md#sym-253433)

Комментарий исходника

```
These constructors/destructors are needed to make forward declarations happy
```

<a id="sym-253666"></a>

## ULearningAgentsRecording::ULearningAgentsRecording

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsRecording.h, строка 115 · prototype

```
UE_API ULearningAgentsRecording::ULearningAgentsRecording(FVTableHelper & Helper)
```

[Разбор связанной реализации](symbols-0254.md#sym-253434)

<a id="sym-253667"></a>

## ULearningAgentsRecording::~ULearningAgentsRecording

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsRecording.h, строка 116 · prototype

```
UE_API ULearningAgentsRecording::~ULearningAgentsRecording()
```

[Разбор связанной реализации](symbols-0254.md#sym-253435)

<a id="sym-253668"></a>

## ULearningAgentsRecording::ResetRecording

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsRecording.h, строка 122 · prototype

```
UE_API void ULearningAgentsRecording::ResetRecording()
```

[Разбор связанной реализации](symbols-0254.md#sym-253438)

Комментарий исходника

```
Resets this recording asset to be empty.
```

<a id="sym-253669"></a>

## ULearningAgentsRecording::AppendRecording

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsRecording.h, строка 126 · prototype

```
UE_API void ULearningAgentsRecording::AppendRecording()
```

[Разбор связанной реализации](symbols-0254.md#sym-253439)

Комментарий исходника

```
Appends the recording from "RecordingFile" to this recording.
```

<a id="sym-253670"></a>

## ULearningAgentsRecording::AppendAllRecordingsFromFolder

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsRecording.h, строка 130 · prototype

```
UE_API void ULearningAgentsRecording::AppendAllRecordingsFromFolder()
```

[Разбор связанной реализации](symbols-0254.md#sym-253440)

Комментарий исходника

```
Appends all .record files from the specified folder to this recording asset
```

<a id="sym-253671"></a>

## ULearningAgentsRecording::AppendSchema

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsRecording.h, строка 134 · prototype

```
UE_API void ULearningAgentsRecording::AppendSchema()
```

[Разбор связанной реализации](symbols-0254.md#sym-253441)

Комментарий исходника

```
Appends the schema from "SchemaFile" to this recording.
```

<a id="sym-253672"></a>

## ULearningAgentsRecording::AppendSchemaFromFile

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsRecording.h, строка 138 · prototype

```
UE_API void ULearningAgentsRecording::AppendSchemaFromFile(const FName & SchemaName,const FFilePath & Schema)
```

[Разбор связанной реализации](symbols-0254.md#sym-253442)

Комментарий исходника

```
Append schema to this recording from a file.
```

<a id="sym-253673"></a>

## ULearningAgentsRecording::LoadRecordingFromFile

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsRecording.h, строка 142 · prototype

```
UE_API void ULearningAgentsRecording::LoadRecordingFromFile(const FFilePath & File,const FName & SchemaName,const FGameplayTag & Tag,TArray<FLearningAgentsRecord> & OutRecords)
```

[Разбор связанной реализации](symbols-0254.md#sym-253443)

Комментарий исходника

```
Load this recording from a file.
```

<a id="sym-253674"></a>

## ULearningAgentsRecording::SaveRecordingToFile

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsRecording.h, строка 146 · prototype

```
UE_API void ULearningAgentsRecording::SaveRecordingToFile(const FFilePath & File) const
```

[Разбор связанной реализации](symbols-0254.md#sym-253444)

Комментарий исходника

```
Save this recording to a file.
```

<a id="sym-253675"></a>

## ULearningAgentsRecording::AppendRecordingFromFile

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsRecording.h, строка 150 · prototype

```
UE_API void ULearningAgentsRecording::AppendRecordingFromFile(const FFilePath & File,const FName & SchemaName,const FGameplayTag & Tag)
```

[Разбор связанной реализации](symbols-0254.md#sym-253445)

Комментарий исходника

```
Append to this recording from a file.
```

<a id="sym-253676"></a>

## ULearningAgentsRecording::LoadRecordingFromAsset

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsRecording.h, строка 154 · prototype

```
UE_API void ULearningAgentsRecording::LoadRecordingFromAsset(ULearningAgentsRecording * RecordingAsset)
```

[Разбор связанной реализации](symbols-0254.md#sym-253446)

Комментарий исходника

```
Loads this recording from the given recording asset
```

<a id="sym-253677"></a>

## ULearningAgentsRecording::SaveRecordingToAsset

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsRecording.h, строка 158 · prototype

```
UE_API void ULearningAgentsRecording::SaveRecordingToAsset(ULearningAgentsRecording * RecordingAsset)
```

[Разбор связанной реализации](symbols-0254.md#sym-253447)

Комментарий исходника

```
Saves this recording to the given recording asset
```

<a id="sym-253678"></a>

## ULearningAgentsRecording::AppendRecordingToAsset

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsRecording.h, строка 162 · prototype

```
UE_API void ULearningAgentsRecording::AppendRecordingToAsset(ULearningAgentsRecording * RecordingAsset)
```

[Разбор связанной реализации](symbols-0254.md#sym-253448)

Комментарий исходника

```
Appends this recording to the given recording asset
```

<a id="sym-253679"></a>

## ULearningAgentsRecording::GetRecordNum

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsRecording.h, строка 166 · prototype

```
UE_API int32 ULearningAgentsRecording::GetRecordNum() const
```

[Разбор связанной реализации](symbols-0254.md#sym-253449)

Комментарий исходника

```
Get the number of records
```

<a id="sym-253680"></a>

## ULearningAgentsRecording::GetRecordStepNum

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsRecording.h, строка 170 · prototype

```
UE_API int32 ULearningAgentsRecording::GetRecordStepNum(const int32 Record) const
```

[Разбор связанной реализации](symbols-0254.md#sym-253450)

Комментарий исходника

```
Get the number of steps in a given record
```

<a id="sym-253681"></a>

## ULearningAgentsRecording::GetObservationVector

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsRecording.h, строка 181 · prototype

```
UE_API void ULearningAgentsRecording::GetObservationVector(TArray<float> & OutObservationVector,int32 & OutObservationCompatibilityHash,const int32 Record,const int32 Step)
```

[Разбор связанной реализации](symbols-0254.md#sym-253451)

Комментарий исходника

```
Get the Observation Vector associated with a particular step of a given recording

@param OutObservationVector				Output Observation Vector
@param OutObservationCompatibilityHash	Output Compatibility Hash for the given Observation Vector
@param Record							Index of the record in the array of records.
@param Step								Step of the recording
```

<a id="sym-253682"></a>

## ULearningAgentsRecording::GetActionVector

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsRecording.h, строка 192 · prototype

```
UE_API void ULearningAgentsRecording::GetActionVector(TArray<float> & OutActionVector,int32 & OutActionCompatibilityHash,const int32 Record,const int32 Step)
```

[Разбор связанной реализации](symbols-0254.md#sym-253452)

Комментарий исходника

```
Get the Action Vector associated with a particular step of a given recording

@param OutActionVector					Output Action Vector
@param OutActionCompatibilityHash		Output Compatibility Hash for the given Action Vector
@param Record							Index of the record in the array of records.
@param Step								Step of the recording
```

<a id="sym-253683"></a>

## ULearningAgentsRecording::BuildReplayBuffer

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsRecording.h, строка 206 · prototype

```
UE_API TUniquePtr<UE::Learning::FReplayBuffer> ULearningAgentsRecording::BuildReplayBuffer(const ULearningAgentsInteractor * Interactor,const FGameplayTag & RecordingFilterTag,bool bCheckObservationSchemaCompatibility,bool bCheckActionSchemaCompatibility) const
```

[Разбор связанной реализации](symbols-0254.md#sym-253453)

Комментарий исходника

```
Builds a replay buffer from this recording, filtering by tag and validating schema compatibility.
Returns nullptr if no valid data is found.

@param Interactor							The interactor whose observation/action schemas define the target layout.
@param RecordingFilterTag					Tag used to filter records. If invalid, no filtering is applied.
@param bCheckObservationSchemaCompatibility	Whether to validate observation schema subset compatibility.
@param bCheckActionSchemaCompatibility		Whether to validate action schema subset compatibility.
@return A replay buffer containing the copied data, or nullptr if no valid records were found.
```

<a id="sym-253684"></a>

## ULearningAgentsRecording::ForceMarkDirty

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsRecording.h, строка 213 · prototype

```
UE_API void ULearningAgentsRecording::ForceMarkDirty()
```

[Разбор связанной реализации](symbols-0254.md#sym-253454)

Комментарий исходника

```
Marks this asset as modified even during PIE
```

<a id="sym-253685"></a>

## ULearningAgentsRecording::AddSchema

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsRecording.h, строка 215 · prototype

```
UE_API void ULearningAgentsRecording::AddSchema(const FName & SchemaName,FLearningAgentsSchema NewSchema)
```

[Разбор связанной реализации](symbols-0254.md#sym-253455)

<a id="sym-253686"></a>

## ULearningAgentsRewards::MakeReward

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsRewards.h, строка 35 · prototype

```
UE_API float ULearningAgentsRewards::MakeReward(const float RewardValue,const float RewardScale=1.0f,const FName Tag=TEXT ("Reward"),const bool bVisualLoggerEnabled=false,ULearningAgentsManagerListener * VisualLoggerListener=nullptr,const int32 VisualLoggerAgentId=-1,const FVector VisualLoggerLocation=FVector::ZeroVector,const FLinearColor VisualLoggerColor=FLinearColor::Green)
```

[Разбор связанной реализации](symbols-0254.md#sym-253456)

Комментарий исходника

```
Make a reward from a float value.

@param RewardValue The float value used to create the reward.
@param RewardScale The scale of the reward. Use a negative scale to create a penalty.
@param Tag The tag for the reward. Used for debugging.
@param bVisualLoggerEnabled When true, debug data will be sent to the visual logger.
@param VisualLoggerListener The listener object which is making this reward. This must be set to use logging.
@param VisualLoggerAgentId The agent id associated with this reward.
@param VisualLoggerLocation A location for the visual logger information in the world.
@param VisualLoggerColor The color for the visual logger display.
@return The resulting reward value.
```

<a id="sym-253687"></a>

## ULearningAgentsRewards::MakeRewardOnCondition

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsRewards.h, строка 59 · prototype

```
UE_API float ULearningAgentsRewards::MakeRewardOnCondition(const bool bCondition,const float RewardScale=1.0f,const FName Tag=TEXT ("ConditionReward"),const bool bVisualLoggerEnabled=false,ULearningAgentsManagerListener * VisualLoggerListener=nullptr,const int32 VisualLoggerAgentId=-1,const FVector VisualLoggerLocation=FVector::ZeroVector,const FLinearColor VisualLoggerColor=FLinearColor::Green)
```

[Разбор связанной реализации](symbols-0254.md#sym-253457)

Комментарий исходника

```
Make a reward which is equal to RewardScale when bCondition is true, otherwise returns zero.

@param bCondition The condition under which to create a reward.
@param RewardScale The scale of the reward. Use a negative scale to create a penalty.
@param Tag The tag for the reward. Used for debugging.
@param bVisualLoggerEnabled When true, debug data will be sent to the visual logger.
@param VisualLoggerListener The listener object which is making this reward. This must be set to use logging.
@param VisualLoggerAgentId The agent id associated with this reward.
@param VisualLoggerLocation A location for the visual logger information in the world.
@param VisualLoggerColor The color for the visual logger display.
@return The resulting reward value.
```

<a id="sym-253688"></a>

## ULearningAgentsRewards::MakeRewardFromLocationDifference

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsRewards.h, строка 85 · prototype

```
UE_API float ULearningAgentsRewards::MakeRewardFromLocationDifference(const FVector LocationA,const FVector LocationB,const float LocationScale=100.0f,const float RewardScale=1.0f,const FName Tag=TEXT ("LocationDifferenceReward"),const bool bVisualLoggerEnabled=false,ULearningAgentsManagerListener * VisualLoggerListener=nullptr,const int32 VisualLoggerAgentId=-1,const FVector VisualLoggerLocation=FVector::ZeroVector,const FLinearColor VisualLoggerColor=FLinearColor::Green)
```

[Разбор связанной реализации](symbols-0254.md#sym-253458)

Комментарий исходника

```
Make a reward based on the distance between two locations. Gives a larger reward the further the distance between the locations.

@param LocationA The first location.
@param LocationB The second location.
@param LocationScale The expected scale for the distance between locations.
@param RewardScale The scale of the reward. Use a negative scale to create a penalty.
@param Tag The tag for the reward. Used for debugging.
@param bVisualLoggerEnabled When true, debug data will be sent to the visual logger.
@param VisualLoggerListener The listener object which is making this reward. This must be set to use logging.
@param VisualLoggerAgentId The agent id associated with this reward.
@param VisualLoggerLocation A location for the visual logger information in the world.
@param VisualLoggerColor The color for the visual logger display.
@return The resulting reward value.
```

<a id="sym-253689"></a>

## ULearningAgentsRewards::MakeRewardOnLocationDifferenceBelowThreshold

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsRewards.h, строка 113 · prototype

```
UE_API float ULearningAgentsRewards::MakeRewardOnLocationDifferenceBelowThreshold(const FVector LocationA,const FVector LocationB,const float DistanceThreshold=100.0f,const float RewardScale=1.0f,const FName Tag=TEXT ("LocationDifferenceBelowThresholdReward"),const bool bVisualLoggerEnabled=false,ULearningAgentsManagerListener * VisualLoggerListener=nullptr,const int32 VisualLoggerAgentId=-1,const FVector VisualLoggerLocation=FVector::ZeroVector,const FLinearColor VisualLoggerColor=FLinearColor::Green)
```

[Разбор связанной реализации](symbols-0254.md#sym-253459)

Комментарий исходника

```
Make a reward when the distance between two locations is below a threshold, otherwise returns zero.

@param LocationA The first location.
@param LocationB The second location.
@param DistanceThreshold The distance threshold.
@param RewardScale The scale of the reward. Use a negative scale to create a penalty.
@param Tag The tag for the reward. Used for debugging.
@param bVisualLoggerEnabled When true, debug data will be sent to the visual logger.
@param VisualLoggerListener The listener object which is making this reward. This must be set to use logging.
@param VisualLoggerAgentId The agent id associated with this reward.
@param VisualLoggerLocation A location for the visual logger information in the world.
@param VisualLoggerColor The color for the visual logger display.
@return The resulting reward value.
```

<a id="sym-253690"></a>

## ULearningAgentsRewards::MakeRewardOnLocationDifferenceAboveThreshold

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsRewards.h, строка 141 · prototype

```
UE_API float ULearningAgentsRewards::MakeRewardOnLocationDifferenceAboveThreshold(const FVector LocationA,const FVector LocationB,const float DistanceThreshold=100.0f,const float RewardScale=1.0f,const FName Tag=TEXT ("LocationDifferenceAboveThresholdReward"),const bool bVisualLoggerEnabled=false,ULearningAgentsManagerListener * VisualLoggerListener=nullptr,const int32 VisualLoggerAgentId=-1,const FVector VisualLoggerLocation=FVector::ZeroVector,const FLinearColor VisualLoggerColor=FLinearColor::Green)
```

[Разбор связанной реализации](symbols-0254.md#sym-253460)

Комментарий исходника

```
Make a reward when the distance between two locations is above a threshold, otherwise returns zero.

@param LocationA The first location.
@param LocationB The second location.
@param DistanceThreshold The distance threshold.
@param RewardScale The scale of the reward. Use a negative scale to create a penalty.
@param Tag The tag for the reward. Used for debugging.
@param bVisualLoggerEnabled When true, debug data will be sent to the visual logger.
@param VisualLoggerListener The listener object which is making this reward. This must be set to use logging.
@param VisualLoggerAgentId The agent id associated with this reward.
@param VisualLoggerLocation A location for the visual logger information in the world.
@param VisualLoggerColor The color for the visual logger display.
@return The resulting reward value.
```

<a id="sym-253691"></a>

## ULearningAgentsRewards::MakeRewardFromLocationSimilarity

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsRewards.h, строка 169 · prototype

```
UE_API float ULearningAgentsRewards::MakeRewardFromLocationSimilarity(const FVector LocationA,const FVector LocationB,const float LocationScale=100.0f,const float RewardScale=1.0f,const FName Tag=TEXT ("LocationSimilarityReward"),const bool bVisualLoggerEnabled=false,ULearningAgentsManagerListener * VisualLoggerListener=nullptr,const int32 VisualLoggerAgentId=-1,const FVector VisualLoggerLocation=FVector::ZeroVector,const FLinearColor VisualLoggerColor=FLinearColor::Green)
```

[Разбор связанной реализации](symbols-0254.md#sym-253461)

Комментарий исходника

```
Make a reward based on how similar two locations are.

@param LocationA The first location.
@param LocationB The second location.
@param LocationScale The expected scale for the distance between locations.
@param RewardScale The scale of the reward. Use a negative scale to create a penalty.
@param Tag The tag for the reward. Used for debugging.
@param bVisualLoggerEnabled When true, debug data will be sent to the visual logger.
@param VisualLoggerListener The listener object which is making this reward. This must be set to use logging.
@param VisualLoggerAgentId The agent id associated with this reward.
@param VisualLoggerLocation A location for the visual logger information in the world.
@param VisualLoggerColor The color for the visual logger display.
@return The resulting reward value.
```

<a id="sym-253692"></a>

## ULearningAgentsRewards::MakeRewardFromRotationSimilarity

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsRewards.h, строка 198 · prototype

```
UE_API float ULearningAgentsRewards::MakeRewardFromRotationSimilarity(const FRotator RotationA,const FRotator RotationB,const float RewardScale=1.0f,const FName Tag=TEXT ("RotationSimilarityReward"),const bool bVisualLoggerEnabled=false,ULearningAgentsManagerListener * VisualLoggerListener=nullptr,const int32 VisualLoggerAgentId=-1,const FVector VisualLoggerRotationLocationA=FVector::ZeroVector,const FVector VisualLoggerRotationLocationB=FVector::ZeroVector,const FVector VisualLoggerLocation=FVector::ZeroVector,const FLinearColor VisualLoggerColor=FLinearColor::Green)
```

[Разбор связанной реализации](symbols-0254.md#sym-253464)

Комментарий исходника

```
Make a reward based on how similar two rotations are.

@param RotationA The first rotation.
@param RotationB The second rotation.
@param RewardScale The scale of the reward. Use a negative scale to create a penalty.
@param Tag The tag for the reward. Used for debugging.
@param bVisualLoggerEnabled When true, debug data will be sent to the visual logger.
@param VisualLoggerListener The listener object which is making this reward. This must be set to use logging.
@param VisualLoggerAgentId The agent id associated with this reward.
@param VisualLoggerRotationLocationA A location for the visual logger to display the first rotation in the world.
@param VisualLoggerRotationLocationB A location for the visual logger to display the second rotation in the world.
@param VisualLoggerLocation A location for the visual logger information in the world.
@param VisualLoggerColor The color for the visual logger display.
@return The resulting reward value.
```

<a id="sym-253693"></a>

## ULearningAgentsRewards::MakeRewardFromRotationSimilarityAsQuats

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsRewards.h, строка 228 · prototype

```
UE_API float ULearningAgentsRewards::MakeRewardFromRotationSimilarityAsQuats(const FQuat RotationA,const FQuat RotationB,const float RewardScale=1.0f,const FName Tag=TEXT ("RotationSimilarityReward"),const bool bVisualLoggerEnabled=false,ULearningAgentsManagerListener * VisualLoggerListener=nullptr,const int32 VisualLoggerAgentId=-1,const FVector VisualLoggerRotationLocationA=FVector::ZeroVector,const FVector VisualLoggerRotationLocationB=FVector::ZeroVector,const FVector VisualLoggerLocation=FVector::ZeroVector,const FLinearColor VisualLoggerColor=FLinearColor::Green)
```

[Разбор связанной реализации](symbols-0254.md#sym-253463)

Комментарий исходника

```
Make a reward based on how similar two rotations are represented as quaternions.

@param RotationA The first rotation.
@param RotationB The second rotation.
@param RewardScale The scale of the reward. Use a negative scale to create a penalty.
@param Tag The tag for the reward. Used for debugging.
@param bVisualLoggerEnabled When true, debug data will be sent to the visual logger.
@param VisualLoggerListener The listener object which is making this reward. This must be set to use logging.
@param VisualLoggerAgentId The agent id associated with this reward.
@param VisualLoggerRotationLocationA A location for the visual logger to display the first rotation in the world.
@param VisualLoggerRotationLocationB A location for the visual logger to display the second rotation in the world.
@param VisualLoggerLocation A location for the visual logger information in the world.
@param VisualLoggerColor The color for the visual logger display.
@return The resulting reward value.
```

<a id="sym-253694"></a>

## ULearningAgentsRewards::MakeRewardFromAngleSimilarity

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsRewards.h, строка 258 · prototype

```
UE_API float ULearningAgentsRewards::MakeRewardFromAngleSimilarity(const float AngleA,const float AngleB,const float RewardScale=1.0f,const FName Tag=TEXT ("AngleSimilarityReward"),const bool bVisualLoggerEnabled=false,ULearningAgentsManagerListener * VisualLoggerListener=nullptr,const int32 VisualLoggerAgentId=-1,const FVector VisualLoggerAngleLocationA=FVector::ZeroVector,const FVector VisualLoggerAngleLocationB=FVector::ZeroVector,const FVector VisualLoggerLocation=FVector::ZeroVector,const FLinearColor VisualLoggerColor=FLinearColor::Green)
```

[Разбор связанной реализации](symbols-0254.md#sym-253462)

Комментарий исходника

```
Make a reward based on how similar two angles are. Angles should be given in degrees.

@param AngleA The first angle.
@param AngleB The second angle.
@param RewardScale The scale of the reward. Use a negative scale to create a penalty.
@param Tag The tag for the reward. Used for debugging.
@param bVisualLoggerEnabled When true, debug data will be sent to the visual logger.
@param VisualLoggerListener The listener object which is making this reward. This must be set to use logging.
@param VisualLoggerAgentId The agent id associated with this reward.
@param VisualLoggerAngleLocationA A location for the visual logger to display the first angle in the world.
@param VisualLoggerAngleLocationB A location for the visual logger to display the second angle in the world.
@param VisualLoggerLocation A location for the visual logger information in the world.
@param VisualLoggerColor The color for the visual logger display.
@return The resulting reward value.
```

<a id="sym-253695"></a>

## ULearningAgentsRewards::MakeRewardFromDirectionSimilarity

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsRewards.h, строка 289 · prototype

```
UE_API float ULearningAgentsRewards::MakeRewardFromDirectionSimilarity(const FVector DirectionA,const FVector DirectionB,const float RewardScale=1.0f,const FName Tag=TEXT ("DirectionSimilarityReward"),const bool bVisualLoggerEnabled=false,ULearningAgentsManagerListener * VisualLoggerListener=nullptr,const int32 VisualLoggerAgentId=-1,const FVector VisualLoggerDirectionLocationA=FVector::ZeroVector,const FVector VisualLoggerDirectionLocationB=FVector::ZeroVector,const FVector VisualLoggerLocation=FVector::ZeroVector,const float VisualLoggerArrowLength=100.0f,const FLinearColor VisualLoggerColor=FLinearColor::Green)
```

[Разбор связанной реализации](symbols-0254.md#sym-253465)

Комментарий исходника

```
Make a reward based on how similar two directions are.

@param DirectionA The first direction.
@param DirectionB The second direction.
@param RewardScale The scale of the reward. Use a negative scale to create a penalty.
@param Tag The tag for the reward. Used for debugging.
@param bVisualLoggerEnabled When true, debug data will be sent to the visual logger.
@param VisualLoggerListener The listener object which is making this reward. This must be set to use logging.
@param VisualLoggerAgentId The agent id associated with this reward.
@param VisualLoggerDirectionLocationA A location for the visual logger to display the first direction in the world.
@param VisualLoggerDirectionLocationB A location for the visual logger to display the second direction in the world.
@param VisualLoggerLocation A location for the visual logger information in the world.
@param VisualLoggerArrowLength The length of the arrow to display for the directions.
@param VisualLoggerColor The color for the visual logger display.
@return The resulting reward value.
```

<a id="sym-253696"></a>

## ULearningAgentsRewards::MakeRewardFromVelocityAlongSpline

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsRewards.h, строка 321 · prototype

```
UE_API float ULearningAgentsRewards::MakeRewardFromVelocityAlongSpline(const USplineComponent * SplineComponent,const FVector Location,const FVector Velocity,const float VelocityScale=200.0f,const float RewardScale=1.0f,const float FiniteDifferenceDelta=10.0f,const FName Tag=TEXT ("VelocityAlongSplineReward"),const bool bVisualLoggerEnabled=false,ULearningAgentsManagerListener * VisualLoggerListener=nullptr,const int32 VisualLoggerAgentId=-1,const FVector VisualLoggerLocation=FVector::ZeroVector,const FLinearColor VisualLoggerColor=FLinearColor::Green)
```

[Разбор связанной реализации](symbols-0254.md#sym-253466)

Комментарий исходника

```
Make a reward based on the velocity an object is moving along a spline.

@param SplineComponent The spline.
@param Location The location of the object.
@param Velocity The velocity of the object.
@param VelocityScale The expected scale for the velocity.
@param RewardScale The scale of the reward. Use a negative scale to create a penalty.
@param FiniteDifferenceDelta The finite difference to use when computing the velocity along the spline.
@param Tag The tag for the reward. Used for debugging.
@param bVisualLoggerEnabled When true, debug data will be sent to the visual logger.
@param VisualLoggerListener The listener object which is making this reward. This must be set to use logging.
@param VisualLoggerAgentId The agent id associated with this reward.
@param VisualLoggerLocation A location for the visual logger information in the world.
@param VisualLoggerColor The color for the visual logger display.
@return The resulting reward value.
```

<a id="sym-253697"></a>

## UE::Learning::Agents::GetLearningAgentsTrainingDevice

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsTrainer.h, строка 92 · prototype

```
ELearningAgentsTrainingDevice UE::Learning::Agents::GetLearningAgentsTrainingDevice(const ETrainerDevice Device)
```

[Разбор связанной реализации](symbols-0254.md#sym-253467)

Комментарий исходника

```
Get the learning agents trainer device from the UE::Learning trainer device.
```

<a id="sym-253698"></a>

## UE::Learning::Agents::GetTrainingDevice

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsTrainer.h, строка 95 · prototype

```
ETrainerDevice UE::Learning::Agents::GetTrainingDevice(const ELearningAgentsTrainingDevice Device)
```

[Разбор связанной реализации](symbols-0254.md#sym-253468)

Комментарий исходника

```
Get the UE::Learning trainer device from the learning agents trainer device.
```

<a id="sym-253699"></a>

## UE::Learning::Agents::ApplyGameSettings

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsTrainer.h, строка 97 · prototype

```
void UE::Learning::Agents::ApplyGameSettings(const FLearningAgentsTrainingGameSettings & Settings,const UWorld * World,FGameSettingsState & OutGameSettingsState)
```

[Разбор связанной реализации](symbols-0254.md#sym-253469)

<a id="sym-253700"></a>

## UE::Learning::Agents::RevertGameSettings

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsTrainer.h, строка 99 · prototype

```
void UE::Learning::Agents::RevertGameSettings(const FGameSettingsState & Settings,const UWorld * World)
```

[Разбор связанной реализации](symbols-0254.md#sym-253470)

<a id="sym-253701"></a>

## FLearningAgentsTrainerProcessSettings::FLearningAgentsTrainerProcessSettings

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsTrainer.h, строка 110 · prototype

```
UE_API FLearningAgentsTrainerProcessSettings::FLearningAgentsTrainerProcessSettings()
```

[Разбор связанной реализации](symbols-0254.md#sym-253471)

<a id="sym-253702"></a>

## FLearningAgentsTrainerProcessSettings::GetEditorEnginePath

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsTrainer.h, строка 164 · prototype

```
UE_API FString FLearningAgentsTrainerProcessSettings::GetEditorEnginePath() const
```

[Разбор связанной реализации](symbols-0254.md#sym-253472)

Комментарий исходника

```
Gets the Relative Editor Engine Path accounting for if this is an editor build or not
```

<a id="sym-253703"></a>

## FLearningAgentsTrainerProcessSettings::GetIntermediatePath

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsTrainer.h, строка 167 · prototype

```
UE_API FString FLearningAgentsTrainerProcessSettings::GetIntermediatePath() const
```

[Разбор связанной реализации](symbols-0254.md#sym-253473)

Комментарий исходника

```
Gets the Relative Intermediate Path
```

<a id="sym-253704"></a>

## FLearningAgentsTrainerProcessSettings::GetCustomTrainerModulePath

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsTrainer.h, строка 170 · prototype

```
UE_API FString FLearningAgentsTrainerProcessSettings::GetCustomTrainerModulePath() const
```

[Разбор связанной реализации](symbols-0254.md#sym-253474)

Комментарий исходника

```
Gets the Custom Trainer Module Path
```

<a id="sym-253705"></a>

## FLearningAgentsTrainerProcessSettings::GetNneCpuContentPath

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsTrainer.h, строка 173 · prototype

```
UE_API FString FLearningAgentsTrainerProcessSettings::GetNneCpuContentPath() const
```

[Разбор связанной реализации](symbols-0254.md#sym-253475)

Комментарий исходника

```
Gets the NNE Runtime Basic CPU Python content path. Auto-discovers from the plugin if not overridden.
```

<a id="sym-253706"></a>

## FLearningAgentsTrainingModule::StartupModule

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsTraining.h, строка 11 · prototype

```
void FLearningAgentsTrainingModule::StartupModule()
```

[Разбор связанной реализации](symbols-0254.md#sym-253476)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-253707"></a>

## FLearningAgentsTrainingModule::ShutdownModule

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsTraining.h, строка 12 · prototype

```
void FLearningAgentsTrainingModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0254.md#sym-253477)

<a id="sym-253708"></a>

## ULearningAgentsTrainingEnvironment::ULearningAgentsTrainingEnvironment

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsTrainingEnvironment.h, строка 26 · prototype

```
UE_API ULearningAgentsTrainingEnvironment::ULearningAgentsTrainingEnvironment()
```

[Разбор связанной реализации](symbols-0254.md#sym-253478)

Комментарий исходника

```
These constructors/destructors are needed to make forward declarations happy
```

<a id="sym-253709"></a>

## ULearningAgentsTrainingEnvironment::ULearningAgentsTrainingEnvironment

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsTrainingEnvironment.h, строка 27 · prototype

```
UE_API ULearningAgentsTrainingEnvironment::ULearningAgentsTrainingEnvironment(FVTableHelper & Helper)
```

[Разбор связанной реализации](symbols-0254.md#sym-253479)

<a id="sym-253710"></a>

## ULearningAgentsTrainingEnvironment::~ULearningAgentsTrainingEnvironment

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsTrainingEnvironment.h, строка 28 · prototype

```
UE_API ULearningAgentsTrainingEnvironment::~ULearningAgentsTrainingEnvironment()
```

[Разбор связанной реализации](symbols-0254.md#sym-253480)

<a id="sym-253711"></a>

## ULearningAgentsTrainingEnvironment::MakeTrainingEnvironment

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsTrainingEnvironment.h, строка 34 · prototype

```
UE_API ULearningAgentsTrainingEnvironment * ULearningAgentsTrainingEnvironment::MakeTrainingEnvironment(ULearningAgentsManager * & InManager,TSubclassOf<ULearningAgentsTrainingEnvironment> Class,const FName Name=TEXT ("TrainingEnvironment"))
```

[Разбор связанной реализации](symbols-0254.md#sym-253481)

Комментарий исходника

```
Constructs the training environment and runs the setup functions for rewards and completions.
```

<a id="sym-253712"></a>

## ULearningAgentsTrainingEnvironment::SetupTrainingEnvironment

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsTrainingEnvironment.h, строка 43 · prototype

```
UE_API void ULearningAgentsTrainingEnvironment::SetupTrainingEnvironment(ULearningAgentsManager * & InManager)
```

[Разбор связанной реализации](symbols-0254.md#sym-253482)

Комментарий исходника

```
Initializes the training environment and runs the setup functions for rewards and completions.
```

<a id="sym-253713"></a>

## ULearningAgentsTrainingEnvironment::OnAgentsAdded_Implementation

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsTrainingEnvironment.h, строка 48 · prototype

```
UE_API void ULearningAgentsTrainingEnvironment::OnAgentsAdded_Implementation(const TArray<int32> & AgentIds)
```

[Разбор связанной реализации](symbols-0254.md#sym-253483)

Комментарий исходника

```
~ Begin ULearningAgentsManagerListener Interface
```

<a id="sym-253714"></a>

## ULearningAgentsTrainingEnvironment::OnAgentsRemoved_Implementation

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsTrainingEnvironment.h, строка 49 · prototype

```
UE_API void ULearningAgentsTrainingEnvironment::OnAgentsRemoved_Implementation(const TArray<int32> & AgentIds)
```

[Разбор связанной реализации](symbols-0254.md#sym-253484)

<a id="sym-253715"></a>

## ULearningAgentsTrainingEnvironment::OnAgentsReset_Implementation

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsTrainingEnvironment.h, строка 50 · prototype

```
UE_API void ULearningAgentsTrainingEnvironment::OnAgentsReset_Implementation(const TArray<int32> & AgentIds)
```

[Разбор связанной реализации](symbols-0254.md#sym-253485)

<a id="sym-253716"></a>

## ULearningAgentsTrainingEnvironment::OnAgentsManagerTick_Implementation

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsTrainingEnvironment.h, строка 51 · prototype

```
UE_API void ULearningAgentsTrainingEnvironment::OnAgentsManagerTick_Implementation(const TArray<int32> & AgentIds,const float DeltaTime)
```

[Разбор связанной реализации](symbols-0254.md#sym-253486)

<a id="sym-253717"></a>

## ULearningAgentsTrainingEnvironment::GatherAgentReward

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsTrainingEnvironment.h, строка 64 · prototype

```
UE_API void ULearningAgentsTrainingEnvironment::GatherAgentReward(float & OutReward,const int32 AgentId)
```

Явное объявление · строки 64–64

```
64 Событие ULearningAgentsTrainingEnvironment::GatherAgentReward допускает переопределение в Blueprint. Нативная точка реализации — GatherAgentReward_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0254.md#sym-253487)

<a id="sym-253718"></a>

## ULearningAgentsTrainingEnvironment::GatherAgentRewards

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsTrainingEnvironment.h, строка 75 · prototype

```
UE_API void ULearningAgentsTrainingEnvironment::GatherAgentRewards(TArray<float> & OutRewards,const TArray<int32> & AgentIds)
```

Явное объявление · строки 75–75

```
75 Событие ULearningAgentsTrainingEnvironment::GatherAgentRewards допускает переопределение в Blueprint. Нативная точка реализации — GatherAgentRewards_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0254.md#sym-253488)

<a id="sym-253719"></a>

## ULearningAgentsTrainingEnvironment::GatherAgentCompletion

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsTrainingEnvironment.h, строка 87 · prototype

```
UE_API void ULearningAgentsTrainingEnvironment::GatherAgentCompletion(ELearningAgentsCompletion & OutCompletion,const int32 AgentId)
```

Явное объявление · строки 87–87

```
87 Событие ULearningAgentsTrainingEnvironment::GatherAgentCompletion допускает переопределение в Blueprint. Нативная точка реализации — GatherAgentCompletion_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0254.md#sym-253489)

<a id="sym-253720"></a>

## ULearningAgentsTrainingEnvironment::GatherAgentCompletions

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsTrainingEnvironment.h, строка 97 · prototype

```
UE_API void ULearningAgentsTrainingEnvironment::GatherAgentCompletions(TArray<ELearningAgentsCompletion> & OutCompletions,const TArray<int32> & AgentIds)
```

Явное объявление · строки 97–97

```
97 Событие ULearningAgentsTrainingEnvironment::GatherAgentCompletions допускает переопределение в Blueprint. Нативная точка реализации — GatherAgentCompletions_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0254.md#sym-253490)

<a id="sym-253721"></a>

## ULearningAgentsTrainingEnvironment::ResetAgentEpisode

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsTrainingEnvironment.h, строка 108 · prototype

```
UE_API void ULearningAgentsTrainingEnvironment::ResetAgentEpisode(const int32 AgentId)
```

Явное объявление · строки 108–108

```
108 Событие ULearningAgentsTrainingEnvironment::ResetAgentEpisode допускает переопределение в Blueprint. Нативная точка реализации — ResetAgentEpisode_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0254.md#sym-253491)

<a id="sym-253722"></a>

## ULearningAgentsTrainingEnvironment::ResetAgentEpisodes

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsTrainingEnvironment.h, строка 117 · prototype

```
UE_API void ULearningAgentsTrainingEnvironment::ResetAgentEpisodes(const TArray<int32> & AgentIds)
```

Явное объявление · строки 117–117

```
117 Событие ULearningAgentsTrainingEnvironment::ResetAgentEpisodes допускает переопределение в Blueprint. Нативная точка реализации — ResetAgentEpisodes_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0254.md#sym-253492)

<a id="sym-253723"></a>

## ULearningAgentsTrainingEnvironment::GatherRewards

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsTrainingEnvironment.h, строка 128 · prototype

```
UE_API void ULearningAgentsTrainingEnvironment::GatherRewards()
```

[Разбор связанной реализации](symbols-0254.md#sym-253493)

Комментарий исходника

```
Call this function when it is time to evaluate the rewards for your agents. This should be done at the beginning
of each iteration of your training loop after the initial step, i.e. after taking an action, you want to get into
the next state before evaluating the rewards.
```

<a id="sym-253724"></a>

## ULearningAgentsTrainingEnvironment::GatherCompletions

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsTrainingEnvironment.h, строка 136 · prototype

```
UE_API void ULearningAgentsTrainingEnvironment::GatherCompletions()
```

[Разбор связанной реализации](symbols-0254.md#sym-253494)

Комментарий исходника

```
Call this function when it is time to evaluate the completions for your agents. This should be done at the beginning
of each iteration of your training loop after the initial step, i.e. after taking an action, you want to get into
the next state before evaluating the completions.
```

<a id="sym-253725"></a>

## ULearningAgentsTrainingEnvironment::HasReward

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsTrainingEnvironment.h, строка 142 · prototype

```
UE_API bool ULearningAgentsTrainingEnvironment::HasReward(const int32 AgentId) const
```

[Разбор связанной реализации](symbols-0254.md#sym-253495)

Комментарий исходника

```
Returns true if GatherRewards has been called and the reward already set for the given agent.
```

<a id="sym-253726"></a>

## ULearningAgentsTrainingEnvironment::HasCompletion

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsTrainingEnvironment.h, строка 148 · prototype

```
UE_API bool ULearningAgentsTrainingEnvironment::HasCompletion(const int32 AgentId) const
```

[Разбор связанной реализации](symbols-0254.md#sym-253496)

Комментарий исходника

```
Returns true if GatherCompletions has been called and the completion already set for the given agent.
```

<a id="sym-253727"></a>

## ULearningAgentsTrainingEnvironment::GetReward

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsTrainingEnvironment.h, строка 157 · prototype

```
UE_API float ULearningAgentsTrainingEnvironment::GetReward(const int32 AgentId) const
```

[Разбор связанной реализации](symbols-0254.md#sym-253497)

Комментарий исходника

```
Gets the current reward for an agent. Should be called only after GatherRewards.

@param AgentId	The AgentId to look-up the reward for
@returns			The reward
```

<a id="sym-253728"></a>

## ULearningAgentsTrainingEnvironment::GetCompletion

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsTrainingEnvironment.h, строка 166 · prototype

```
UE_API ELearningAgentsCompletion ULearningAgentsTrainingEnvironment::GetCompletion(const int32 AgentId) const
```

[Разбор связанной реализации](symbols-0254.md#sym-253498)

Комментарий исходника

```
Gets the current completion for an agent. Should be called only after GatherCompletions.

@param AgentId	The AgentId to look-up the completion for
@returns			The completion type
```

<a id="sym-253729"></a>

## ULearningAgentsTrainingEnvironment::GetEpisodeTime

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsTrainingEnvironment.h, строка 175 · prototype

```
UE_API float ULearningAgentsTrainingEnvironment::GetEpisodeTime(const int32 AgentId) const
```

[Разбор связанной реализации](symbols-0254.md#sym-253499)

Комментарий исходника

```
Gets the current elapsed episode time for the given agent.

@param AgentId	The AgentId to look-up the episode time for
@returns			The elapsed episode time
```

<a id="sym-253730"></a>

## ULearningAgentsTrainingEnvironment::GetRewardArrayView

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsTrainingEnvironment.h, строка 181 · prototype

```
UE_API const TLearningArrayView<1,const float> ULearningAgentsTrainingEnvironment::GetRewardArrayView() const
```

[Разбор связанной реализации](symbols-0254.md#sym-253500)

Комментарий исходника

```
Gets the rewards as a const array view.
```

<a id="sym-253731"></a>

## ULearningAgentsTrainingEnvironment::GetRewardIteration

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsTrainingEnvironment.h, строка 184 · prototype

```
UE_API uint64 ULearningAgentsTrainingEnvironment::GetRewardIteration(const int32 AgentId) const
```

[Разбор связанной реализации](symbols-0254.md#sym-253501)

Комментарий исходника

```
Gets the reward iteration value for the given agent id.
```

<a id="sym-253732"></a>

## ULearningAgentsTrainingEnvironment::GetAgentCompletion

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsTrainingEnvironment.h, строка 187 · prototype

```
UE_API UE::Learning::ECompletionMode ULearningAgentsTrainingEnvironment::GetAgentCompletion(const int32 AgentId) const
```

[Разбор связанной реализации](symbols-0254.md#sym-253502)

Комментарий исходника

```
Gets the agent completion mode for the given agent id.
```

<a id="sym-253733"></a>

## ULearningAgentsTrainingEnvironment::GetAgentCompletions

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsTrainingEnvironment.h, строка 190 · prototype

```
UE_API const TLearningArrayView<1,const UE::Learning::ECompletionMode> ULearningAgentsTrainingEnvironment::GetAgentCompletions() const
```

[Разбор связанной реализации](symbols-0254.md#sym-253503)

Комментарий исходника

```
Gets the agent completions as a const array view.
```

<a id="sym-253734"></a>

## ULearningAgentsTrainingEnvironment::GetAllCompletions

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsTrainingEnvironment.h, строка 193 · prototype

```
UE_API const TLearningArrayView<1,const UE::Learning::ECompletionMode> ULearningAgentsTrainingEnvironment::GetAllCompletions() const
```

[Разбор связанной реализации](symbols-0254.md#sym-253504)

Комментарий исходника

```
Gets the all completions as a const array view.
```

<a id="sym-253735"></a>

## ULearningAgentsTrainingEnvironment::SetAllCompletions

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsTrainingEnvironment.h, строка 196 · prototype

```
UE_API void ULearningAgentsTrainingEnvironment::SetAllCompletions(UE::Learning::FIndexSet AgentSet)
```

[Разбор связанной реализации](symbols-0254.md#sym-253505)

Комментарий исходника

```
Computes a combined completion buffer for agents that have been completed manually and those which have reached the maximum episode length.
```

<a id="sym-253736"></a>

## ULearningAgentsTrainingEnvironment::GetEpisodeCompletions

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsTrainingEnvironment.h, строка 199 · prototype

```
UE_API TLearningArrayView<1,UE::Learning::ECompletionMode> ULearningAgentsTrainingEnvironment::GetEpisodeCompletions()
```

[Разбор связанной реализации](symbols-0254.md#sym-253506)

Комментарий исходника

```
Gets the episode completions as a mutable array view.
```

<a id="sym-253737"></a>

## ULearningAgentsTrainingEnvironment::GetCompletionIteration

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsTrainingEnvironment.h, строка 202 · prototype

```
UE_API uint64 ULearningAgentsTrainingEnvironment::GetCompletionIteration(const int32 AgentId) const
```

[Разбор связанной реализации](symbols-0254.md#sym-253507)

Комментарий исходника

```
Gets the completion iteration value for the given agent id.
```

<a id="sym-253738"></a>

## ULearningAgentsTrainingEnvironment::GetResetBuffer

Plugins/Experimental/LearningAgents/Source/LearningAgentsTraining/Public/LearningAgentsTrainingEnvironment.h, строка 204 · prototype

```
UE_API UE::Learning::FResetInstanceBuffer & ULearningAgentsTrainingEnvironment::GetResetBuffer() const
```

[Разбор связанной реализации](symbols-0254.md#sym-253508)

<a id="sym-253739"></a>

## ULearningAgentsDepthMapVisualizerComponent::ULearningAgentsDepthMapVisualizerComponent

Plugins/Experimental/LearningAgents/Source/LearningAgentsTrainingEditor/Private/LearningAgentsDepthMapVisualizer.cpp, строка 11 · function

```
ULearningAgentsDepthMapVisualizerComponent::ULearningAgentsDepthMapVisualizerComponent()
```

AST · строки 11–15

```
13 Записывает в PrimaryComponentTick.bCanEverTick значение true
14 Вызывает MarkAsEditorOnlySubobject()
```

<a id="sym-253740"></a>

## ULearningAgentsDepthMapVisualizerComponent::TickComponent

Plugins/Experimental/LearningAgents/Source/LearningAgentsTrainingEditor/Private/LearningAgentsDepthMapVisualizer.cpp, строка 17 · function

```
void ULearningAgentsDepthMapVisualizerComponent::TickComponent(float DeltaTime,ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

AST · строки 17–28

```
19 Вызывает Super::TickComponent(DeltaTime, TickType, ThisTickFunction)
21 Если (!DepthMapComp)
23   Вызывает UE_LOGF(LogLearning, Error, "Unable to find a corresponding LearningAgentsDepthMapComponent! Failed to render texture.")
24   Завершает вызов без значения
27 Вызывает Widget->SetDepthValues(DepthMapComp->GetDepthMapFlatArray())
```

<a id="sym-253741"></a>

## ULearningAgentsDepthMapVisualizerComponent::BeginPlay

Plugins/Experimental/LearningAgents/Source/LearningAgentsTrainingEditor/Private/LearningAgentsDepthMapVisualizer.cpp, строка 30 · function

```
void ULearningAgentsDepthMapVisualizerComponent::BeginPlay()
```

AST · строки 30–46

```
32 Вызывает Super::BeginPlay()
34 Записывает в DepthMapComp значение GetOwner()->FindComponentByClass<ULearningAgentsDepthMapComponent>()
35 Если (!DepthMapComp)
37   Вызывает UE_LOGF(LogLearning, Error, "Unable to find a corresponding LearningAgentsDepthMapComponent! Failed to render texture.")
38   Завершает вызов без значения
41 Вызывает SetComponentTickInterval(DepthMapComp->PrimaryComponentTick.TickInterval)
43 Записывает в Widget значение CreateWidget<ULearningAgentsDepthMapWidget>(GetWorld(), ULearningAgentsDepthMapWidget::StaticClass())
44 Вызывает Widget->InitializeView(RenderSize, RenderPosition, DepthMapComp->DepthMapConfig.Height, DepthMapComp->DepthMapConfig.Width)
45 Вызывает Widget->AddToViewport()
```

<a id="sym-253742"></a>

## ULearningAgentsDepthMapWidget::SetDepthValues

Plugins/Experimental/LearningAgents/Source/LearningAgentsTrainingEditor/Private/LearningAgentsDepthMapVisualizer.cpp, строка 48 · function

```
void ULearningAgentsDepthMapWidget::SetDepthValues(const TArray<float> & InDepthValues)
```

AST · строки 48–56

```
50 Записывает в DepthValues значение InDepthValues
52 Если (DepthMapRenderer)
54   Вызывает DepthMapRenderer->UpdateResource()
```

<a id="sym-253743"></a>

## ULearningAgentsDepthMapWidget::InitializeView

Plugins/Experimental/LearningAgents/Source/LearningAgentsTrainingEditor/Private/LearningAgentsDepthMapVisualizer.cpp, строка 58 · function

```
void ULearningAgentsDepthMapWidget::InitializeView(FVector2D RenderSize,FVector2D RenderPosition,int32 DMapHeight,int32 DMapWidth)
```

AST · строки 58–80

```
60 Вызывает DepthValues.SetNumUninitialized(DMapWidth * DMapHeight)
62 Записывает в DepthMapRenderer значение UCanvasRenderTarget2D::CreateCanvasRenderTarget2D(GetWorld(), UCanvasRenderTarget2D::StaticClass(), DMapWidth, DMapHeight)
63 Вызывает DepthMapRenderer->OnCanvasRenderTargetUpdate.AddDynamic(this, &ULearningAgentsDepthMapWidget::OnCanvasRenderTargetUpdate)
64 Вызывает DepthMapRenderer->UpdateResource()
66 Объявляет — UCanvasPanel* Root = WidgetTree->ConstructWidget<UCanvasPanel>(UCanvasPanel::StaticClass());
67 Записывает в WidgetTree->RootWidget значение Root
69 Объявляет — UImage* Image = WidgetTree->ConstructWidget<UImage>(UImage::StaticClass());
70 Вызывает Root->AddChildToCanvas(Image)
72 Объявляет — UCanvasPanelSlot* CanvasSlot = Cast<UCanvasPanelSlot>(Image->Slot);
73 Вызывает CanvasSlot->SetSize(RenderSize)
74 Вызывает CanvasSlot->SetPosition(RenderPosition)
76 Объявляет — FSlateBrush Brush;
77 Вызывает Brush.SetResourceObject(DepthMapRenderer)
78 Вызывает Image->SetBrush(Brush)
79 Вызывает Image->InvalidateLayoutAndVolatility()
```

<a id="sym-253744"></a>

## ULearningAgentsDepthMapWidget::OnCanvasRenderTargetUpdate

Plugins/Experimental/LearningAgents/Source/LearningAgentsTrainingEditor/Private/LearningAgentsDepthMapVisualizer.cpp, строка 82 · function

```
void ULearningAgentsDepthMapWidget::OnCanvasRenderTargetUpdate(UCanvas * Canvas,int32 Width,int32 Height)
```

AST · строки 82–93

```
84 Цикл — for (int32 H = 0; H < Height; H++)
86   Цикл — for (int32 W = 0; W < Width; W++)
88     Объявляет — float DepthValue = DepthValues[H * Width + W];
89     Объявляет — FLinearColor DepthColor(DepthValue, DepthValue, DepthValue, 1.0f);
90     Вызывает Canvas->K2_DrawBox(FVector2D(W, H), FVector2D(1.0f, 1.0f), 1.0f, DepthColor)
```

<a id="sym-253745"></a>

## ALearningAgentsFlowMatchingTrainerEditor::ALearningAgentsFlowMatchingTrainerEditor

Plugins/Experimental/LearningAgents/Source/LearningAgentsTrainingEditor/Private/LearningAgentsFlowMatchingTrainerEditor.cpp, строка 11 · function

```
ALearningAgentsFlowMatchingTrainerEditor::ALearningAgentsFlowMatchingTrainerEditor()
```

AST · строки 11–11

```
11 Пустое тело функции.
```

<a id="sym-253746"></a>

## ALearningAgentsFlowMatchingTrainerEditor::StartTraining

Plugins/Experimental/LearningAgents/Source/LearningAgentsTrainingEditor/Private/LearningAgentsFlowMatchingTrainerEditor.cpp, строка 13 · function

```
void ALearningAgentsFlowMatchingTrainerEditor::StartTraining()
```

AST · строки 13–51

```
15 Если (ULearningAgentsFlowMatchingTrainer* Trainer = Cast<ULearningAgentsFlowMatchingTrainer>(SetupTraining()))
17   Записывает в LearningAgentsFlowMatchingTrainer значение Trainer
19 Иначе
21   Записывает в LearningAgentsFlowMatchingTrainer значение nullptr
24 Если (!LearningAgentsFlowMatchingTrainer)
26   Вызывает UE_LOGFMT(LogLearning, Error, "{Name}: Training has failed. Invalid flow matching trainer. Was the flow matching trainer set with SetupTraining?", ("Name", GetName()))
27   Завершает вызов без значения
30 Если (LearningAgentsFlowMatchingTrainer->IsTraining())
32   Вызывает UE_LOGFMT(LogLearning, Warning, "{Name}: Cannot start training when an existing training process is active!", ("Name", GetName()))
33   Завершает вызов без значения
36 Вызывает UE_LOGFMT(LogLearning, Display, "{Name}: Starting training...", ("Name", GetName()))
38 Вызывает LearningAgentsFlowMatchingTrainer->BeginTraining(Recording, FlowMatchingTrainerSettings, FlowMatchingTrainerTrainingSettings, FlowMatchingTrainerPathSettings)
40 Вызывает FTSTicker::GetCoreTicker().AddTicker( FTickerDelegate::CreateLambda([this](float DeltaTime)->bool { if (LearningAgentsFlowMatchingTrainer->IsTraining()) { LearningAgentsFlowMatchingTrainer->IterateTraining(); return true; } return false; }), TrainingTickInterval )
```

<a id="sym-253747"></a>

## ALearningAgentsFlowMatchingTrainerEditor::StartTraining::__anond3e735440102

Plugins/Experimental/LearningAgents/Source/LearningAgentsTrainingEditor/Private/LearningAgentsFlowMatchingTrainerEditor.cpp, строка 41 · function

```
bool ALearningAgentsFlowMatchingTrainerEditor::StartTraining::__anond3e735440102(float DeltaTime)
```

Лямбда AST · строки 41–48

```
41 Захват лямбды — [this]
42 Если (LearningAgentsFlowMatchingTrainer->IsTraining())
44   Вызывает LearningAgentsFlowMatchingTrainer->IterateTraining()
45   Возвращает true
47 Возвращает false
```

<a id="sym-253748"></a>

## ALearningAgentsFlowMatchingTrainerEditor::StartExport

Plugins/Experimental/LearningAgents/Source/LearningAgentsTrainingEditor/Private/LearningAgentsFlowMatchingTrainerEditor.cpp, строка 53 · function

```
void ALearningAgentsFlowMatchingTrainerEditor::StartExport(UE::Learning::ETrainerExportFlags Flags)
```

AST · строки 53–77

```
55 Записывает в ExportFlags значение Flags
57 Объявляет — ULearningAgentsFlowMatchingTrainer* Trainer = Cast<ULearningAgentsFlowMatchingTrainer>(SetupTraining());
58 Если (!Trainer)
60   Вызывает UE_LOGFMT(LogLearning, Error, "{Name}: Export failed. Invalid flow matching trainer. Was the flow matching trainer set with SetupTraining?", ("Name", GetName()))
61   Записывает в ExportFlags значение UE::Learning::ETrainerExportFlags::All
62   Завершает вызов без значения
65 Если (!FileTrainer)
67   Вызывает UE_LOGFMT(LogLearning, Error, "{Name}: Export failed. No file communicator. Use MakeFileCommunicator in your SetupTraining Blueprint.", ("Name", GetName()))
68   Записывает в ExportFlags значение UE::Learning::ETrainerExportFlags::All
69   Завершает вызов без значения
72 Вызывает UE_LOGFMT(LogLearning, Display, "{Name}: Exporting training materials...", ("Name", GetName()))
74 Вызывает Trainer->ExportToFile(*FileTrainer, Recording, FlowMatchingTrainerSettings, FlowMatchingTrainerTrainingSettings, Flags)
76 Записывает в ExportFlags значение UE::Learning::ETrainerExportFlags::All
```

<a id="sym-253749"></a>

## ALearningAgentsFlowMatchingTrainerEditor::StopTraining

Plugins/Experimental/LearningAgents/Source/LearningAgentsTrainingEditor/Private/LearningAgentsFlowMatchingTrainerEditor.cpp, строка 79 · function

```
void ALearningAgentsFlowMatchingTrainerEditor::StopTraining()
```

AST · строки 79–94

```
81 Если (!LearningAgentsFlowMatchingTrainer)
83   Вызывает UE_LOGFMT(LogLearning, Error, "{Name}: Cannot stop training with an invalid flow matching trainer.", ("Name", GetName()))
84   Завершает вызов без значения
86 Если (!LearningAgentsFlowMatchingTrainer->IsTraining())
88   Вызывает UE_LOGFMT(LogLearning, Warning, "{Name}: There is no training active. Cannot stop training when training has not started.", ("Name", GetName()))
89   Завершает вызов без значения
92 Вызывает UE_LOGFMT(LogLearning, Display, "{Name}: Ending training...", ("Name", GetName()))
93 Вызывает LearningAgentsFlowMatchingTrainer->EndTraining()
```

<a id="sym-253750"></a>

## ALearningAgentsFlowMatchingTrainerEditor::IsTraining

Plugins/Experimental/LearningAgents/Source/LearningAgentsTrainingEditor/Private/LearningAgentsFlowMatchingTrainerEditor.cpp, строка 96 · function

```
bool ALearningAgentsFlowMatchingTrainerEditor::IsTraining() const
```

AST · строки 96–103

```
98 Если (LearningAgentsFlowMatchingTrainer)
100   Возвращает LearningAgentsFlowMatchingTrainer->IsTraining()
102 Возвращает false
```

<a id="sym-253751"></a>

## ALearningAgentsImitationTrainerEditor::ALearningAgentsImitationTrainerEditor

Plugins/Experimental/LearningAgents/Source/LearningAgentsTrainingEditor/Private/LearningAgentsImitationTrainerEditor.cpp, строка 10 · function

```
ALearningAgentsImitationTrainerEditor::ALearningAgentsImitationTrainerEditor()
```

AST · строки 10–10

```
10 Пустое тело функции.
```

<a id="sym-253752"></a>

## ALearningAgentsImitationTrainerEditor::StartTraining

Plugins/Experimental/LearningAgents/Source/LearningAgentsTrainingEditor/Private/LearningAgentsImitationTrainerEditor.cpp, строка 12 · function

```
void ALearningAgentsImitationTrainerEditor::StartTraining()
```

AST · строки 12–50

```
14 Если (ULearningAgentsImitationTrainer* Trainer = Cast<ULearningAgentsImitationTrainer>(SetupTraining()))
16   Записывает в LearningAgentsImitationTrainer значение Trainer
18 Иначе
20   Записывает в LearningAgentsImitationTrainer значение nullptr
23 Если (!LearningAgentsImitationTrainer)
25   Вызывает UE_LOGF(LogLearning, Error, "%ls: Training has failed. Invalid imitation trainer. Was the imitation trainer set with SetupTraining?", *GetName())
26   Завершает вызов без значения
29 Если (LearningAgentsImitationTrainer->IsTraining())
31   Вызывает UE_LOGF(LogLearning, Warning, "%ls: Cannot start training when an existing training process is active!", *GetName())
32   Завершает вызов без значения
35 Вызывает UE_LOGF(LogLearning, Display, "%ls: Starting training...", *GetName())
37 Вызывает LearningAgentsImitationTrainer->BeginTraining(Recording, ImitationTrainerSettings, ImitationTrainerTrainingSettings, ImitationTrainerPathSettings)
39 Вызывает FTSTicker::GetCoreTicker().AddTicker( FTickerDelegate::CreateLambda([this](float DeltaTime)->bool { if (LearningAgentsImitationTrainer->IsTraining()) { LearningAgentsImitationTrainer->IterateTraining(); return true; } return false; }), TrainingTickInterval )
```

<a id="sym-253753"></a>

## ALearningAgentsImitationTrainerEditor::StartTraining::__anon303cd38f0102

Plugins/Experimental/LearningAgents/Source/LearningAgentsTrainingEditor/Private/LearningAgentsImitationTrainerEditor.cpp, строка 40 · function

```
bool ALearningAgentsImitationTrainerEditor::StartTraining::__anon303cd38f0102(float DeltaTime)
```

Лямбда AST · строки 40–47

```
40 Захват лямбды — [this]
41 Если (LearningAgentsImitationTrainer->IsTraining())
43   Вызывает LearningAgentsImitationTrainer->IterateTraining()
44   Возвращает true
46 Возвращает false
```

<a id="sym-253754"></a>

## ALearningAgentsImitationTrainerEditor::StartExport

Plugins/Experimental/LearningAgents/Source/LearningAgentsTrainingEditor/Private/LearningAgentsImitationTrainerEditor.cpp, строка 52 · function

```
void ALearningAgentsImitationTrainerEditor::StartExport(UE::Learning::ETrainerExportFlags Flags)
```

AST · строки 52–76

```
54 Записывает в ExportFlags значение Flags
56 Объявляет — ULearningAgentsImitationTrainer* Trainer = Cast<ULearningAgentsImitationTrainer>(SetupTraining());
57 Если (!Trainer)
59   Вызывает UE_LOGF(LogLearning, Error, "%ls: Export failed. Invalid imitation trainer. Was the imitation trainer set with SetupTraining?", *GetName())
60   Записывает в ExportFlags значение UE::Learning::ETrainerExportFlags::All
61   Завершает вызов без значения
64 Если (!FileTrainer)
66   Вызывает UE_LOGF(LogLearning, Error, "%ls: Export failed. No file communicator. Use MakeFileCommunicator in your SetupTraining Blueprint.", *GetName())
67   Записывает в ExportFlags значение UE::Learning::ETrainerExportFlags::All
68   Завершает вызов без значения
71 Вызывает UE_LOGF(LogLearning, Display, "%ls: Exporting training materials...", *GetName())
73 Вызывает Trainer->ExportToFile(*FileTrainer, Recording, ImitationTrainerSettings, ImitationTrainerTrainingSettings, Flags)
75 Записывает в ExportFlags значение UE::Learning::ETrainerExportFlags::All
```

<a id="sym-253755"></a>

## ALearningAgentsImitationTrainerEditor::StopTraining

Plugins/Experimental/LearningAgents/Source/LearningAgentsTrainingEditor/Private/LearningAgentsImitationTrainerEditor.cpp, строка 78 · function

```
void ALearningAgentsImitationTrainerEditor::StopTraining()
```

AST · строки 78–93

```
80 Если (!LearningAgentsImitationTrainer)
82   Вызывает UE_LOGF(LogLearning, Error, "%ls: Cannot stop training with an invalid imitation trainer.", *GetName())
83   Завершает вызов без значения
85 Если (!LearningAgentsImitationTrainer->IsTraining())
87   Вызывает UE_LOGF(LogLearning, Warning, "%ls: There is no training active. Cannot stop training when training has not started.", *GetName())
88   Завершает вызов без значения
91 Вызывает UE_LOGF(LogLearning, Display, "%ls: Ending training...", *GetName())
92 Вызывает LearningAgentsImitationTrainer->EndTraining()
```

<a id="sym-253756"></a>

## ALearningAgentsImitationTrainerEditor::IsTraining

Plugins/Experimental/LearningAgents/Source/LearningAgentsTrainingEditor/Private/LearningAgentsImitationTrainerEditor.cpp, строка 95 · function

```
bool ALearningAgentsImitationTrainerEditor::IsTraining() const
```

AST · строки 95–102

```
97 Если (LearningAgentsImitationTrainer)
99   Возвращает LearningAgentsImitationTrainer->IsTraining()
101 Возвращает false
```

<a id="sym-253757"></a>

## ALearningAgentsTrainerEditorBase::ALearningAgentsTrainerEditorBase

Plugins/Experimental/LearningAgents/Source/LearningAgentsTrainingEditor/Private/LearningAgentsTrainerEditorBase.cpp, строка 10 · function

```
ALearningAgentsTrainerEditorBase::ALearningAgentsTrainerEditorBase()
```

AST · строки 10–13

```
12 Записывает в LearningAgentsManager значение CreateDefaultSubobject<ULearningAgentsManager>(TEXT("LearningAgentsManager"))
```

<a id="sym-253758"></a>

## ALearningAgentsTrainerEditorBase::MakeFileCommunicator

Plugins/Experimental/LearningAgents/Source/LearningAgentsTrainingEditor/Private/LearningAgentsTrainerEditorBase.cpp, строка 15 · function

```
FLearningAgentsCommunicator ALearningAgentsTrainerEditorBase::MakeFileCommunicator(FDirectoryPath EditorIntermediateRelativePath)
```

AST · строки 15–21

```
17 Записывает в FileTrainer значение MakeShared<UE::Learning::FFileTrainer>(UE::Learning::Trainer::GetIntermediatePath(EditorIntermediateRelativePath.Path), ExportFlags)
18 Объявляет — FLearningAgentsCommunicator Communicator;
19 Записывает в Communicator.Trainer значение FileTrainer
20 Возвращает Communicator
```

<a id="sym-253759"></a>

## FLearningAgentsTrainerEditorDetails::MakeInstance

Plugins/Experimental/LearningAgents/Source/LearningAgentsTrainingEditor/Private/LearningAgentsTrainerEditorDetails.cpp, строка 17 · function

```
TSharedRef<IDetailCustomization> FLearningAgentsTrainerEditorDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FLearningAgentsTrainerEditorDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает MakeShareable(new FLearningAgentsTrainerEditorDetails)
```

<a id="sym-253760"></a>

## FLearningAgentsTrainerEditorDetails::CustomizeDetails

Plugins/Experimental/LearningAgents/Source/LearningAgentsTrainingEditor/Private/LearningAgentsTrainerEditorDetails.cpp, строка 22 · function

```
void FLearningAgentsTrainerEditorDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 22–136

```
24 Вызывает DetailBuilder.GetObjectsBeingCustomized(EditedObjects)
25 Объявляет — IDetailCategoryBuilder& Category = DetailBuilder.EditCategory("LearningAgents");
27 Операция — Category.AddCustomRow(LOCTEXT("RunTrainingCategory", "Run Training")) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("RunTrainingLabel", "Run Training")) .Font(DetailBuilder.GetDetailFont()) ] .ValueContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f, 0.0f) [ SNew(SButton) .Text(LOCTEXT("RunTrainingButton", "Run")) .OnClicked(FOnClicked::CreateSP(this, &FLearningAgentsTrainerEditorDetails::OnRunClicked)) .IsEnabled_Lambda([this]() { if (EditedObjects.Num() > 0) { if (ALearningAgentsTrainerEditorBase* TrainerEditor = Cast<ALearningAgentsTrainerEditorBase>(EditedObjects[0].Get())) { return !TrainerEditor->IsTraining(); } } return false; }) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f, 0.0f) [ SNew(SButton) .Text(LOCTEXT("StopTrainingButton", "Stop")) .OnClicked(FOnClicked::CreateSP(this, &FLearningAgentsTrainerEditorDetails::OnStopClicked)) .IsEnabled_Lambda([this]() { if (EditedObjects.Num() > 0) { if (ALearningAgentsTrainerEditorBase* TrainerEditor = Cast<ALearningAgentsTrainerEditorBase>(EditedObjects[0].Get())) { return TrainerEditor->IsTraining(); } } return false; }) ] ]
77 Объявляет — auto IsNotTrainingLambda = [this]() { if (EditedObjects.Num() > 0) { if (ALearningAgentsTrainerEditorBase* TrainerEditor = Cast<ALearningAgentsTrainerEditorBase>(EditedObjects[0].Get())) { return !TrainerEditor->IsTraining(); } } return false; };
89 Операция — Category.AddCustomRow(LOCTEXT("ExportCategory", "Export")) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("ExportLabel", "Export")) .Font(DetailBuilder.GetDetailFont()) ] .ValueContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f, 0.0f) [ SNew(SButton) .Text(LOCTEXT("ExportAllButton", "All")) .OnClicked(FOnClicked::CreateSP(this, &FLearningAgentsTrainerEditorDetails::OnExportAllClicked)) .IsEnabled_Lambda(IsNotTrainingLambda) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f, 0.0f) [ SNew(SButton) .Text(LOCTEXT("ExportNetworksButton", "Networks")) .OnClicked(FOnClicked::CreateSP(this, &FLearningAgentsTrainerEditorDetails::OnExportNetworksClicked)) .IsEnabled_Lambda(IsNotTrainingLambda) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f, 0.0f) [ SNew(SButton) .Text(LOCTEXT("ExportReplayBuffersButton", "Replay Buffers")) .OnClicked(FOnClicked::CreateSP(this, &FLearningAgentsTrainerEditorDetails::OnExportReplayBuffersClicked)) .IsEnabled_Lambda(IsNotTrainingLambda) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f, 0.0f) [ SNew(SButton) .Text(LOCTEXT("ExportTrainerConfigButton", "Trainer Config")) .OnClicked(FOnClicked::CreateSP(this, &FLearningAgentsTrainerEditorDetails::OnExportTrainerConfigClicked)) .IsEnabled_Lambda(IsNotTrainingLambda) ] ]
```

<a id="sym-253761"></a>

## FLearningAgentsTrainerEditorDetails::CustomizeDetails::__anoncf9f4fe70102

Plugins/Experimental/LearningAgents/Source/LearningAgentsTrainingEditor/Private/LearningAgentsTrainerEditorDetails.cpp, строка 45 · function

```
FLearningAgentsTrainerEditorDetails::CustomizeDetails::__anoncf9f4fe70102()
```

Лямбда AST · строки 45–54

```
44 Захват лямбды — [this]
46 Если (EditedObjects.Num() > 0)
48   Если (ALearningAgentsTrainerEditorBase* TrainerEditor = Cast<ALearningAgentsTrainerEditorBase>(EditedObjects[0].Get()))
50     Возвращает !TrainerEditor->IsTraining()
53 Возвращает false
```

<a id="sym-253762"></a>

## FLearningAgentsTrainerEditorDetails::CustomizeDetails::__anoncf9f4fe70202

Plugins/Experimental/LearningAgents/Source/LearningAgentsTrainingEditor/Private/LearningAgentsTrainerEditorDetails.cpp, строка 64 · function

```
FLearningAgentsTrainerEditorDetails::CustomizeDetails::__anoncf9f4fe70202()
```

Лямбда AST · строки 64–73

```
63 Захват лямбды — [this]
65 Если (EditedObjects.Num() > 0)
67   Если (ALearningAgentsTrainerEditorBase* TrainerEditor = Cast<ALearningAgentsTrainerEditorBase>(EditedObjects[0].Get()))
69     Возвращает TrainerEditor->IsTraining()
72 Возвращает false
```

<a id="sym-253763"></a>

## FLearningAgentsTrainerEditorDetails::CustomizeDetails::__anoncf9f4fe70302

Plugins/Experimental/LearningAgents/Source/LearningAgentsTrainingEditor/Private/LearningAgentsTrainerEditorDetails.cpp, строка 78 · function

```
FLearningAgentsTrainerEditorDetails::CustomizeDetails::__anoncf9f4fe70302()
```

Лямбда AST · строки 78–87

```
77 Захват лямбды — [this]
79 Если (EditedObjects.Num() > 0)
81   Если (ALearningAgentsTrainerEditorBase* TrainerEditor = Cast<ALearningAgentsTrainerEditorBase>(EditedObjects[0].Get()))
83     Возвращает !TrainerEditor->IsTraining()
86 Возвращает false
```

<a id="sym-253764"></a>

## FLearningAgentsTrainerEditorDetails::OnRunClicked

Plugins/Experimental/LearningAgents/Source/LearningAgentsTrainingEditor/Private/LearningAgentsTrainerEditorDetails.cpp, строка 138 · function

```
FReply FLearningAgentsTrainerEditorDetails::OnRunClicked()
```

AST · строки 138–148

```
140 Если (EditedObjects.Num() > 0)
142   Если (ALearningAgentsTrainerEditorBase* TrainerEditor = Cast<ALearningAgentsTrainerEditorBase>(EditedObjects[0].Get()))
144     Вызывает TrainerEditor->StartTraining()
147 Возвращает FReply::Handled()
```

<a id="sym-253765"></a>

## FLearningAgentsTrainerEditorDetails::OnStopClicked

Plugins/Experimental/LearningAgents/Source/LearningAgentsTrainingEditor/Private/LearningAgentsTrainerEditorDetails.cpp, строка 150 · function

```
FReply FLearningAgentsTrainerEditorDetails::OnStopClicked()
```

AST · строки 150–160

```
152 Если (EditedObjects.Num() > 0)
154   Если (ALearningAgentsTrainerEditorBase* TrainerEditor = Cast<ALearningAgentsTrainerEditorBase>(EditedObjects[0].Get()))
156     Вызывает TrainerEditor->StopTraining()
159 Возвращает FReply::Handled()
```

<a id="sym-253766"></a>

## FLearningAgentsTrainerEditorDetails::OnExportAllClicked

Plugins/Experimental/LearningAgents/Source/LearningAgentsTrainingEditor/Private/LearningAgentsTrainerEditorDetails.cpp, строка 162 · function

```
FReply FLearningAgentsTrainerEditorDetails::OnExportAllClicked()
```

AST · строки 162–172

```
164 Если (EditedObjects.Num() > 0)
166   Если (ALearningAgentsTrainerEditorBase* TrainerEditor = Cast<ALearningAgentsTrainerEditorBase>(EditedObjects[0].Get()))
168     Вызывает TrainerEditor->StartExport(UE::Learning::ETrainerExportFlags::All)
171 Возвращает FReply::Handled()
```

<a id="sym-253767"></a>

## FLearningAgentsTrainerEditorDetails::OnExportNetworksClicked

Plugins/Experimental/LearningAgents/Source/LearningAgentsTrainingEditor/Private/LearningAgentsTrainerEditorDetails.cpp, строка 174 · function

```
FReply FLearningAgentsTrainerEditorDetails::OnExportNetworksClicked()
```

AST · строки 174–184

```
176 Если (EditedObjects.Num() > 0)
178   Если (ALearningAgentsTrainerEditorBase* TrainerEditor = Cast<ALearningAgentsTrainerEditorBase>(EditedObjects[0].Get()))
180     Вызывает TrainerEditor->StartExport(UE::Learning::ETrainerExportFlags::Networks)
183 Возвращает FReply::Handled()
```

<a id="sym-253768"></a>

## FLearningAgentsTrainerEditorDetails::OnExportReplayBuffersClicked

Plugins/Experimental/LearningAgents/Source/LearningAgentsTrainingEditor/Private/LearningAgentsTrainerEditorDetails.cpp, строка 186 · function

```
FReply FLearningAgentsTrainerEditorDetails::OnExportReplayBuffersClicked()
```

AST · строки 186–196

```
188 Если (EditedObjects.Num() > 0)
190   Если (ALearningAgentsTrainerEditorBase* TrainerEditor = Cast<ALearningAgentsTrainerEditorBase>(EditedObjects[0].Get()))
192     Вызывает TrainerEditor->StartExport(UE::Learning::ETrainerExportFlags::ReplayBuffers)
195 Возвращает FReply::Handled()
```

<a id="sym-253769"></a>

## FLearningAgentsTrainerEditorDetails::OnExportTrainerConfigClicked

Plugins/Experimental/LearningAgents/Source/LearningAgentsTrainingEditor/Private/LearningAgentsTrainerEditorDetails.cpp, строка 198 · function

```
FReply FLearningAgentsTrainerEditorDetails::OnExportTrainerConfigClicked()
```

AST · строки 198–208

```
200 Если (EditedObjects.Num() > 0)
202   Если (ALearningAgentsTrainerEditorBase* TrainerEditor = Cast<ALearningAgentsTrainerEditorBase>(EditedObjects[0].Get()))
204     Вызывает TrainerEditor->StartExport(UE::Learning::ETrainerExportFlags::TrainerConfig)
207 Возвращает FReply::Handled()
```

<a id="sym-253770"></a>

## FLearningAgentsTrainingEditorModule::StartupModule

Plugins/Experimental/LearningAgents/Source/LearningAgentsTrainingEditor/Private/LearningAgentsTrainingEditor.cpp, строка 11 · function

```
void FLearningAgentsTrainingEditorModule::StartupModule()
```

AST · строки 11–22

```
13 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
14 Вызывает PropertyModule.RegisterCustomClassLayout( ALearningAgentsImitationTrainerEditor::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FLearningAgentsTrainerEditorDetails::MakeInstance) )
18 Вызывает PropertyModule.RegisterCustomClassLayout( ALearningAgentsFlowMatchingTrainerEditor::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FLearningAgentsTrainerEditorDetails::MakeInstance) )
```

<a id="sym-253771"></a>

## FLearningAgentsTrainingEditorModule::ShutdownModule

Plugins/Experimental/LearningAgents/Source/LearningAgentsTrainingEditor/Private/LearningAgentsTrainingEditor.cpp, строка 24 · function

```
void FLearningAgentsTrainingEditorModule::ShutdownModule()
```

AST · строки 24–32

```
26 Если (FModuleManager::Get().IsModuleLoaded("PropertyEditor"))
28   Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
29   Вызывает PropertyModule.UnregisterCustomClassLayout(ALearningAgentsImitationTrainerEditor::StaticClass()->GetFName())
30   Вызывает PropertyModule.UnregisterCustomClassLayout(ALearningAgentsFlowMatchingTrainerEditor::StaticClass()->GetFName())
```

<a id="sym-253772"></a>

## ULearningAgentsDepthMapWidget::SetDepthValues

Plugins/Experimental/LearningAgents/Source/LearningAgentsTrainingEditor/Public/LearningAgentsDepthMapVisualizer.h, строка 19 · prototype

```
UE_API void ULearningAgentsDepthMapWidget::SetDepthValues(const TArray<float> & InDepthValues)
```

[Разбор связанной реализации](symbols-0254.md#sym-253742)

<a id="sym-253773"></a>

## ULearningAgentsDepthMapWidget::InitializeView

Plugins/Experimental/LearningAgents/Source/LearningAgentsTrainingEditor/Public/LearningAgentsDepthMapVisualizer.h, строка 20 · prototype

```
UE_API void ULearningAgentsDepthMapWidget::InitializeView(FVector2D RenderSize,FVector2D RenderPosition,int32 DMapHeight,int32 DMapWidth)
```

[Разбор связанной реализации](symbols-0254.md#sym-253743)

<a id="sym-253774"></a>

## ULearningAgentsDepthMapWidget::OnCanvasRenderTargetUpdate

Plugins/Experimental/LearningAgents/Source/LearningAgentsTrainingEditor/Public/LearningAgentsDepthMapVisualizer.h, строка 28 · prototype

```
void ULearningAgentsDepthMapWidget::OnCanvasRenderTargetUpdate(UCanvas * Canvas,int32 Width,int32 Height)
```

[Разбор связанной реализации](symbols-0254.md#sym-253744)

<a id="sym-253775"></a>

## ULearningAgentsDepthMapVisualizerComponent::ULearningAgentsDepthMapVisualizerComponent

Plugins/Experimental/LearningAgents/Source/LearningAgentsTrainingEditor/Public/LearningAgentsDepthMapVisualizer.h, строка 37 · prototype

```
ULearningAgentsDepthMapVisualizerComponent::ULearningAgentsDepthMapVisualizerComponent()
```

[Разбор связанной реализации](symbols-0254.md#sym-253739)

<a id="sym-253776"></a>

## ULearningAgentsDepthMapVisualizerComponent::TickComponent

Plugins/Experimental/LearningAgents/Source/LearningAgentsTrainingEditor/Public/LearningAgentsDepthMapVisualizer.h, строка 45 · prototype

```
void ULearningAgentsDepthMapVisualizerComponent::TickComponent(float DeltaTime,ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-0254.md#sym-253740)

<a id="sym-253777"></a>

## ULearningAgentsDepthMapVisualizerComponent::BeginPlay

Plugins/Experimental/LearningAgents/Source/LearningAgentsTrainingEditor/Public/LearningAgentsDepthMapVisualizer.h, строка 48 · prototype

```
void ULearningAgentsDepthMapVisualizerComponent::BeginPlay()
```

[Разбор связанной реализации](symbols-0254.md#sym-253741)

<a id="sym-253778"></a>

## ALearningAgentsFlowMatchingTrainerEditor::ALearningAgentsFlowMatchingTrainerEditor

Plugins/Experimental/LearningAgents/Source/LearningAgentsTrainingEditor/Public/LearningAgentsFlowMatchingTrainerEditor.h, строка 23 · prototype

```
UE_API ALearningAgentsFlowMatchingTrainerEditor::ALearningAgentsFlowMatchingTrainerEditor()
```

[Разбор связанной реализации](symbols-0254.md#sym-253745)

<a id="sym-253779"></a>

## ALearningAgentsFlowMatchingTrainerEditor::StartTraining

Plugins/Experimental/LearningAgents/Source/LearningAgentsTrainingEditor/Public/LearningAgentsFlowMatchingTrainerEditor.h, строка 25 · prototype

```
UE_API void ALearningAgentsFlowMatchingTrainerEditor::StartTraining()
```

[Разбор связанной реализации](symbols-0254.md#sym-253746)

<a id="sym-253780"></a>

## ALearningAgentsFlowMatchingTrainerEditor::StopTraining

Plugins/Experimental/LearningAgents/Source/LearningAgentsTrainingEditor/Public/LearningAgentsFlowMatchingTrainerEditor.h, строка 27 · prototype

```
UE_API void ALearningAgentsFlowMatchingTrainerEditor::StopTraining()
```

[Разбор связанной реализации](symbols-0254.md#sym-253749)

<a id="sym-253781"></a>

## ALearningAgentsFlowMatchingTrainerEditor::IsTraining

Plugins/Experimental/LearningAgents/Source/LearningAgentsTrainingEditor/Public/LearningAgentsFlowMatchingTrainerEditor.h, строка 29 · prototype

```
UE_API bool ALearningAgentsFlowMatchingTrainerEditor::IsTraining() const
```

[Разбор связанной реализации](symbols-0254.md#sym-253750)

<a id="sym-253782"></a>

## ALearningAgentsFlowMatchingTrainerEditor::StartExport

Plugins/Experimental/LearningAgents/Source/LearningAgentsTrainingEditor/Public/LearningAgentsFlowMatchingTrainerEditor.h, строка 31 · prototype

```
UE_API void ALearningAgentsFlowMatchingTrainerEditor::StartExport(UE::Learning::ETrainerExportFlags Flags)
```

[Разбор связанной реализации](symbols-0254.md#sym-253748)

<a id="sym-253783"></a>

## ALearningAgentsImitationTrainerEditor::ALearningAgentsImitationTrainerEditor

Plugins/Experimental/LearningAgents/Source/LearningAgentsTrainingEditor/Public/LearningAgentsImitationTrainerEditor.h, строка 22 · prototype

```
UE_API ALearningAgentsImitationTrainerEditor::ALearningAgentsImitationTrainerEditor()
```

[Разбор связанной реализации](symbols-0254.md#sym-253751)

<a id="sym-253784"></a>

## ALearningAgentsImitationTrainerEditor::StartTraining

Plugins/Experimental/LearningAgents/Source/LearningAgentsTrainingEditor/Public/LearningAgentsImitationTrainerEditor.h, строка 25 · prototype

```
UE_API void ALearningAgentsImitationTrainerEditor::StartTraining()
```

[Разбор связанной реализации](symbols-0254.md#sym-253752)

Комментарий исходника

```
Start training.
```

<a id="sym-253785"></a>

## ALearningAgentsImitationTrainerEditor::StopTraining

Plugins/Experimental/LearningAgents/Source/LearningAgentsTrainingEditor/Public/LearningAgentsImitationTrainerEditor.h, строка 28 · prototype

```
UE_API void ALearningAgentsImitationTrainerEditor::StopTraining()
```

[Разбор связанной реализации](symbols-0254.md#sym-253755)

Комментарий исходника

```
Stop training.
```

<a id="sym-253786"></a>

## ALearningAgentsImitationTrainerEditor::IsTraining

Plugins/Experimental/LearningAgents/Source/LearningAgentsTrainingEditor/Public/LearningAgentsImitationTrainerEditor.h, строка 30 · prototype

```
UE_API bool ALearningAgentsImitationTrainerEditor::IsTraining() const
```

[Разбор связанной реализации](symbols-0254.md#sym-253756)

<a id="sym-253787"></a>

## ALearningAgentsImitationTrainerEditor::StartExport

Plugins/Experimental/LearningAgents/Source/LearningAgentsTrainingEditor/Public/LearningAgentsImitationTrainerEditor.h, строка 32 · prototype

```
UE_API void ALearningAgentsImitationTrainerEditor::StartExport(UE::Learning::ETrainerExportFlags Flags)
```

[Разбор связанной реализации](symbols-0254.md#sym-253754)

<a id="sym-253788"></a>

## ALearningAgentsTrainerEditorBase::ALearningAgentsTrainerEditorBase

Plugins/Experimental/LearningAgents/Source/LearningAgentsTrainingEditor/Public/LearningAgentsTrainerEditorBase.h, строка 23 · prototype

```
ALearningAgentsTrainerEditorBase::ALearningAgentsTrainerEditorBase()
```

[Разбор связанной реализации](symbols-0254.md#sym-253757)

<a id="sym-253789"></a>

## ALearningAgentsTrainerEditorBase::SetupTraining

Plugins/Experimental/LearningAgents/Source/LearningAgentsTrainingEditor/Public/LearningAgentsTrainerEditorBase.h, строка 27 · prototype

```
ULearningAgentsManagerListener * ALearningAgentsTrainerEditorBase::SetupTraining()
```

Явное объявление · строки 27–27

```
27 Объявляет событие ALearningAgentsTrainerEditorBase::SetupTraining для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-253790"></a>

## ALearningAgentsTrainerEditorBase::StartTraining

Plugins/Experimental/LearningAgents/Source/LearningAgentsTrainingEditor/Public/LearningAgentsTrainerEditorBase.h, строка 30 · prototype

```
void ALearningAgentsTrainerEditorBase::StartTraining()
```

Явное объявление · строки 30–30

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-253791"></a>

## ALearningAgentsTrainerEditorBase::StopTraining

Plugins/Experimental/LearningAgents/Source/LearningAgentsTrainingEditor/Public/LearningAgentsTrainerEditorBase.h, строка 33 · prototype

```
void ALearningAgentsTrainerEditorBase::StopTraining()
```

Явное объявление · строки 33–33

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-253792"></a>

## ALearningAgentsTrainerEditorBase::IsTraining

Plugins/Experimental/LearningAgents/Source/LearningAgentsTrainingEditor/Public/LearningAgentsTrainerEditorBase.h, строка 36 · prototype

```
bool ALearningAgentsTrainerEditorBase::IsTraining() const
```

Явное объявление · строки 36–36

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-253793"></a>

## ALearningAgentsTrainerEditorBase::MakeFileCommunicator

Plugins/Experimental/LearningAgents/Source/LearningAgentsTrainingEditor/Public/LearningAgentsTrainerEditorBase.h, строка 40 · prototype

```
FLearningAgentsCommunicator ALearningAgentsTrainerEditorBase::MakeFileCommunicator(FDirectoryPath EditorIntermediateRelativePath)
```

[Разбор связанной реализации](symbols-0254.md#sym-253758)

Комментарий исходника

```
Make File communicator to file training materials for external training.
```

<a id="sym-253794"></a>

## ALearningAgentsTrainerEditorBase::StartExport

Plugins/Experimental/LearningAgents/Source/LearningAgentsTrainingEditor/Public/LearningAgentsTrainerEditorBase.h, строка 43 · prototype

```
void ALearningAgentsTrainerEditorBase::StartExport(UE::Learning::ETrainerExportFlags Flags)
```

Явное объявление · строки 43–43

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-253795"></a>

## FLearningAgentsTrainerEditorDetails::MakeInstance

Plugins/Experimental/LearningAgents/Source/LearningAgentsTrainingEditor/Public/LearningAgentsTrainerEditorDetails.h, строка 14 · prototype

```
UE_API TSharedRef<IDetailCustomization> FLearningAgentsTrainerEditorDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0254.md#sym-253759)

<a id="sym-253796"></a>

## FLearningAgentsTrainerEditorDetails::CustomizeDetails

Plugins/Experimental/LearningAgents/Source/LearningAgentsTrainingEditor/Public/LearningAgentsTrainerEditorDetails.h, строка 15 · prototype

```
UE_API void FLearningAgentsTrainerEditorDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0254.md#sym-253760)

<a id="sym-253797"></a>

## FLearningAgentsTrainerEditorDetails::OnRunClicked

Plugins/Experimental/LearningAgents/Source/LearningAgentsTrainingEditor/Public/LearningAgentsTrainerEditorDetails.h, строка 19 · prototype

```
FReply FLearningAgentsTrainerEditorDetails::OnRunClicked()
```

[Разбор связанной реализации](symbols-0254.md#sym-253764)

<a id="sym-253798"></a>

## FLearningAgentsTrainerEditorDetails::OnStopClicked

Plugins/Experimental/LearningAgents/Source/LearningAgentsTrainingEditor/Public/LearningAgentsTrainerEditorDetails.h, строка 20 · prototype

```
FReply FLearningAgentsTrainerEditorDetails::OnStopClicked()
```

[Разбор связанной реализации](symbols-0254.md#sym-253765)

<a id="sym-253799"></a>

## FLearningAgentsTrainerEditorDetails::OnExportAllClicked

Plugins/Experimental/LearningAgents/Source/LearningAgentsTrainingEditor/Public/LearningAgentsTrainerEditorDetails.h, строка 21 · prototype

```
FReply FLearningAgentsTrainerEditorDetails::OnExportAllClicked()
```

[Разбор связанной реализации](symbols-0254.md#sym-253766)

<a id="sym-253800"></a>

## FLearningAgentsTrainerEditorDetails::OnExportNetworksClicked

Plugins/Experimental/LearningAgents/Source/LearningAgentsTrainingEditor/Public/LearningAgentsTrainerEditorDetails.h, строка 22 · prototype

```
FReply FLearningAgentsTrainerEditorDetails::OnExportNetworksClicked()
```

[Разбор связанной реализации](symbols-0254.md#sym-253767)

<a id="sym-253801"></a>

## FLearningAgentsTrainerEditorDetails::OnExportReplayBuffersClicked

Plugins/Experimental/LearningAgents/Source/LearningAgentsTrainingEditor/Public/LearningAgentsTrainerEditorDetails.h, строка 23 · prototype

```
FReply FLearningAgentsTrainerEditorDetails::OnExportReplayBuffersClicked()
```

[Разбор связанной реализации](symbols-0254.md#sym-253768)

<a id="sym-253802"></a>

## FLearningAgentsTrainerEditorDetails::OnExportTrainerConfigClicked

Plugins/Experimental/LearningAgents/Source/LearningAgentsTrainingEditor/Public/LearningAgentsTrainerEditorDetails.h, строка 24 · prototype

```
FReply FLearningAgentsTrainerEditorDetails::OnExportTrainerConfigClicked()
```

[Разбор связанной реализации](symbols-0254.md#sym-253769)

<a id="sym-253803"></a>

## FLearningAgentsTrainingEditorModule::StartupModule

Plugins/Experimental/LearningAgents/Source/LearningAgentsTrainingEditor/Public/LearningAgentsTrainingEditor.h, строка 11 · prototype

```
void FLearningAgentsTrainingEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0254.md#sym-253770)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-253804"></a>

## FLearningAgentsTrainingEditorModule::ShutdownModule

Plugins/Experimental/LearningAgents/Source/LearningAgentsTrainingEditor/Public/LearningAgentsTrainingEditor.h, строка 12 · prototype

```
void FLearningAgentsTrainingEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0254.md#sym-253771)

<a id="sym-253805"></a>

## FLearningModule::StartupModule

Plugins/Experimental/LearningCore/Source/Learning/Private/Learning.cpp, строка 5 · function

```
void FLearningModule::StartupModule()
```

AST · строки 5–8

```
6 Пустое тело функции.
```

<a id="sym-253806"></a>

## FLearningModule::ShutdownModule

Plugins/Experimental/LearningCore/Source/Learning/Private/Learning.cpp, строка 10 · function

```
void FLearningModule::ShutdownModule()
```

AST · строки 10–14

```
11 Пустое тело функции.
```

<a id="sym-253807"></a>

## UE::Learning::Action::Private::ArraySerializeRaw

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 14 · function

```
void UE::Learning::Action::Private::ArraySerializeRaw(FArchive & Ar,TArray<T> & Array)
```

AST · строки 14–29

```
16 Если (Ar.IsSaving())
18   Объявляет — int32 Num = Array.Num();
19   Операция — Ar << Num
20   Вызывает Ar.Serialize(Array.GetData(), Array.Num() * sizeof(T))
22 Иначе
22   Если (Ar.IsLoading())
24     Объявляет — int32 Num = 0;
25     Операция — Ar << Num
26     Вызывает Array.SetNumUninitialized(Num)
27     Вызывает Ar.Serialize(Array.GetData(), Array.Num() * sizeof(T))
```

<a id="sym-253808"></a>

## UE::Learning::Action::Private::ContainsDuplicates

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 31 · function

```
bool UE::Learning::Action::Private::ContainsDuplicates(const TArrayView<const FName> ElementNames)
```

AST · строки 31–36

```
33 Объявляет — TSet<FName, DefaultKeyFuncs<FName>, TInlineSetAllocator<32>> ElementNameSet;
34 Вызывает ElementNameSet.Append(ElementNames)
35 Возвращает ElementNames.Num() != ElementNameSet.Num()
```

<a id="sym-253809"></a>

## UE::Learning::Action::Private::CheckAllValid

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 38 · function

```
bool UE::Learning::Action::Private::CheckAllValid(const FSchema & Schema,const TArrayView<const FSchemaElement> Elements)
```

AST · строки 38–45

```
40 Перебор — for (const FSchemaElement SubElement : Elements)
42   Если (!Schema.IsValid(SubElement))
42     Возвращает false
44 Возвращает true
```

<a id="sym-253810"></a>

## UE::Learning::Action::Private::GetMaxActionVectorSize

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 47 · function

```
int32 UE::Learning::Action::Private::GetMaxActionVectorSize(const FSchema & Schema,const TArrayView<const FSchemaElement> Elements)
```

AST · строки 47–55

```
49 Объявляет — int32 Size = 0;
50 Перебор — for (const FSchemaElement SubElement : Elements)
52   Записывает в Size значение FMath::Max(Size, Schema.GetActionVectorSize(SubElement))
54 Возвращает Size
```

<a id="sym-253811"></a>

## UE::Learning::Action::Private::GetTotalActionVectorSize

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 57 · function

```
int32 UE::Learning::Action::Private::GetTotalActionVectorSize(const FSchema & Schema,const TArrayView<const FSchemaElement> Elements)
```

AST · строки 57–65

```
59 Объявляет — int32 Size = 0;
60 Перебор — for (const FSchemaElement SubElement : Elements)
62   Обновляет Size операцией += с Schema.GetActionVectorSize(SubElement)
64 Возвращает Size
```

<a id="sym-253812"></a>

## UE::Learning::Action::Private::GetTotalEncodedActionVectorSize

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 67 · function

```
int32 UE::Learning::Action::Private::GetTotalEncodedActionVectorSize(const FSchema & Schema,const TArrayView<const FSchemaElement> Elements)
```

AST · строки 67–75

```
69 Объявляет — int32 Size = 0;
70 Перебор — for (const FSchemaElement SubElement : Elements)
72   Обновляет Size операцией += с Schema.GetEncodedVectorSize(SubElement)
74 Возвращает Size
```

<a id="sym-253813"></a>

## UE::Learning::Action::Private::GetTotalActionDistributionVectorSize

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 77 · function

```
int32 UE::Learning::Action::Private::GetTotalActionDistributionVectorSize(const FSchema & Schema,const TArrayView<const FSchemaElement> Elements)
```

AST · строки 77–85

```
79 Объявляет — int32 Size = 0;
80 Перебор — for (const FSchemaElement SubElement : Elements)
82   Обновляет Size операцией += с Schema.GetActionDistributionVectorSize(SubElement)
84 Возвращает Size
```

<a id="sym-253814"></a>

## UE::Learning::Action::Private::GetTotalActionModifierVectorSize

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 87 · function

```
int32 UE::Learning::Action::Private::GetTotalActionModifierVectorSize(const FSchema & Schema,const TArrayView<const FSchemaElement> Elements)
```

AST · строки 87–95

```
89 Объявляет — int32 Size = 0;
90 Перебор — for (const FSchemaElement SubElement : Elements)
92   Обновляет Size операцией += с Schema.GetActionModifierVectorSize(SubElement)
94 Возвращает Size
```

<a id="sym-253815"></a>

## UE::Learning::Action::Private::CheckAllValid

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 97 · function

```
bool UE::Learning::Action::Private::CheckAllValid(const FObject & Object,const TArrayView<const FObjectElement> Elements)
```

AST · строки 97–104

```
99 Перебор — for (const FObjectElement SubElement : Elements)
101   Если (!Object.IsValid(SubElement))
101     Возвращает false
103 Возвращает true
```

<a id="sym-253816"></a>

## UE::Learning::Action::Private::CheckPriorProbabilitiesExclusive

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 106 · function

```
bool UE::Learning::Action::Private::CheckPriorProbabilitiesExclusive(const TArrayView<const float> PriorProbabilities,const float Epsilon=UE_KINDA_SMALL_NUMBER)
```

AST · строки 106–125

```
108 Если (PriorProbabilities.Num() == 0)
108   Возвращает true
110 Цикл — for (int32 Idx = 0; Idx < PriorProbabilities.Num(); Idx++)
112   Если (PriorProbabilities[Idx] < 0.0f || PriorProbabilities[Idx] > 1.0f)
114     Возвращает false
118 Объявляет — float Total = 0.0f;
119 Цикл — for (int32 Idx = 0; Idx < PriorProbabilities.Num(); Idx++)
121   Обновляет Total операцией += с PriorProbabilities[Idx]
124 Возвращает FMath::Abs(Total - 1.0f) < Epsilon
```

<a id="sym-253817"></a>

## UE::Learning::Action::Private::CheckPriorProbabilitiesInclusive

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 127 · function

```
bool UE::Learning::Action::Private::CheckPriorProbabilitiesInclusive(const TArrayView<const float> PriorProbabilities)
```

AST · строки 127–140

```
129 Если (PriorProbabilities.Num() == 0)
129   Возвращает true
131 Цикл — for (int32 Idx = 0; Idx < PriorProbabilities.Num(); Idx++)
133   Если (PriorProbabilities[Idx] < 0.0f || PriorProbabilities[Idx] > 1.0f)
135     Возвращает false
139 Возвращает true
```

<a id="sym-253818"></a>

## UE::Learning::Action::Private::CheckAllValid

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 142 · function

```
bool UE::Learning::Action::Private::CheckAllValid(const FModifier & Object,const TArrayView<const FModifierElement> Elements)
```

AST · строки 142–149

```
144 Перебор — for (const FModifierElement SubElement : Elements)
146   Если (!Object.IsValid(SubElement))
146     Возвращает false
148 Возвращает true
```

<a id="sym-253819"></a>

## UE::Learning::Action::Private::CheckExclusiveMaskValid

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 151 · function

```
bool UE::Learning::Action::Private::CheckExclusiveMaskValid(const TArrayView<const bool> Mask)
```

AST · строки 151–158

```
153 Цикл — for (int32 MaskIdx = 0; MaskIdx < Mask.Num(); MaskIdx++)
155   Если (!Mask[MaskIdx])
155     Возвращает true
157 Возвращает false
```

<a id="sym-253820"></a>

## UE::Learning::Action::Private::Logit

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 160 · function

```
float UE::Learning::Action::Private::Logit(const float X)
```

AST · строки 160–163

```
162 Возвращает FMath::Loge(FMath::Max(X / FMath::Max(1.0f - X, FLT_MIN), FLT_MIN))
```

<a id="sym-253821"></a>

## UE::Learning::Action::FSchema::CreateNull

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 172 · function

```
FSchemaElement UE::Learning::Action::FSchema::CreateNull(const FName Tag)
```

AST · строки 172–183

```
174 Объявляет — const int32 Index = Types.Add(EType::Null);
175 Вызывает Tags.Add(Tag)
176 Вызывает EncodedVectorSizes.Add(0)
177 Вызывает ActionVectorSizes.Add(0)
178 Вызывает ActionDistributionVectorSizes.Add(0)
179 Вызывает ActionModifierVectorSizes.Add(1)
180 Вызывает TypeDataIndices.Add(INDEX_NONE)
182 Возвращает { Index, Generation }
```

<a id="sym-253822"></a>

## UE::Learning::Action::FSchema::CreateContinuous

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 185 · function

```
FSchemaElement UE::Learning::Action::FSchema::CreateContinuous(const FSchemaContinuousParameters Parameters,const FName Tag)
```

AST · строки 185–235

```
187 Вызывает check(Parameters.Num >= 0)
189 Объявляет — FContinuousData ElementData;
190 Записывает в ElementData.Num значение Parameters.Num
191 Записывает в ElementData.NormalizationOption значение Parameters.NormalizationOption
193 Если (Parameters.NormalizationOption == ENormalization::Manual)
195   Вызывает check(Parameters.Scales.Num() == Parameters.Num or Parameters.Scales.IsEmpty())
196   Вызывает check(Parameters.Offsets.Num() == Parameters.Num or Parameters.Offsets.IsEmpty())
198   Записывает в ElementData.NormalizationIndexOffset значение NormalizationScales.Num()
201   Если (Parameters.Scales.Num() == Parameters.Num)
203     Вызывает NormalizationScales.Append(Parameters.Scales.GetData(), Parameters.Scales.Num())
205   Иначе
207     Цикл — for (int32 i = 0; i < Parameters.Num; i++)
209       Вызывает NormalizationScales.Add(1.0f)
213   Если (Parameters.Offsets.Num() == Parameters.Num)
215     Вызывает NormalizationOffsets.Append(Parameters.Offsets.GetData(), Parameters.Offsets.Num())
217   Иначе
219     Цикл — for (int32 i = 0; i < Parameters.Num; i++)
221       Вызывает NormalizationOffsets.Add(0.0f)
226 Объявляет — const int32 Index = Types.Add(EType::Continuous);
227 Вызывает Tags.Add(Tag)
228 Вызывает EncodedVectorSizes.Add(2 * Parameters.Num)
229 Вызывает ActionVectorSizes.Add(Parameters.Num)
230 Вызывает ActionDistributionVectorSizes.Add(2 * Parameters.Num)
231 Вызывает ActionModifierVectorSizes.Add(1 + 2 * Parameters.Num)
232 Вызывает TypeDataIndices.Add(ContinuousData.Add(ElementData))
234 Возвращает { Index, Generation }
```

<a id="sym-253823"></a>

## UE::Learning::Action::FSchema::CreateDiscreteExclusive

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 237 · function

```
FSchemaElement UE::Learning::Action::FSchema::CreateDiscreteExclusive(const FSchemaDiscreteExclusiveParameters Parameters,const FName Tag)
```

AST · строки 237–257

```
239 Вызывает check(Parameters.PriorProbabilities.Num() == Parameters.Num)
240 Вызывает check(Private::CheckPriorProbabilitiesExclusive(Parameters.PriorProbabilities))
242 Объявляет — FDiscreteExclusiveData ElementData;
243 Записывает в ElementData.Num значение Parameters.Num
244 Записывает в ElementData.PriorProbabilitiesOffset значение PriorProbabilities.Num()
246 Вызывает PriorProbabilities.Append(Parameters.PriorProbabilities)
248 Объявляет — const int32 Index = Types.Add(EType::DiscreteExclusive);
249 Вызывает Tags.Add(Tag)
250 Вызывает EncodedVectorSizes.Add(Parameters.Num)
251 Вызывает ActionVectorSizes.Add(Parameters.Num)
252 Вызывает ActionDistributionVectorSizes.Add(Parameters.Num)
253 Вызывает ActionModifierVectorSizes.Add(1 + Parameters.Num)
254 Вызывает TypeDataIndices.Add(DiscreteExclusiveData.Add(ElementData))
256 Возвращает { Index, Generation }
```

<a id="sym-253824"></a>

## UE::Learning::Action::FSchema::CreateDiscreteInclusive

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 259 · function

```
FSchemaElement UE::Learning::Action::FSchema::CreateDiscreteInclusive(const FSchemaDiscreteInclusiveParameters Parameters,const FName Tag)
```

AST · строки 259–279

```
261 Вызывает check(Parameters.PriorProbabilities.Num() == Parameters.Num)
262 Вызывает check(Private::CheckPriorProbabilitiesInclusive(Parameters.PriorProbabilities))
264 Объявляет — FDiscreteInclusiveData ElementData;
265 Записывает в ElementData.Num значение Parameters.Num
266 Записывает в ElementData.PriorProbabilitiesOffset значение PriorProbabilities.Num()
268 Вызывает PriorProbabilities.Append(Parameters.PriorProbabilities)
270 Объявляет — const int32 Index = Types.Add(EType::DiscreteInclusive);
271 Вызывает Tags.Add(Tag)
272 Вызывает EncodedVectorSizes.Add(Parameters.Num)
273 Вызывает ActionVectorSizes.Add(Parameters.Num)
274 Вызывает ActionDistributionVectorSizes.Add(Parameters.Num)
275 Вызывает ActionModifierVectorSizes.Add(1 + Parameters.Num)
276 Вызывает TypeDataIndices.Add(DiscreteInclusiveData.Add(ElementData))
278 Возвращает { Index, Generation }
```

<a id="sym-253825"></a>

## UE::Learning::Action::FSchema::CreateNamedDiscreteExclusive

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 281 · function

```
FSchemaElement UE::Learning::Action::FSchema::CreateNamedDiscreteExclusive(const FSchemaNamedDiscreteExclusiveParameters Parameters,const FName Tag)
```

AST · строки 281–305

```
283 Вызывает check(Parameters.PriorProbabilities.Num() == Parameters.ElementNames.Num())
284 Вызывает check(Private::CheckPriorProbabilitiesExclusive(Parameters.PriorProbabilities))
285 Вызывает check(!Private::ContainsDuplicates(Parameters.ElementNames))
287 Объявляет — FNamedDiscreteExclusiveData ElementData;
288 Записывает в ElementData.Num значение Parameters.ElementNames.Num()
289 Записывает в ElementData.PriorProbabilitiesOffset значение PriorProbabilities.Num()
290 Записывает в ElementData.ElementsOffset значение SubElementNames.Num()
292 Вызывает PriorProbabilities.Append(Parameters.PriorProbabilities)
293 Вызывает SubElementNames.Append(Parameters.ElementNames)
294 Цикл — for (int32 Idx = 0; Idx < ElementData.Num; Idx++)
294   Вызывает SubElementObjects.Add(FSchemaElement())
296 Объявляет — const int32 Index = Types.Add(EType::NamedDiscreteExclusive);
297 Вызывает Tags.Add(Tag)
298 Вызывает EncodedVectorSizes.Add(Parameters.ElementNames.Num())
299 Вызывает ActionVectorSizes.Add(Parameters.ElementNames.Num())
300 Вызывает ActionDistributionVectorSizes.Add(Parameters.ElementNames.Num())
301 Вызывает ActionModifierVectorSizes.Add(1 + Parameters.ElementNames.Num())
302 Вызывает TypeDataIndices.Add(NamedDiscreteExclusiveData.Add(ElementData))
304 Возвращает { Index, Generation }
```

<a id="sym-253826"></a>

## UE::Learning::Action::FSchema::CreateNamedDiscreteInclusive

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 307 · function

```
FSchemaElement UE::Learning::Action::FSchema::CreateNamedDiscreteInclusive(const FSchemaNamedDiscreteInclusiveParameters Parameters,const FName Tag)
```

AST · строки 307–331

```
309 Вызывает check(Parameters.PriorProbabilities.Num() == Parameters.ElementNames.Num())
310 Вызывает check(Private::CheckPriorProbabilitiesInclusive(Parameters.PriorProbabilities))
311 Вызывает check(!Private::ContainsDuplicates(Parameters.ElementNames))
313 Объявляет — FNamedDiscreteInclusiveData ElementData;
314 Записывает в ElementData.Num значение Parameters.ElementNames.Num()
315 Записывает в ElementData.PriorProbabilitiesOffset значение PriorProbabilities.Num()
316 Записывает в ElementData.ElementsOffset значение SubElementNames.Num()
318 Вызывает PriorProbabilities.Append(Parameters.PriorProbabilities)
319 Вызывает SubElementNames.Append(Parameters.ElementNames)
320 Цикл — for (int32 Idx = 0; Idx < ElementData.Num; Idx++)
320   Вызывает SubElementObjects.Add(FSchemaElement())
322 Объявляет — const int32 Index = Types.Add(EType::NamedDiscreteInclusive);
323 Вызывает Tags.Add(Tag)
324 Вызывает EncodedVectorSizes.Add(Parameters.ElementNames.Num())
325 Вызывает ActionVectorSizes.Add(Parameters.ElementNames.Num())
326 Вызывает ActionDistributionVectorSizes.Add(Parameters.ElementNames.Num())
327 Вызывает ActionModifierVectorSizes.Add(1 + Parameters.ElementNames.Num())
328 Вызывает TypeDataIndices.Add(NamedDiscreteInclusiveData.Add(ElementData))
330 Возвращает { Index, Generation }
```

<a id="sym-253827"></a>

## UE::Learning::Action::FSchema::CreateAnd

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 333 · function

```
FSchemaElement UE::Learning::Action::FSchema::CreateAnd(const FSchemaAndParameters Parameters,const FName Tag)
```

AST · строки 333–355

```
335 Вызывает check(Parameters.Elements.Num() == Parameters.ElementNames.Num())
336 Вызывает check(!Private::ContainsDuplicates(Parameters.ElementNames))
337 Вызывает check(Private::CheckAllValid(*this, Parameters.Elements))
339 Объявляет — FAndData ElementData;
340 Записывает в ElementData.Num значение Parameters.Elements.Num()
341 Записывает в ElementData.ElementsOffset значение SubElementObjects.Num()
343 Вызывает SubElementNames.Append(Parameters.ElementNames)
344 Вызывает SubElementObjects.Append(Parameters.Elements)
346 Объявляет — const int32 Index = Types.Add(EType::And);
347 Вызывает Tags.Add(Tag)
348 Вызывает EncodedVectorSizes.Add(Private::GetTotalEncodedActionVectorSize(*this, Parameters.Elements))
349 Вызывает ActionVectorSizes.Add(Private::GetTotalActionVectorSize(*this, Parameters.Elements))
350 Вызывает ActionDistributionVectorSizes.Add(Private::GetTotalActionDistributionVectorSize(*this, Parameters.Elements))
351 Вызывает ActionModifierVectorSizes.Add(1 + Private::GetTotalActionModifierVectorSize(*this, Parameters.Elements))
352 Вызывает TypeDataIndices.Add(AndData.Add(ElementData))
354 Возвращает { Index, Generation }
```

<a id="sym-253828"></a>

## UE::Learning::Action::FSchema::CreateOrExclusive

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 357 · function

```
FSchemaElement UE::Learning::Action::FSchema::CreateOrExclusive(const FSchemaOrExclusiveParameters Parameters,const FName Tag)
```

AST · строки 357–383

```
359 Вызывает check(Parameters.Elements.Num() == Parameters.ElementNames.Num())
360 Вызывает check(!Private::ContainsDuplicates(Parameters.ElementNames))
361 Вызывает check(Private::CheckAllValid(*this, Parameters.Elements))
362 Вызывает check(Parameters.PriorProbabilities.Num() == Parameters.Elements.Num())
363 Вызывает check(Private::CheckPriorProbabilitiesExclusive(Parameters.PriorProbabilities))
365 Объявляет — FOrExclusiveData ElementData;
366 Записывает в ElementData.Num значение Parameters.Elements.Num()
367 Записывает в ElementData.ElementsOffset значение SubElementObjects.Num()
368 Записывает в ElementData.PriorProbabilitiesOffset значение PriorProbabilities.Num()
370 Вызывает SubElementNames.Append(Parameters.ElementNames)
371 Вызывает SubElementObjects.Append(Parameters.Elements)
372 Вызывает PriorProbabilities.Append(Parameters.PriorProbabilities)
374 Объявляет — const int32 Index = Types.Add(EType::OrExclusive);
375 Вызывает Tags.Add(Tag)
376 Вызывает EncodedVectorSizes.Add(Private::GetTotalEncodedActionVectorSize(*this, Parameters.Elements) + Parameters.Elements.Num())
377 Вызывает ActionVectorSizes.Add(Private::GetMaxActionVectorSize(*this, Parameters.Elements) + Parameters.Elements.Num())
378 Вызывает ActionDistributionVectorSizes.Add(Private::GetTotalActionDistributionVectorSize(*this, Parameters.Elements) + Parameters.Elements.Num())
379 Вызывает ActionModifierVectorSizes.Add(1 + Parameters.Elements.Num() + Private::GetTotalActionModifierVectorSize(*this, Parameters.Elements))
380 Вызывает TypeDataIndices.Add(OrExclusiveData.Add(ElementData))
382 Возвращает { Index, Generation }
```

<a id="sym-253829"></a>

## UE::Learning::Action::FSchema::CreateOrInclusive

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 385 · function

```
FSchemaElement UE::Learning::Action::FSchema::CreateOrInclusive(const FSchemaOrInclusiveParameters Parameters,const FName Tag)
```

AST · строки 385–411

```
387 Вызывает check(Parameters.Elements.Num() == Parameters.ElementNames.Num())
388 Вызывает check(!Private::ContainsDuplicates(Parameters.ElementNames))
389 Вызывает check(Private::CheckAllValid(*this, Parameters.Elements))
390 Вызывает check(Parameters.PriorProbabilities.Num() == Parameters.Elements.Num())
391 Вызывает check(Private::CheckPriorProbabilitiesInclusive(Parameters.PriorProbabilities))
393 Объявляет — FOrInclusiveData ElementData;
394 Записывает в ElementData.Num значение Parameters.Elements.Num()
395 Записывает в ElementData.ElementsOffset значение SubElementObjects.Num()
396 Записывает в ElementData.PriorProbabilitiesOffset значение PriorProbabilities.Num()
398 Вызывает SubElementNames.Append(Parameters.ElementNames)
399 Вызывает SubElementObjects.Append(Parameters.Elements)
400 Вызывает PriorProbabilities.Append(Parameters.PriorProbabilities)
402 Объявляет — const int32 Index = Types.Add(EType::OrInclusive);
403 Вызывает Tags.Add(Tag)
404 Вызывает EncodedVectorSizes.Add(Private::GetTotalEncodedActionVectorSize(*this, Parameters.Elements) + Parameters.Elements.Num())
405 Вызывает ActionVectorSizes.Add(Private::GetTotalActionVectorSize(*this, Parameters.Elements) + Parameters.Elements.Num())
406 Вызывает ActionDistributionVectorSizes.Add(Private::GetTotalActionDistributionVectorSize(*this, Parameters.Elements) + Parameters.Elements.Num())
407 Вызывает ActionModifierVectorSizes.Add(1 + Parameters.Elements.Num() + Private::GetTotalActionModifierVectorSize(*this, Parameters.Elements))
408 Вызывает TypeDataIndices.Add(OrInclusiveData.Add(ElementData))
410 Возвращает { Index, Generation }
```

<a id="sym-253830"></a>

## UE::Learning::Action::FSchema::CreateArray

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 413 · function

```
FSchemaElement UE::Learning::Action::FSchema::CreateArray(const FSchemaArrayParameters Parameters,const FName Tag)
```

AST · строки 413–434

```
415 Вызывает check(IsValid(Parameters.Element))
416 Вызывает check(Parameters.Num >= 0)
418 Объявляет — FArrayData ElementData;
419 Записывает в ElementData.Num значение Parameters.Num
420 Записывает в ElementData.ElementIndex значение SubElementObjects.Num()
422 Вызывает SubElementNames.Add(NAME_None)
423 Вызывает SubElementObjects.Add(Parameters.Element)
425 Объявляет — const int32 Index = Types.Add(EType::Array);
426 Вызывает Tags.Add(Tag)
427 Вызывает EncodedVectorSizes.Add(GetEncodedVectorSize(Parameters.Element) * Parameters.Num)
428 Вызывает ActionVectorSizes.Add(GetActionVectorSize(Parameters.Element) * Parameters.Num)
429 Вызывает ActionDistributionVectorSizes.Add(GetActionDistributionVectorSize(Parameters.Element) * Parameters.Num)
430 Вызывает ActionModifierVectorSizes.Add(1 + GetActionModifierVectorSize(Parameters.Element) * Parameters.Num)
431 Вызывает TypeDataIndices.Add(ArrayData.Add(ElementData))
433 Возвращает { Index, Generation }
```

<a id="sym-253831"></a>

## UE::Learning::Action::FSchema::CreateEncoding

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 436 · function

```
FSchemaElement UE::Learning::Action::FSchema::CreateEncoding(const FSchemaEncodingParameters Parameters,const FName Tag)
```

AST · строки 436–458

```
438 Вызывает check(IsValid(Parameters.Element))
440 Объявляет — FEncodingData ElementData;
441 Записывает в ElementData.EncodingSize значение Parameters.EncodingSize
442 Записывает в ElementData.LayerNum значение Parameters.LayerNum
443 Записывает в ElementData.ActivationFunction значение Parameters.ActivationFunction
444 Записывает в ElementData.ElementIndex значение SubElementObjects.Num()
446 Вызывает SubElementNames.Add(NAME_None)
447 Вызывает SubElementObjects.Add(Parameters.Element)
449 Объявляет — const int32 Index = Types.Add(EType::Encoding);
450 Вызывает Tags.Add(Tag)
451 Вызывает EncodedVectorSizes.Add(ElementData.EncodingSize)
452 Вызывает ActionVectorSizes.Add(GetActionVectorSize(Parameters.Element))
453 Вызывает ActionDistributionVectorSizes.Add(GetActionDistributionVectorSize(Parameters.Element))
454 Вызывает ActionModifierVectorSizes.Add(1 + GetActionModifierVectorSize(Parameters.Element))
455 Вызывает TypeDataIndices.Add(EncodingData.Add(ElementData))
457 Возвращает { Index, Generation }
```

<a id="sym-253832"></a>

## UE::Learning::Action::FSchema::IsValid

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 460 · function

```
bool UE::Learning::Action::FSchema::IsValid(const FSchemaElement Element) const
```

AST · строки 460–463

```
462 Возвращает Element.Generation == Generation && Element.Index != INDEX_NONE
```

<a id="sym-253833"></a>

## UE::Learning::Action::FSchema::GetType

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 465 · function

```
EType UE::Learning::Action::FSchema::GetType(const FSchemaElement Element) const
```

AST · строки 465–469

```
467 Вызывает check(IsValid(Element))
468 Возвращает Types[Element.Index]
```

<a id="sym-253834"></a>

## UE::Learning::Action::FSchema::GetTag

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 471 · function

```
FName UE::Learning::Action::FSchema::GetTag(const FSchemaElement Element) const
```

AST · строки 471–475

```
473 Вызывает check(IsValid(Element))
474 Возвращает Tags[Element.Index]
```

<a id="sym-253835"></a>

## UE::Learning::Action::FSchema::GetEncodedVectorSize

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 477 · function

```
int32 UE::Learning::Action::FSchema::GetEncodedVectorSize(const FSchemaElement Element) const
```

AST · строки 477–481

```
479 Вызывает check(IsValid(Element))
480 Возвращает EncodedVectorSizes[Element.Index]
```

<a id="sym-253836"></a>

## UE::Learning::Action::FSchema::GetActionVectorSize

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 483 · function

```
int32 UE::Learning::Action::FSchema::GetActionVectorSize(const FSchemaElement Element) const
```

AST · строки 483–487

```
485 Вызывает check(IsValid(Element))
486 Возвращает ActionVectorSizes[Element.Index]
```

<a id="sym-253837"></a>

## UE::Learning::Action::FSchema::GetActionDistributionVectorSize

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 489 · function

```
int32 UE::Learning::Action::FSchema::GetActionDistributionVectorSize(const FSchemaElement Element) const
```

AST · строки 489–493

```
491 Вызывает check(IsValid(Element))
492 Возвращает ActionDistributionVectorSizes[Element.Index]
```

<a id="sym-253838"></a>

## UE::Learning::Action::FSchema::GetActionModifierVectorSize

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 495 · function

```
int32 UE::Learning::Action::FSchema::GetActionModifierVectorSize(const FSchemaElement Element) const
```

AST · строки 495–499

```
497 Вызывает check(IsValid(Element))
498 Возвращает ActionModifierVectorSizes[Element.Index]
```

<a id="sym-253839"></a>

## UE::Learning::Action::FSchema::GetContinuous

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 501 · function

```
FSchemaContinuousParameters UE::Learning::Action::FSchema::GetContinuous(const FSchemaElement Element) const
```

AST · строки 501–517

```
503 Вызывает check(IsValid(Element) && GetType(Element) == EType::Continuous)
504 Объявляет — const FContinuousData& ElementData = ContinuousData[TypeDataIndices[Element.Index]];
506 Объявляет — FSchemaContinuousParameters Parameters;
507 Записывает в Parameters.Num значение ElementData.Num
508 Записывает в Parameters.NormalizationOption значение ElementData.NormalizationOption
510 Если (Parameters.NormalizationOption == ENormalization::Manual)
512   Записывает в Parameters.Scales значение TArrayView<const float>(NormalizationScales.GetData() + ElementData.NormalizationIndexOffset, ElementData.Num)
513   Записывает в Parameters.Offsets значение TArrayView<const float>(NormalizationOffsets.GetData() + ElementData.NormalizationIndexOffset, ElementData.Num)
516 Возвращает Parameters
```

<a id="sym-253840"></a>

## UE::Learning::Action::FSchema::GetDiscreteExclusive

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 519 · function

```
FSchemaDiscreteExclusiveParameters UE::Learning::Action::FSchema::GetDiscreteExclusive(const FSchemaElement Element) const
```

AST · строки 519–528

```
521 Вызывает check(IsValid(Element) && GetType(Element) == EType::DiscreteExclusive)
522 Объявляет — const FDiscreteExclusiveData& ElementData = DiscreteExclusiveData[TypeDataIndices[Element.Index]];
524 Объявляет — FSchemaDiscreteExclusiveParameters Parameters;
525 Записывает в Parameters.Num значение ElementData.Num
526 Записывает в Parameters.PriorProbabilities значение TArrayView<const float>(PriorProbabilities.GetData() + ElementData.PriorProbabilitiesOffset, ElementData.Num)
527 Возвращает Parameters
```

<a id="sym-253841"></a>

## UE::Learning::Action::FSchema::GetDiscreteInclusive

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 530 · function

```
FSchemaDiscreteInclusiveParameters UE::Learning::Action::FSchema::GetDiscreteInclusive(const FSchemaElement Element) const
```

AST · строки 530–539

```
532 Вызывает check(IsValid(Element) && GetType(Element) == EType::DiscreteInclusive)
533 Объявляет — const FDiscreteInclusiveData& ElementData = DiscreteInclusiveData[TypeDataIndices[Element.Index]];
535 Объявляет — FSchemaDiscreteInclusiveParameters Parameters;
536 Записывает в Parameters.Num значение ElementData.Num
537 Записывает в Parameters.PriorProbabilities значение TArrayView<const float>(PriorProbabilities.GetData() + ElementData.PriorProbabilitiesOffset, ElementData.Num)
538 Возвращает Parameters
```

<a id="sym-253842"></a>

## UE::Learning::Action::FSchema::GetNamedDiscreteExclusive

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 541 · function

```
FSchemaNamedDiscreteExclusiveParameters UE::Learning::Action::FSchema::GetNamedDiscreteExclusive(const FSchemaElement Element) const
```

AST · строки 541–550

```
543 Вызывает check(IsValid(Element) && GetType(Element) == EType::NamedDiscreteExclusive)
544 Объявляет — const FNamedDiscreteExclusiveData& ElementData = NamedDiscreteExclusiveData[TypeDataIndices[Element.Index]];
546 Объявляет — FSchemaNamedDiscreteExclusiveParameters Parameters;
547 Записывает в Parameters.ElementNames значение TArrayView<const FName>(SubElementNames.GetData() + ElementData.ElementsOffset, ElementData.Num)
548 Записывает в Parameters.PriorProbabilities значение TArrayView<const float>(PriorProbabilities.GetData() + ElementData.PriorProbabilitiesOffset, ElementData.Num)
549 Возвращает Parameters
```

<a id="sym-253843"></a>

## UE::Learning::Action::FSchema::GetNamedDiscreteInclusive

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 552 · function

```
FSchemaNamedDiscreteInclusiveParameters UE::Learning::Action::FSchema::GetNamedDiscreteInclusive(const FSchemaElement Element) const
```

AST · строки 552–561

```
554 Вызывает check(IsValid(Element) && GetType(Element) == EType::NamedDiscreteInclusive)
555 Объявляет — const FNamedDiscreteInclusiveData& ElementData = NamedDiscreteInclusiveData[TypeDataIndices[Element.Index]];
557 Объявляет — FSchemaNamedDiscreteInclusiveParameters Parameters;
558 Записывает в Parameters.ElementNames значение TArrayView<const FName>(SubElementNames.GetData() + ElementData.ElementsOffset, ElementData.Num)
559 Записывает в Parameters.PriorProbabilities значение TArrayView<const float>(PriorProbabilities.GetData() + ElementData.PriorProbabilitiesOffset, ElementData.Num)
560 Возвращает Parameters
```

<a id="sym-253844"></a>

## UE::Learning::Action::FSchema::GetAnd

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 563 · function

```
FSchemaAndParameters UE::Learning::Action::FSchema::GetAnd(const FSchemaElement Element) const
```

AST · строки 563–572

```
565 Вызывает check(IsValid(Element) && GetType(Element) == EType::And)
566 Объявляет — const FAndData& ElementData = AndData[TypeDataIndices[Element.Index]];
568 Объявляет — FSchemaAndParameters Parameters;
569 Записывает в Parameters.ElementNames значение TArrayView<const FName>(SubElementNames.GetData() + ElementData.ElementsOffset, ElementData.Num)
570 Записывает в Parameters.Elements значение TArrayView<const FSchemaElement>(SubElementObjects.GetData() + ElementData.ElementsOffset, ElementData.Num)
571 Возвращает Parameters
```

<a id="sym-253845"></a>

## UE::Learning::Action::FSchema::GetOrExclusive

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 574 · function

```
FSchemaOrExclusiveParameters UE::Learning::Action::FSchema::GetOrExclusive(const FSchemaElement Element) const
```

AST · строки 574–584

```
576 Вызывает check(IsValid(Element) && GetType(Element) == EType::OrExclusive)
577 Объявляет — const FOrExclusiveData& ElementData = OrExclusiveData[TypeDataIndices[Element.Index]];
579 Объявляет — FSchemaOrExclusiveParameters Parameters;
580 Записывает в Parameters.ElementNames значение TArrayView<const FName>(SubElementNames.GetData() + ElementData.ElementsOffset, ElementData.Num)
581 Записывает в Parameters.Elements значение TArrayView<const FSchemaElement>(SubElementObjects.GetData() + ElementData.ElementsOffset, ElementData.Num)
582 Записывает в Parameters.PriorProbabilities значение TArrayView<const float>(PriorProbabilities.GetData() + ElementData.PriorProbabilitiesOffset, ElementData.Num)
583 Возвращает Parameters
```

<a id="sym-253846"></a>

## UE::Learning::Action::FSchema::GetOrInclusive

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 586 · function

```
FSchemaOrInclusiveParameters UE::Learning::Action::FSchema::GetOrInclusive(const FSchemaElement Element) const
```

AST · строки 586–596

```
588 Вызывает check(IsValid(Element) && GetType(Element) == EType::OrInclusive)
589 Объявляет — const FOrInclusiveData& ElementData = OrInclusiveData[TypeDataIndices[Element.Index]];
591 Объявляет — FSchemaOrInclusiveParameters Parameters;
592 Записывает в Parameters.ElementNames значение TArrayView<const FName>(SubElementNames.GetData() + ElementData.ElementsOffset, ElementData.Num)
593 Записывает в Parameters.Elements значение TArrayView<const FSchemaElement>(SubElementObjects.GetData() + ElementData.ElementsOffset, ElementData.Num)
594 Записывает в Parameters.PriorProbabilities значение TArrayView<const float>(PriorProbabilities.GetData() + ElementData.PriorProbabilitiesOffset, ElementData.Num)
595 Возвращает Parameters
```

<a id="sym-253847"></a>

## UE::Learning::Action::FSchema::GetArray

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 598 · function

```
FSchemaArrayParameters UE::Learning::Action::FSchema::GetArray(const FSchemaElement Element) const
```

AST · строки 598–607

```
600 Вызывает check(IsValid(Element) && GetType(Element) == EType::Array)
601 Объявляет — const FArrayData& ElementData = ArrayData[TypeDataIndices[Element.Index]];
603 Объявляет — FSchemaArrayParameters Parameters;
604 Записывает в Parameters.Num значение ElementData.Num
605 Записывает в Parameters.Element значение SubElementObjects[ElementData.ElementIndex]
606 Возвращает Parameters
```

<a id="sym-253848"></a>

## UE::Learning::Action::FSchema::GetEncoding

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 609 · function

```
FSchemaEncodingParameters UE::Learning::Action::FSchema::GetEncoding(const FSchemaElement Element) const
```

AST · строки 609–620

```
611 Вызывает check(IsValid(Element) && GetType(Element) == EType::Encoding)
612 Объявляет — const FEncodingData& ElementData = EncodingData[TypeDataIndices[Element.Index]];
614 Объявляет — FSchemaEncodingParameters Parameters;
615 Записывает в Parameters.Element значение SubElementObjects[ElementData.ElementIndex]
616 Записывает в Parameters.EncodingSize значение ElementData.EncodingSize
617 Записывает в Parameters.LayerNum значение ElementData.LayerNum
618 Записывает в Parameters.ActivationFunction значение ElementData.ActivationFunction
619 Возвращает Parameters
```

<a id="sym-253849"></a>

## UE::Learning::Action::FSchema::SetGeneration

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 622 · function

```
void UE::Learning::Action::FSchema::SetGeneration(const uint32 InGeneration)
```

Выполняет присваивание Generation из InGeneration. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 622–625

```
624 Записывает в Generation значение InGeneration
```

<a id="sym-253850"></a>

## UE::Learning::Action::FSchema::GetGeneration

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 627 · function

```
uint32 UE::Learning::Action::FSchema::GetGeneration() const
```

AST · строки 627–630

```
629 Возвращает Generation
```

<a id="sym-253851"></a>

## UE::Learning::Action::FSchema::Empty

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 632 · function

```
void UE::Learning::Action::FSchema::Empty()
```

AST · строки 632–660

```
634 Вызывает Types.Empty()
635 Вызывает Tags.Empty()
636 Вызывает EncodedVectorSizes.Empty()
637 Вызывает ActionVectorSizes.Empty()
638 Вызывает ActionDistributionVectorSizes.Empty()
639 Вызывает ActionModifierVectorSizes.Empty()
640 Вызывает TypeDataIndices.Empty()
642 Вызывает ContinuousData.Empty()
643 Вызывает DiscreteExclusiveData.Empty()
644 Вызывает DiscreteInclusiveData.Empty()
645 Вызывает NamedDiscreteExclusiveData.Empty()
646 Вызывает NamedDiscreteInclusiveData.Empty()
647 Вызывает AndData.Empty()
648 Вызывает OrExclusiveData.Empty()
649 Вызывает OrInclusiveData.Empty()
650 Вызывает ArrayData.Empty()
651 Вызывает EncodingData.Empty()
653 Вызывает SubElementNames.Empty()
654 Вызывает SubElementObjects.Empty()
655 Вызывает PriorProbabilities.Empty()
656 Вызывает NormalizationScales.Empty()
657 Вызывает NormalizationOffsets.Empty()
659 Операция — Generation++
```

<a id="sym-253852"></a>

## UE::Learning::Action::FSchema::IsEmpty

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 662 · function

```
bool UE::Learning::Action::FSchema::IsEmpty() const
```

Возвращает результат Types.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 662–665

```
664 Возвращает Types.IsEmpty()
```

<a id="sym-253853"></a>

## UE::Learning::Action::FSchema::Reset

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 667 · function

```
void UE::Learning::Action::FSchema::Reset()
```

AST · строки 667–695

```
669 Вызывает Types.Reset()
670 Вызывает Tags.Reset()
671 Вызывает EncodedVectorSizes.Reset()
672 Вызывает ActionVectorSizes.Reset()
673 Вызывает ActionDistributionVectorSizes.Reset()
674 Вызывает ActionModifierVectorSizes.Reset()
675 Вызывает TypeDataIndices.Reset()
677 Вызывает ContinuousData.Reset()
678 Вызывает DiscreteExclusiveData.Reset()
679 Вызывает DiscreteInclusiveData.Reset()
680 Вызывает NamedDiscreteExclusiveData.Reset()
681 Вызывает NamedDiscreteInclusiveData.Reset()
682 Вызывает AndData.Reset()
683 Вызывает OrExclusiveData.Reset()
684 Вызывает OrInclusiveData.Reset()
685 Вызывает ArrayData.Reset()
686 Вызывает EncodingData.Reset()
688 Вызывает SubElementNames.Reset()
689 Вызывает SubElementObjects.Reset()
690 Вызывает PriorProbabilities.Reset()
691 Вызывает NormalizationScales.Reset()
692 Вызывает NormalizationOffsets.Reset()
694 Операция — Generation++
```

<a id="sym-253854"></a>

## UE::Learning::Action::FSchema::Serialize

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 697 · function

```
bool UE::Learning::Action::FSchema::Serialize(FArchive & Ar)
```

AST · строки 697–783

```
699 Объявляет — static constexpr int32 Magic = 0x25344a5c;
700 Объявляет — static constexpr int32 Version = 1;
702 Объявляет — bool bSerializeDeprecatedContinuousData = false;
704 Если (Ar.IsLoading())
706   Объявляет — int64 Offset = Ar.Tell();
707   Объявляет — int32 LoadMagic = 0;
708   Объявляет — int32 LoadVersion = 0;
709   Операция — Ar << LoadMagic
710   Если (!ensure(LoadMagic == Magic))
710     Вызывает Ar.Seek(Offset)
710     Вызывает Empty()
710     Возвращает false
711   Операция — Ar << LoadVersion
713   Если (LoadVersion == 0)
713     Записывает в bSerializeDeprecatedContinuousData значение true
714   Иначе
714     Если (!ensure(LoadVersion == Version))
714       Вызывает Ar.Seek(Offset)
714       Вызывает Empty()
714       Возвращает false
716 Иначе
718   Объявляет — int32 SaveMagic = Magic;
719   Объявляет — int32 SaveVersion = Version;
720   Операция — Ar << SaveMagic
721   Операция — Ar << SaveVersion
724 Операция — Ar << Generation
726 Операция — Ar << Types
727 Операция — Ar << Tags
728 Операция — Ar << EncodedVectorSizes
729 Операция — Ar << ActionVectorSizes
730 Операция — Ar << ActionDistributionVectorSizes
731 Операция — Ar << ActionModifierVectorSizes
732 Операция — Ar << TypeDataIndices
734 Если (bSerializeDeprecatedContinuousData)
736   Объявляет — TArray<Private::FContinuousDataDeprecated> DeprecatedContinuousData;
737   Вызывает Private::ArraySerializeRaw(Ar, DeprecatedContinuousData)
739   Перебор — for (const Private::FContinuousDataDeprecated& DeprecatedData : DeprecatedContinuousData)
741     Объявляет — FContinuousData CurrentData;
743     Записывает в CurrentData.Num значение DeprecatedData.Num
744     Записывает в CurrentData.NormalizationOption значение ENormalization::Manual
745     Записывает в CurrentData.NormalizationIndexOffset значение NormalizationScales.Num()
747     Цикл — for (int32 i = 0; i < DeprecatedData.Num; ++i)
749       Вызывает NormalizationScales.Add(DeprecatedData.Scale)
750       Вызывает NormalizationOffsets.Add(0.0f)
753     Вызывает ContinuousData.Add(CurrentData)
756 Иначе
758   Вызывает Private::ArraySerializeRaw(Ar, ContinuousData)
761 Вызывает Private::ArraySerializeRaw(Ar, DiscreteExclusiveData)
762 Вызывает Private::ArraySerializeRaw(Ar, DiscreteInclusiveData)
763 Вызывает Private::ArraySerializeRaw(Ar, NamedDiscreteExclusiveData)
764 Вызывает Private::ArraySerializeRaw(Ar, NamedDiscreteInclusiveData)
765 Вызывает Private::ArraySerializeRaw(Ar, AndData)
766 Вызывает Private::ArraySerializeRaw(Ar, OrExclusiveData)
767 Вызывает Private::ArraySerializeRaw(Ar, OrInclusiveData)
768 Вызывает Private::ArraySerializeRaw(Ar, ArrayData)
769 Вызывает Private::ArraySerializeRaw(Ar, EncodingData)
771 Операция — Ar << SubElementNames
772 Операция — Ar << SubElementObjects
774 Операция — Ar << PriorProbabilities
776 Если (!bSerializeDeprecatedContinuousData)
778   Вызывает Private::ArraySerializeRaw(Ar, NormalizationScales)
779   Вызывает Private::ArraySerializeRaw(Ar, NormalizationOffsets)
782 Возвращает true
```

<a id="sym-253855"></a>

## UE::Learning::Action::FObject::CreateNull

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 785 · function

```
FObjectElement UE::Learning::Action::FObject::CreateNull(const FName Tag)
```

AST · строки 785–800

```
787 Объявляет — const int32 Index = Types.Add(EType::Null);
788 Вызывает Tags.Add(Tag)
790 Вызывает ContinuousDataOffsets.Add(ContinuousValues.Num())
791 Вызывает ContinuousDataNums.Add(0)
793 Вызывает DiscreteDataOffsets.Add(DiscreteValues.Num())
794 Вызывает DiscreteDataNums.Add(0)
796 Вызывает ElementDataOffsets.Add(SubElementObjects.Num())
797 Вызывает ElementDataNums.Add(0)
799 Возвращает { Index, Generation }
```

<a id="sym-253856"></a>

## UE::Learning::Action::FObject::CreateContinuous

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 802 · function

```
FObjectElement UE::Learning::Action::FObject::CreateContinuous(const FObjectContinuousParameters Parameters,const FName Tag)
```

AST · строки 802–819

```
804 Объявляет — const int32 Index = Types.Add(EType::Continuous);
805 Вызывает Tags.Add(Tag)
807 Вызывает ContinuousDataOffsets.Add(ContinuousValues.Num())
808 Вызывает ContinuousDataNums.Add(Parameters.Values.Num())
810 Вызывает DiscreteDataOffsets.Add(DiscreteValues.Num())
811 Вызывает DiscreteDataNums.Add(0)
813 Вызывает ElementDataOffsets.Add(SubElementObjects.Num())
814 Вызывает ElementDataNums.Add(0)
816 Вызывает ContinuousValues.Append(Parameters.Values)
818 Возвращает { Index, Generation }
```

<a id="sym-253857"></a>

## UE::Learning::Action::FObject::CreateDiscreteExclusive

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 821 · function

```
FObjectElement UE::Learning::Action::FObject::CreateDiscreteExclusive(const FObjectDiscreteExclusiveParameters Parameters,const FName Tag)
```

AST · строки 821–838

```
823 Объявляет — const int32 Index = Types.Add(EType::DiscreteExclusive);
824 Вызывает Tags.Add(Tag)
826 Вызывает ContinuousDataOffsets.Add(ContinuousValues.Num())
827 Вызывает ContinuousDataNums.Add(0)
829 Вызывает DiscreteDataOffsets.Add(DiscreteValues.Num())
830 Вызывает DiscreteDataNums.Add(1)
832 Вызывает ElementDataOffsets.Add(SubElementObjects.Num())
833 Вызывает ElementDataNums.Add(0)
835 Вызывает DiscreteValues.Add(Parameters.DiscreteIndex)
837 Возвращает { Index, Generation }
```

<a id="sym-253858"></a>

## UE::Learning::Action::FObject::CreateDiscreteInclusive

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 840 · function

```
FObjectElement UE::Learning::Action::FObject::CreateDiscreteInclusive(const FObjectDiscreteInclusiveParameters Parameters,const FName Tag)
```

AST · строки 840–857

```
842 Объявляет — const int32 Index = Types.Add(EType::DiscreteInclusive);
843 Вызывает Tags.Add(Tag)
845 Вызывает ContinuousDataOffsets.Add(ContinuousValues.Num())
846 Вызывает ContinuousDataNums.Add(0)
848 Вызывает DiscreteDataOffsets.Add(DiscreteValues.Num())
849 Вызывает DiscreteDataNums.Add(Parameters.DiscreteIndices.Num())
851 Вызывает ElementDataOffsets.Add(SubElementObjects.Num())
852 Вызывает ElementDataNums.Add(0)
854 Вызывает DiscreteValues.Append(Parameters.DiscreteIndices)
856 Возвращает { Index, Generation }
```

<a id="sym-253859"></a>

## UE::Learning::Action::FObject::CreateNamedDiscreteExclusive

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 859 · function

```
FObjectElement UE::Learning::Action::FObject::CreateNamedDiscreteExclusive(const FObjectNamedDiscreteExclusiveParameters Parameters,const FName Tag)
```

AST · строки 859–877

```
861 Объявляет — const int32 Index = Types.Add(EType::NamedDiscreteExclusive);
862 Вызывает Tags.Add(Tag)
864 Вызывает ContinuousDataOffsets.Add(ContinuousValues.Num())
865 Вызывает ContinuousDataNums.Add(0)
867 Вызывает DiscreteDataOffsets.Add(DiscreteValues.Num())
868 Вызывает DiscreteDataNums.Add(0)
870 Вызывает ElementDataOffsets.Add(SubElementObjects.Num())
871 Вызывает ElementDataNums.Add(1)
873 Вызывает SubElementObjects.Add(FObjectElement())
874 Вызывает SubElementNames.Add(Parameters.ElementName)
876 Возвращает { Index, Generation }
```

<a id="sym-253860"></a>

## UE::Learning::Action::FObject::CreateNamedDiscreteInclusive

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 879 · function

```
FObjectElement UE::Learning::Action::FObject::CreateNamedDiscreteInclusive(const FObjectNamedDiscreteInclusiveParameters Parameters,const FName Tag)
```

AST · строки 879–897

```
881 Объявляет — const int32 Index = Types.Add(EType::NamedDiscreteInclusive);
882 Вызывает Tags.Add(Tag)
884 Вызывает ContinuousDataOffsets.Add(ContinuousValues.Num())
885 Вызывает ContinuousDataNums.Add(0)
887 Вызывает DiscreteDataOffsets.Add(DiscreteValues.Num())
888 Вызывает DiscreteDataNums.Add(0)
890 Вызывает ElementDataOffsets.Add(SubElementObjects.Num())
891 Вызывает ElementDataNums.Add(Parameters.ElementNames.Num())
893 Цикл — for (int32 Idx = 0; Idx < Parameters.ElementNames.Num(); Idx++)
893   Вызывает SubElementObjects.Add(FObjectElement())
894 Вызывает SubElementNames.Append(Parameters.ElementNames)
896 Возвращает { Index, Generation }
```

<a id="sym-253861"></a>

## UE::Learning::Action::FObject::CreateAnd

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 899 · function

```
FObjectElement UE::Learning::Action::FObject::CreateAnd(const FObjectAndParameters Parameters,const FName Tag)
```

AST · строки 899–921

```
901 Вызывает check(Parameters.Elements.Num() == Parameters.ElementNames.Num())
902 Вызывает check(!Private::ContainsDuplicates(Parameters.ElementNames))
903 Вызывает check(Private::CheckAllValid(*this, Parameters.Elements))
905 Объявляет — const int32 Index = Types.Add(EType::And);
906 Вызывает Tags.Add(Tag)
908 Вызывает ContinuousDataOffsets.Add(ContinuousValues.Num())
909 Вызывает ContinuousDataNums.Add(0)
911 Вызывает DiscreteDataOffsets.Add(DiscreteValues.Num())
912 Вызывает DiscreteDataNums.Add(0)
914 Вызывает ElementDataOffsets.Add(SubElementObjects.Num())
915 Вызывает ElementDataNums.Add(Parameters.Elements.Num())
917 Вызывает SubElementObjects.Append(Parameters.Elements)
918 Вызывает SubElementNames.Append(Parameters.ElementNames)
920 Возвращает { Index, Generation }
```

<a id="sym-253862"></a>

## UE::Learning::Action::FObject::CreateOrExclusive

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 923 · function

```
FObjectElement UE::Learning::Action::FObject::CreateOrExclusive(const FObjectOrExclusiveParameters Parameters,const FName Tag)
```

AST · строки 923–943

```
925 Вызывает check(IsValid(Parameters.Element))
927 Объявляет — const int32 Index = Types.Add(EType::OrExclusive);
928 Вызывает Tags.Add(Tag)
930 Вызывает ContinuousDataOffsets.Add(ContinuousValues.Num())
931 Вызывает ContinuousDataNums.Add(0)
933 Вызывает DiscreteDataOffsets.Add(DiscreteValues.Num())
934 Вызывает DiscreteDataNums.Add(0)
936 Вызывает ElementDataOffsets.Add(SubElementObjects.Num())
937 Вызывает ElementDataNums.Add(1)
939 Вызывает SubElementObjects.Add(Parameters.Element)
940 Вызывает SubElementNames.Add(Parameters.ElementName)
942 Возвращает { Index, Generation }
```

<a id="sym-253863"></a>

## UE::Learning::Action::FObject::CreateOrInclusive

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 945 · function

```
FObjectElement UE::Learning::Action::FObject::CreateOrInclusive(const FObjectOrInclusiveParameters Parameters,const FName Tag)
```

AST · строки 945–967

```
947 Вызывает check(Parameters.Elements.Num() == Parameters.ElementNames.Num())
948 Вызывает check(!Private::ContainsDuplicates(Parameters.ElementNames))
949 Вызывает check(Private::CheckAllValid(*this, Parameters.Elements))
951 Объявляет — const int32 Index = Types.Add(EType::OrInclusive);
952 Вызывает Tags.Add(Tag)
954 Вызывает ContinuousDataOffsets.Add(ContinuousValues.Num())
955 Вызывает ContinuousDataNums.Add(0)
957 Вызывает DiscreteDataOffsets.Add(DiscreteValues.Num())
958 Вызывает DiscreteDataNums.Add(0)
960 Вызывает ElementDataOffsets.Add(SubElementObjects.Num())
961 Вызывает ElementDataNums.Add(Parameters.Elements.Num())
963 Вызывает SubElementObjects.Append(Parameters.Elements)
964 Вызывает SubElementNames.Append(Parameters.ElementNames)
966 Возвращает { Index, Generation }
```

<a id="sym-253864"></a>

## UE::Learning::Action::FObject::CreateArray

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 969 · function

```
FObjectElement UE::Learning::Action::FObject::CreateArray(const FObjectArrayParameters Parameters,const FName Tag)
```

AST · строки 969–992

```
971 Вызывает check(Private::CheckAllValid(*this, Parameters.Elements))
973 Объявляет — const int32 Index = Types.Add(EType::Array);
974 Вызывает Tags.Add(Tag)
976 Вызывает ContinuousDataOffsets.Add(ContinuousValues.Num())
977 Вызывает ContinuousDataNums.Add(0)
979 Вызывает DiscreteDataOffsets.Add(DiscreteValues.Num())
980 Вызывает DiscreteDataNums.Add(0)
982 Вызывает ElementDataOffsets.Add(SubElementObjects.Num())
983 Вызывает ElementDataNums.Add(Parameters.Elements.Num())
985 Цикл — for (int32 ElementIdx = 0; ElementIdx < Parameters.Elements.Num(); ElementIdx++)
987   Вызывает SubElementNames.Add(NAME_None)
989 Вызывает SubElementObjects.Append(Parameters.Elements)
991 Возвращает { Index, Generation }
```

<a id="sym-253865"></a>

## UE::Learning::Action::FObject::CreateEncoding

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 994 · function

```
FObjectElement UE::Learning::Action::FObject::CreateEncoding(const FObjectEncodingParameters Parameters,const FName Tag)
```

AST · строки 994–1014

```
996 Вызывает check(IsValid(Parameters.Element))
998 Объявляет — const int32 Index = Types.Add(EType::Encoding);
999 Вызывает Tags.Add(Tag)
1001 Вызывает ContinuousDataOffsets.Add(ContinuousValues.Num())
1002 Вызывает ContinuousDataNums.Add(0)
1004 Вызывает DiscreteDataOffsets.Add(DiscreteValues.Num())
1005 Вызывает DiscreteDataNums.Add(0)
1007 Вызывает ElementDataOffsets.Add(SubElementObjects.Num())
1008 Вызывает ElementDataNums.Add(1)
1010 Вызывает SubElementNames.Add(NAME_None)
1011 Вызывает SubElementObjects.Add(Parameters.Element)
1013 Возвращает { Index, Generation }
```

<a id="sym-253866"></a>

## UE::Learning::Action::FObject::IsValid

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 1016 · function

```
bool UE::Learning::Action::FObject::IsValid(const FObjectElement Element) const
```

AST · строки 1016–1019

```
1018 Возвращает Element.Generation == Generation && Element.Index != INDEX_NONE
```

<a id="sym-253867"></a>

## UE::Learning::Action::FObject::GetType

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 1021 · function

```
EType UE::Learning::Action::FObject::GetType(const FObjectElement Element) const
```

AST · строки 1021–1025

```
1023 Вызывает check(IsValid(Element))
1024 Возвращает Types[Element.Index]
```

<a id="sym-253868"></a>

## UE::Learning::Action::FObject::GetTag

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 1027 · function

```
FName UE::Learning::Action::FObject::GetTag(const FObjectElement Element) const
```

AST · строки 1027–1031

```
1029 Вызывает check(IsValid(Element))
1030 Возвращает Tags[Element.Index]
```

<a id="sym-253869"></a>

## UE::Learning::Action::FObject::GetContinuous

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 1033 · function

```
FObjectContinuousParameters UE::Learning::Action::FObject::GetContinuous(const FObjectElement Element) const
```

AST · строки 1033–1040

```
1035 Вызывает check(IsValid(Element) && GetType(Element) == EType::Continuous)
1037 Объявляет — FObjectContinuousParameters Parameters;
1038 Записывает в Parameters.Values значение TArrayView<const float>(ContinuousValues.GetData() + ContinuousDataOffsets[Element.Index], ContinuousDataNums[Element.Index])
1039 Возвращает Parameters
```

<a id="sym-253870"></a>

## UE::Learning::Action::FObject::GetDiscreteExclusive

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 1042 · function

```
FObjectDiscreteExclusiveParameters UE::Learning::Action::FObject::GetDiscreteExclusive(const FObjectElement Element) const
```

AST · строки 1042–1049

```
1044 Вызывает check(IsValid(Element) && GetType(Element) == EType::DiscreteExclusive)
1046 Объявляет — FObjectDiscreteExclusiveParameters Parameters;
1047 Записывает в Parameters.DiscreteIndex значение DiscreteValues[DiscreteDataOffsets[Element.Index]]
1048 Возвращает Parameters
```

<a id="sym-253871"></a>

## UE::Learning::Action::FObject::GetDiscreteInclusive

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 1051 · function

```
FObjectDiscreteInclusiveParameters UE::Learning::Action::FObject::GetDiscreteInclusive(const FObjectElement Element) const
```

AST · строки 1051–1058

```
1053 Вызывает check(IsValid(Element) && GetType(Element) == EType::DiscreteInclusive)
1055 Объявляет — FObjectDiscreteInclusiveParameters Parameters;
1056 Записывает в Parameters.DiscreteIndices значение TArrayView<const int32>(DiscreteValues.GetData() + DiscreteDataOffsets[Element.Index], DiscreteDataNums[Element.Index])
1057 Возвращает Parameters
```

<a id="sym-253872"></a>

## UE::Learning::Action::FObject::GetNamedDiscreteExclusive

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 1060 · function

```
FObjectNamedDiscreteExclusiveParameters UE::Learning::Action::FObject::GetNamedDiscreteExclusive(const FObjectElement Element) const
```

AST · строки 1060–1067

```
1062 Вызывает check(IsValid(Element) && GetType(Element) == EType::NamedDiscreteExclusive)
1064 Объявляет — FObjectNamedDiscreteExclusiveParameters Parameters;
1065 Записывает в Parameters.ElementName значение SubElementNames[ElementDataOffsets[Element.Index]]
1066 Возвращает Parameters
```

<a id="sym-253873"></a>

## UE::Learning::Action::FObject::GetNamedDiscreteInclusive

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 1069 · function

```
FObjectNamedDiscreteInclusiveParameters UE::Learning::Action::FObject::GetNamedDiscreteInclusive(const FObjectElement Element) const
```

AST · строки 1069–1076

```
1071 Вызывает check(IsValid(Element) && GetType(Element) == EType::NamedDiscreteInclusive)
1073 Объявляет — FObjectNamedDiscreteInclusiveParameters Parameters;
1074 Записывает в Parameters.ElementNames значение TArrayView<const FName>(SubElementNames.GetData() + ElementDataOffsets[Element.Index], ElementDataNums[Element.Index])
1075 Возвращает Parameters
```

<a id="sym-253874"></a>

## UE::Learning::Action::FObject::GetAnd

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 1078 · function

```
FObjectAndParameters UE::Learning::Action::FObject::GetAnd(const FObjectElement Element) const
```

AST · строки 1078–1086

```
1080 Вызывает check(IsValid(Element) && GetType(Element) == EType::And)
1082 Объявляет — FObjectAndParameters Parameters;
1083 Записывает в Parameters.ElementNames значение TArrayView<const FName>(SubElementNames.GetData() + ElementDataOffsets[Element.Index], ElementDataNums[Element.Index])
1084 Записывает в Parameters.Elements значение TArrayView<const FObjectElement>(SubElementObjects.GetData() + ElementDataOffsets[Element.Index], ElementDataNums[Element.Index])
1085 Возвращает Parameters
```

<a id="sym-253875"></a>

## UE::Learning::Action::FObject::GetOrExclusive

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 1088 · function

```
FObjectOrExclusiveParameters UE::Learning::Action::FObject::GetOrExclusive(const FObjectElement Element) const
```

AST · строки 1088–1096

```
1090 Вызывает check(IsValid(Element) && GetType(Element) == EType::OrExclusive)
1092 Объявляет — FObjectOrExclusiveParameters Parameters;
1093 Записывает в Parameters.ElementName значение SubElementNames[ElementDataOffsets[Element.Index]]
1094 Записывает в Parameters.Element значение SubElementObjects[ElementDataOffsets[Element.Index]]
1095 Возвращает Parameters
```

<a id="sym-253876"></a>

## UE::Learning::Action::FObject::GetOrInclusive

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 1098 · function

```
FObjectOrInclusiveParameters UE::Learning::Action::FObject::GetOrInclusive(const FObjectElement Element) const
```

AST · строки 1098–1106

```
1100 Вызывает check(IsValid(Element) && GetType(Element) == EType::OrInclusive)
1102 Объявляет — FObjectOrInclusiveParameters Parameters;
1103 Записывает в Parameters.ElementNames значение TArrayView<const FName>(SubElementNames.GetData() + ElementDataOffsets[Element.Index], ElementDataNums[Element.Index])
1104 Записывает в Parameters.Elements значение TArrayView<const FObjectElement>(SubElementObjects.GetData() + ElementDataOffsets[Element.Index], ElementDataNums[Element.Index])
1105 Возвращает Parameters
```

<a id="sym-253877"></a>

## UE::Learning::Action::FObject::GetArray

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 1108 · function

```
FObjectArrayParameters UE::Learning::Action::FObject::GetArray(const FObjectElement Element) const
```

AST · строки 1108–1115

```
1110 Вызывает check(IsValid(Element) && GetType(Element) == EType::Array)
1112 Объявляет — FObjectArrayParameters Parameters;
1113 Записывает в Parameters.Elements значение TArrayView<const FObjectElement>(SubElementObjects.GetData() + ElementDataOffsets[Element.Index], ElementDataNums[Element.Index])
1114 Возвращает Parameters
```

<a id="sym-253878"></a>

## UE::Learning::Action::FObject::GetEncoding

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 1117 · function

```
FObjectEncodingParameters UE::Learning::Action::FObject::GetEncoding(const FObjectElement Element) const
```

AST · строки 1117–1124

```
1119 Вызывает check(IsValid(Element) && GetType(Element) == EType::Encoding)
1121 Объявляет — FObjectEncodingParameters Parameters;
1122 Записывает в Parameters.Element значение SubElementObjects[ElementDataOffsets[Element.Index]]
1123 Возвращает Parameters
```

<a id="sym-253879"></a>

## UE::Learning::Action::FObject::SetGeneration

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 1126 · function

```
void UE::Learning::Action::FObject::SetGeneration(const uint32 InGeneration)
```

Выполняет присваивание Generation из InGeneration. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1126–1129

```
1128 Записывает в Generation значение InGeneration
```

<a id="sym-253880"></a>

## UE::Learning::Action::FObject::GetGeneration

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 1131 · function

```
uint32 UE::Learning::Action::FObject::GetGeneration() const
```

AST · строки 1131–1134

```
1133 Возвращает Generation
```

<a id="sym-253881"></a>

## UE::Learning::Action::FObject::Empty

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 1136 · function

```
void UE::Learning::Action::FObject::Empty()
```

AST · строки 1136–1153

```
1138 Вызывает Types.Empty()
1139 Вызывает Tags.Empty()
1140 Вызывает ContinuousDataOffsets.Empty()
1141 Вызывает ContinuousDataNums.Empty()
1142 Вызывает DiscreteDataOffsets.Empty()
1143 Вызывает DiscreteDataNums.Empty()
1144 Вызывает ElementDataOffsets.Empty()
1145 Вызывает ElementDataNums.Empty()
1147 Вызывает ContinuousValues.Empty()
1148 Вызывает DiscreteValues.Empty()
1149 Вызывает SubElementObjects.Empty()
1150 Вызывает SubElementNames.Empty()
1152 Операция — Generation++
```

<a id="sym-253882"></a>

## UE::Learning::Action::FObject::IsEmpty

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 1155 · function

```
bool UE::Learning::Action::FObject::IsEmpty() const
```

Возвращает результат Types.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1155–1158

```
1157 Возвращает Types.IsEmpty()
```

<a id="sym-253883"></a>

## UE::Learning::Action::FObject::Reset

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 1160 · function

```
void UE::Learning::Action::FObject::Reset()
```

AST · строки 1160–1177

```
1162 Вызывает Types.Reset()
1163 Вызывает Tags.Reset()
1164 Вызывает ContinuousDataOffsets.Reset()
1165 Вызывает ContinuousDataNums.Reset()
1166 Вызывает DiscreteDataOffsets.Reset()
1167 Вызывает DiscreteDataNums.Reset()
1168 Вызывает ElementDataOffsets.Reset()
1169 Вызывает ElementDataNums.Reset()
1171 Вызывает ContinuousValues.Reset()
1172 Вызывает DiscreteValues.Reset()
1173 Вызывает SubElementObjects.Reset()
1174 Вызывает SubElementNames.Reset()
1176 Операция — Generation++
```

<a id="sym-253884"></a>

## UE::Learning::Action::FObject::Serialize

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 1179 · function

```
bool UE::Learning::Action::FObject::Serialize(FArchive & Ar)
```

AST · строки 1179–1222

```
1181 Объявляет — static constexpr int32 Magic = 0x535a63fb;
1182 Объявляет — static constexpr int32 Version = 0;
1184 Если (Ar.IsLoading())
1186   Объявляет — int64 Offset = Ar.Tell();
1187   Объявляет — int32 LoadMagic = 0;
1188   Объявляет — int32 LoadVersion = 0;
1189   Операция — Ar << LoadMagic
1190   Если (!ensure(LoadMagic == Magic))
1190     Вызывает Ar.Seek(Offset)
1190     Вызывает Empty()
1190     Возвращает false
1191   Операция — Ar << LoadVersion
1192   Если (!ensure(LoadVersion == Version))
1192     Вызывает Ar.Seek(Offset)
1192     Вызывает Empty()
1192     Возвращает false
1194 Иначе
1196   Объявляет — int32 SaveMagic = Magic;
1197   Объявляет — int32 SaveVersion = Version;
1198   Операция — Ar << SaveMagic
1199   Операция — Ar << SaveVersion
1202 Операция — Ar << Generation
1204 Операция — Ar << Types
1205 Операция — Ar << Tags
1207 Операция — Ar << ContinuousDataOffsets
1208 Операция — Ar << ContinuousDataNums
1210 Операция — Ar << DiscreteDataOffsets
1211 Операция — Ar << DiscreteDataNums
1213 Операция — Ar << ElementDataOffsets
1214 Операция — Ar << ElementDataNums
1216 Операция — Ar << ContinuousValues
1217 Операция — Ar << DiscreteValues
1218 Операция — Ar << SubElementObjects
1219 Операция — Ar << SubElementNames
1221 Возвращает true
```

<a id="sym-253885"></a>

## UE::Learning::Action::FModifier::CreateNull

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 1224 · function

```
FModifierElement UE::Learning::Action::FModifier::CreateNull(const FName Tag)
```

AST · строки 1224–1242

```
1226 Объявляет — const int32 Index = Types.Add(EType::Null);
1227 Вызывает Tags.Add(Tag)
1229 Вызывает ContinuousDataOffsets.Add(ContinuousMaskeds.Num())
1230 Вызывает ContinuousDataNums.Add(0)
1232 Вызывает DiscreteDataOffsets.Add(DiscreteValues.Num())
1233 Вызывает DiscreteDataNums.Add(0)
1235 Вызывает ElementDataOffsets.Add(SubElementModifiers.Num())
1236 Вызывает ElementDataNums.Add(0)
1238 Вызывает MaskedDataOffsets.Add(MaskedElementNames.Num())
1239 Вызывает MaskedDataNums.Add(0)
1241 Возвращает { Index, Generation }
```

<a id="sym-253886"></a>

## UE::Learning::Action::FModifier::CreateContinuous

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 1244 · function

```
FModifierElement UE::Learning::Action::FModifier::CreateContinuous(const FModifierContinuousParameters Parameters,const FName Tag)
```

AST · строки 1244–1265

```
1246 Объявляет — const int32 Index = Types.Add(EType::Continuous);
1247 Вызывает Tags.Add(Tag)
1249 Вызывает ContinuousDataOffsets.Add(ContinuousMaskeds.Num())
1250 Вызывает ContinuousDataNums.Add(Parameters.MaskedValues.Num())
1252 Вызывает DiscreteDataOffsets.Add(DiscreteValues.Num())
1253 Вызывает DiscreteDataNums.Add(0)
1255 Вызывает ElementDataOffsets.Add(SubElementModifiers.Num())
1256 Вызывает ElementDataNums.Add(0)
1258 Вызывает MaskedDataOffsets.Add(MaskedElementNames.Num())
1259 Вызывает MaskedDataNums.Add(0)
1261 Вызывает ContinuousMaskeds.Append(Parameters.Masked)
1262 Вызывает ContinuousMaskedValues.Append(Parameters.MaskedValues)
1264 Возвращает { Index, Generation }
```

<a id="sym-253887"></a>

## UE::Learning::Action::FModifier::CreateDiscreteExclusive

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 1267 · function

```
FModifierElement UE::Learning::Action::FModifier::CreateDiscreteExclusive(const FModifierDiscreteExclusiveParameters Parameters,const FName Tag)
```

AST · строки 1267–1287

```
1269 Объявляет — const int32 Index = Types.Add(EType::DiscreteExclusive);
1270 Вызывает Tags.Add(Tag)
1272 Вызывает ContinuousDataOffsets.Add(ContinuousMaskeds.Num())
1273 Вызывает ContinuousDataNums.Add(0)
1275 Вызывает DiscreteDataOffsets.Add(DiscreteValues.Num())
1276 Вызывает DiscreteDataNums.Add(Parameters.MaskedIndices.Num())
1278 Вызывает ElementDataOffsets.Add(SubElementModifiers.Num())
1279 Вызывает ElementDataNums.Add(0)
1281 Вызывает MaskedDataOffsets.Add(MaskedElementNames.Num())
1282 Вызывает MaskedDataNums.Add(0)
1284 Вызывает DiscreteValues.Append(Parameters.MaskedIndices)
1286 Возвращает { Index, Generation }
```

<a id="sym-253888"></a>

## UE::Learning::Action::FModifier::CreateDiscreteInclusive

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 1289 · function

```
FModifierElement UE::Learning::Action::FModifier::CreateDiscreteInclusive(const FModifierDiscreteInclusiveParameters Parameters,const FName Tag)
```

AST · строки 1289–1309

```
1291 Объявляет — const int32 Index = Types.Add(EType::DiscreteInclusive);
1292 Вызывает Tags.Add(Tag)
1294 Вызывает ContinuousDataOffsets.Add(ContinuousMaskeds.Num())
1295 Вызывает ContinuousDataNums.Add(0)
1297 Вызывает DiscreteDataOffsets.Add(DiscreteValues.Num())
1298 Вызывает DiscreteDataNums.Add(Parameters.MaskedIndices.Num())
1300 Вызывает ElementDataOffsets.Add(SubElementModifiers.Num())
1301 Вызывает ElementDataNums.Add(0)
1303 Вызывает MaskedDataOffsets.Add(MaskedElementNames.Num())
1304 Вызывает MaskedDataNums.Add(0)
1306 Вызывает DiscreteValues.Append(Parameters.MaskedIndices)
1308 Возвращает { Index, Generation }
```

<a id="sym-253889"></a>

## UE::Learning::Action::FModifier::CreateNamedDiscreteExclusive

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 1311 · function

```
FModifierElement UE::Learning::Action::FModifier::CreateNamedDiscreteExclusive(const FModifierNamedDiscreteExclusiveParameters Parameters,const FName Tag)
```

AST · строки 1311–1332

```
1313 Объявляет — const int32 Index = Types.Add(EType::NamedDiscreteExclusive);
1314 Вызывает Tags.Add(Tag)
1316 Вызывает ContinuousDataOffsets.Add(ContinuousMaskeds.Num())
1317 Вызывает ContinuousDataNums.Add(0)
1319 Вызывает DiscreteDataOffsets.Add(DiscreteValues.Num())
1320 Вызывает DiscreteDataNums.Add(0)
1322 Вызывает ElementDataOffsets.Add(SubElementModifiers.Num())
1323 Вызывает ElementDataNums.Add(Parameters.MaskedElementNames.Num())
1325 Вызывает MaskedDataOffsets.Add(MaskedElementNames.Num())
1326 Вызывает MaskedDataNums.Add(0)
1328 Вызывает SubElementNames.Append(Parameters.MaskedElementNames)
1329 Цикл — for (int32 Idx = 0; Idx < Parameters.MaskedElementNames.Num(); Idx++)
1329   Вызывает SubElementModifiers.Add(FModifierElement())
1331 Возвращает { Index, Generation }
```

<a id="sym-253890"></a>

## UE::Learning::Action::FModifier::CreateNamedDiscreteInclusive

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 1334 · function

```
FModifierElement UE::Learning::Action::FModifier::CreateNamedDiscreteInclusive(const FModifierNamedDiscreteInclusiveParameters Parameters,const FName Tag)
```

AST · строки 1334–1355

```
1336 Объявляет — const int32 Index = Types.Add(EType::NamedDiscreteInclusive);
1337 Вызывает Tags.Add(Tag)
1339 Вызывает ContinuousDataOffsets.Add(ContinuousMaskeds.Num())
1340 Вызывает ContinuousDataNums.Add(0)
1342 Вызывает DiscreteDataOffsets.Add(DiscreteValues.Num())
1343 Вызывает DiscreteDataNums.Add(0)
1345 Вызывает ElementDataOffsets.Add(SubElementModifiers.Num())
1346 Вызывает ElementDataNums.Add(Parameters.MaskedElementNames.Num())
1348 Вызывает MaskedDataOffsets.Add(MaskedElementNames.Num())
1349 Вызывает MaskedDataNums.Add(0)
1351 Вызывает SubElementNames.Append(Parameters.MaskedElementNames)
1352 Цикл — for (int32 Idx = 0; Idx < Parameters.MaskedElementNames.Num(); Idx++)
1352   Вызывает SubElementModifiers.Add(FModifierElement())
1354 Возвращает { Index, Generation }
```

<a id="sym-253891"></a>

## UE::Learning::Action::FModifier::CreateAnd

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 1357 · function

```
FModifierElement UE::Learning::Action::FModifier::CreateAnd(const FModifierAndParameters Parameters,const FName Tag)
```

AST · строки 1357–1382

```
1359 Вызывает check(Parameters.Elements.Num() == Parameters.ElementNames.Num())
1360 Вызывает check(!Private::ContainsDuplicates(Parameters.ElementNames))
1361 Вызывает check(Private::CheckAllValid(*this, Parameters.Elements))
1363 Объявляет — const int32 Index = Types.Add(EType::And);
1364 Вызывает Tags.Add(Tag)
1366 Вызывает ContinuousDataOffsets.Add(ContinuousMaskeds.Num())
1367 Вызывает ContinuousDataNums.Add(0)
1369 Вызывает DiscreteDataOffsets.Add(DiscreteValues.Num())
1370 Вызывает DiscreteDataNums.Add(0)
1372 Вызывает ElementDataOffsets.Add(SubElementModifiers.Num())
1373 Вызывает ElementDataNums.Add(Parameters.Elements.Num())
1375 Вызывает MaskedDataOffsets.Add(MaskedElementNames.Num())
1376 Вызывает MaskedDataNums.Add(0)
1378 Вызывает SubElementModifiers.Append(Parameters.Elements)
1379 Вызывает SubElementNames.Append(Parameters.ElementNames)
1381 Возвращает { Index, Generation }
```

<a id="sym-253892"></a>

## UE::Learning::Action::FModifier::CreateOrExclusive

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 1384 · function

```
FModifierElement UE::Learning::Action::FModifier::CreateOrExclusive(const FModifierOrExclusiveParameters Parameters,const FName Tag)
```

AST · строки 1384–1412

```
1386 Вызывает check(Parameters.Elements.Num() == Parameters.ElementNames.Num())
1387 Вызывает check(!Private::ContainsDuplicates(Parameters.ElementNames))
1388 Вызывает check(!Private::ContainsDuplicates(Parameters.MaskedElements))
1389 Вызывает check(Private::CheckAllValid(*this, Parameters.Elements))
1391 Объявляет — const int32 Index = Types.Add(EType::OrExclusive);
1392 Вызывает Tags.Add(Tag)
1394 Вызывает ContinuousDataOffsets.Add(ContinuousMaskeds.Num())
1395 Вызывает ContinuousDataNums.Add(0)
1397 Вызывает DiscreteDataOffsets.Add(DiscreteValues.Num())
1398 Вызывает DiscreteDataNums.Add(0)
1400 Вызывает ElementDataOffsets.Add(SubElementModifiers.Num())
1401 Вызывает ElementDataNums.Add(Parameters.Elements.Num())
1403 Вызывает MaskedDataOffsets.Add(MaskedElementNames.Num())
1404 Вызывает MaskedDataNums.Add(Parameters.MaskedElements.Num())
1406 Вызывает SubElementModifiers.Append(Parameters.Elements)
1407 Вызывает SubElementNames.Append(Parameters.ElementNames)
1409 Вызывает MaskedElementNames.Append(Parameters.MaskedElements)
1411 Возвращает { Index, Generation }
```

<a id="sym-253893"></a>

## UE::Learning::Action::FModifier::CreateOrInclusive

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 1414 · function

```
FModifierElement UE::Learning::Action::FModifier::CreateOrInclusive(const FModifierOrInclusiveParameters Parameters,const FName Tag)
```

AST · строки 1414–1442

```
1416 Вызывает check(Parameters.Elements.Num() == Parameters.ElementNames.Num())
1417 Вызывает check(!Private::ContainsDuplicates(Parameters.ElementNames))
1418 Вызывает check(!Private::ContainsDuplicates(Parameters.MaskedElements))
1419 Вызывает check(Private::CheckAllValid(*this, Parameters.Elements))
1421 Объявляет — const int32 Index = Types.Add(EType::OrInclusive);
1422 Вызывает Tags.Add(Tag)
1424 Вызывает ContinuousDataOffsets.Add(ContinuousMaskeds.Num())
1425 Вызывает ContinuousDataNums.Add(0)
1427 Вызывает DiscreteDataOffsets.Add(DiscreteValues.Num())
1428 Вызывает DiscreteDataNums.Add(0)
1430 Вызывает ElementDataOffsets.Add(SubElementModifiers.Num())
1431 Вызывает ElementDataNums.Add(Parameters.Elements.Num())
1433 Вызывает MaskedDataOffsets.Add(MaskedElementNames.Num())
1434 Вызывает MaskedDataNums.Add(Parameters.MaskedElements.Num())
1436 Вызывает SubElementModifiers.Append(Parameters.Elements)
1437 Вызывает SubElementNames.Append(Parameters.ElementNames)
1439 Вызывает MaskedElementNames.Append(Parameters.MaskedElements)
1441 Возвращает { Index, Generation }
```

<a id="sym-253894"></a>

## UE::Learning::Action::FModifier::CreateArray

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 1444 · function

```
FModifierElement UE::Learning::Action::FModifier::CreateArray(const FModifierArrayParameters Parameters,const FName Tag)
```

AST · строки 1444–1470

```
1446 Вызывает check(Private::CheckAllValid(*this, Parameters.Elements))
1448 Объявляет — const int32 Index = Types.Add(EType::Array);
1449 Вызывает Tags.Add(Tag)
1451 Вызывает ContinuousDataOffsets.Add(ContinuousMaskeds.Num())
1452 Вызывает ContinuousDataNums.Add(0)
1454 Вызывает DiscreteDataOffsets.Add(DiscreteValues.Num())
1455 Вызывает DiscreteDataNums.Add(0)
1457 Вызывает ElementDataOffsets.Add(SubElementModifiers.Num())
1458 Вызывает ElementDataNums.Add(Parameters.Elements.Num())
1460 Вызывает MaskedDataOffsets.Add(MaskedElementNames.Num())
1461 Вызывает MaskedDataNums.Add(0)
1463 Цикл — for (int32 ElementIdx = 0; ElementIdx < Parameters.Elements.Num(); ElementIdx++)
1465   Вызывает SubElementNames.Add(NAME_None)
1467 Вызывает SubElementModifiers.Append(Parameters.Elements)
1469 Возвращает { Index, Generation }
```

<a id="sym-253895"></a>

## UE::Learning::Action::FModifier::CreateEncoding

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 1472 · function

```
FModifierElement UE::Learning::Action::FModifier::CreateEncoding(const FModifierEncodingParameters Parameters,const FName Tag)
```

AST · строки 1472–1495

```
1474 Вызывает check(IsValid(Parameters.Element))
1476 Объявляет — const int32 Index = Types.Add(EType::Encoding);
1477 Вызывает Tags.Add(Tag)
1479 Вызывает ContinuousDataOffsets.Add(ContinuousMaskeds.Num())
1480 Вызывает ContinuousDataNums.Add(0)
1482 Вызывает DiscreteDataOffsets.Add(DiscreteValues.Num())
1483 Вызывает DiscreteDataNums.Add(0)
1485 Вызывает ElementDataOffsets.Add(SubElementModifiers.Num())
1486 Вызывает ElementDataNums.Add(1)
1488 Вызывает MaskedDataOffsets.Add(MaskedElementNames.Num())
1489 Вызывает MaskedDataNums.Add(0)
1491 Вызывает SubElementNames.Add(NAME_None)
1492 Вызывает SubElementModifiers.Add(Parameters.Element)
1494 Возвращает { Index, Generation }
```

<a id="sym-253896"></a>

## UE::Learning::Action::FModifier::IsValid

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 1497 · function

```
bool UE::Learning::Action::FModifier::IsValid(const FModifierElement Element) const
```

AST · строки 1497–1500

```
1499 Возвращает Element.Generation == Generation && Element.Index != INDEX_NONE
```

<a id="sym-253897"></a>

## UE::Learning::Action::FModifier::GetType

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 1502 · function

```
EType UE::Learning::Action::FModifier::GetType(const FModifierElement Element) const
```

AST · строки 1502–1506

```
1504 Вызывает check(IsValid(Element))
1505 Возвращает Types[Element.Index]
```

<a id="sym-253898"></a>

## UE::Learning::Action::FModifier::GetTag

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 1508 · function

```
FName UE::Learning::Action::FModifier::GetTag(const FModifierElement Element) const
```

AST · строки 1508–1512

```
1510 Вызывает check(IsValid(Element))
1511 Возвращает Tags[Element.Index]
```

<a id="sym-253899"></a>

## UE::Learning::Action::FModifier::GetContinuous

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 1514 · function

```
FModifierContinuousParameters UE::Learning::Action::FModifier::GetContinuous(const FModifierElement Element) const
```

AST · строки 1514–1522

```
1516 Вызывает check(IsValid(Element) && GetType(Element) == EType::Continuous)
1518 Объявляет — FModifierContinuousParameters Parameters;
1519 Записывает в Parameters.Masked значение TArrayView<const bool>(ContinuousMaskeds.GetData() + ContinuousDataOffsets[Element.Index], ContinuousDataNums[Element.Index])
1520 Записывает в Parameters.MaskedValues значение TArrayView<const float>(ContinuousMaskedValues.GetData() + ContinuousDataOffsets[Element.Index], ContinuousDataNums[Element.Index])
1521 Возвращает Parameters
```

<a id="sym-253900"></a>

## UE::Learning::Action::FModifier::GetDiscreteExclusive

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 1524 · function

```
FModifierDiscreteExclusiveParameters UE::Learning::Action::FModifier::GetDiscreteExclusive(const FModifierElement Element) const
```

AST · строки 1524–1531

```
1526 Вызывает check(IsValid(Element) && GetType(Element) == EType::DiscreteExclusive)
1528 Объявляет — FModifierDiscreteExclusiveParameters Parameters;
1529 Записывает в Parameters.MaskedIndices значение TArrayView<const int32>(DiscreteValues.GetData() + DiscreteDataOffsets[Element.Index], DiscreteDataNums[Element.Index])
1530 Возвращает Parameters
```

<a id="sym-253901"></a>

## UE::Learning::Action::FModifier::GetDiscreteInclusive

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 1533 · function

```
FModifierDiscreteInclusiveParameters UE::Learning::Action::FModifier::GetDiscreteInclusive(const FModifierElement Element) const
```

AST · строки 1533–1540

```
1535 Вызывает check(IsValid(Element) && GetType(Element) == EType::DiscreteInclusive)
1537 Объявляет — FModifierDiscreteInclusiveParameters Parameters;
1538 Записывает в Parameters.MaskedIndices значение TArrayView<const int32>(DiscreteValues.GetData() + DiscreteDataOffsets[Element.Index], DiscreteDataNums[Element.Index])
1539 Возвращает Parameters
```

<a id="sym-253902"></a>

## UE::Learning::Action::FModifier::GetNamedDiscreteExclusive

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 1542 · function

```
FModifierNamedDiscreteExclusiveParameters UE::Learning::Action::FModifier::GetNamedDiscreteExclusive(const FModifierElement Element) const
```

AST · строки 1542–1549

```
1544 Вызывает check(IsValid(Element) && GetType(Element) == EType::NamedDiscreteExclusive)
1546 Объявляет — FModifierNamedDiscreteExclusiveParameters Parameters;
1547 Записывает в Parameters.MaskedElementNames значение TArrayView<const FName>(SubElementNames.GetData() + ElementDataOffsets[Element.Index], ElementDataNums[Element.Index])
1548 Возвращает Parameters
```

<a id="sym-253903"></a>

## UE::Learning::Action::FModifier::GetNamedDiscreteInclusive

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 1551 · function

```
FModifierNamedDiscreteInclusiveParameters UE::Learning::Action::FModifier::GetNamedDiscreteInclusive(const FModifierElement Element) const
```

AST · строки 1551–1558

```
1553 Вызывает check(IsValid(Element) && GetType(Element) == EType::NamedDiscreteInclusive)
1555 Объявляет — FModifierNamedDiscreteInclusiveParameters Parameters;
1556 Записывает в Parameters.MaskedElementNames значение TArrayView<const FName>(SubElementNames.GetData() + ElementDataOffsets[Element.Index], ElementDataNums[Element.Index])
1557 Возвращает Parameters
```

<a id="sym-253904"></a>

## UE::Learning::Action::FModifier::GetAnd

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 1560 · function

```
FModifierAndParameters UE::Learning::Action::FModifier::GetAnd(const FModifierElement Element) const
```

AST · строки 1560–1568

```
1562 Вызывает check(IsValid(Element) && GetType(Element) == EType::And)
1564 Объявляет — FModifierAndParameters Parameters;
1565 Записывает в Parameters.ElementNames значение TArrayView<const FName>(SubElementNames.GetData() + ElementDataOffsets[Element.Index], ElementDataNums[Element.Index])
1566 Записывает в Parameters.Elements значение TArrayView<const FModifierElement>(SubElementModifiers.GetData() + ElementDataOffsets[Element.Index], ElementDataNums[Element.Index])
1567 Возвращает Parameters
```

<a id="sym-253905"></a>

## UE::Learning::Action::FModifier::GetOrExclusive

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 1570 · function

```
FModifierOrExclusiveParameters UE::Learning::Action::FModifier::GetOrExclusive(const FModifierElement Element) const
```

AST · строки 1570–1579

```
1572 Вызывает check(IsValid(Element) && GetType(Element) == EType::OrExclusive)
1574 Объявляет — FModifierOrExclusiveParameters Parameters;
1575 Записывает в Parameters.ElementNames значение TArrayView<const FName>(SubElementNames.GetData() + ElementDataOffsets[Element.Index], ElementDataNums[Element.Index])
1576 Записывает в Parameters.Elements значение TArrayView<const FModifierElement>(SubElementModifiers.GetData() + ElementDataOffsets[Element.Index], ElementDataNums[Element.Index])
1577 Записывает в Parameters.MaskedElements значение TArrayView<const FName>(MaskedElementNames.GetData() + MaskedDataOffsets[Element.Index], MaskedDataNums[Element.Index])
1578 Возвращает Parameters
```

<a id="sym-253906"></a>

## UE::Learning::Action::FModifier::GetOrInclusive

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 1581 · function

```
FModifierOrInclusiveParameters UE::Learning::Action::FModifier::GetOrInclusive(const FModifierElement Element) const
```

AST · строки 1581–1590

```
1583 Вызывает check(IsValid(Element) && GetType(Element) == EType::OrInclusive)
1585 Объявляет — FModifierOrInclusiveParameters Parameters;
1586 Записывает в Parameters.ElementNames значение TArrayView<const FName>(SubElementNames.GetData() + ElementDataOffsets[Element.Index], ElementDataNums[Element.Index])
1587 Записывает в Parameters.Elements значение TArrayView<const FModifierElement>(SubElementModifiers.GetData() + ElementDataOffsets[Element.Index], ElementDataNums[Element.Index])
1588 Записывает в Parameters.MaskedElements значение TArrayView<const FName>(MaskedElementNames.GetData() + MaskedDataOffsets[Element.Index], MaskedDataNums[Element.Index])
1589 Возвращает Parameters
```

<a id="sym-253907"></a>

## UE::Learning::Action::FModifier::GetArray

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 1592 · function

```
FModifierArrayParameters UE::Learning::Action::FModifier::GetArray(const FModifierElement Element) const
```

AST · строки 1592–1599

```
1594 Вызывает check(IsValid(Element) && GetType(Element) == EType::Array)
1596 Объявляет — FModifierArrayParameters Parameters;
1597 Записывает в Parameters.Elements значение TArrayView<const FModifierElement>(SubElementModifiers.GetData() + ElementDataOffsets[Element.Index], ElementDataNums[Element.Index])
1598 Возвращает Parameters
```

<a id="sym-253908"></a>

## UE::Learning::Action::FModifier::GetEncoding

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 1601 · function

```
FModifierEncodingParameters UE::Learning::Action::FModifier::GetEncoding(const FModifierElement Element) const
```

AST · строки 1601–1608

```
1603 Вызывает check(IsValid(Element) && GetType(Element) == EType::Encoding)
1605 Объявляет — FModifierEncodingParameters Parameters;
1606 Записывает в Parameters.Element значение SubElementModifiers[ElementDataOffsets[Element.Index]]
1607 Возвращает Parameters
```

<a id="sym-253909"></a>

## UE::Learning::Action::FModifier::SetGeneration

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 1610 · function

```
void UE::Learning::Action::FModifier::SetGeneration(const uint32 InGeneration)
```

Выполняет присваивание Generation из InGeneration. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1610–1613

```
1612 Записывает в Generation значение InGeneration
```

<a id="sym-253910"></a>

## UE::Learning::Action::FModifier::GetGeneration

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 1615 · function

```
uint32 UE::Learning::Action::FModifier::GetGeneration() const
```

AST · строки 1615–1618

```
1617 Возвращает Generation
```

<a id="sym-253911"></a>

## UE::Learning::Action::FModifier::Empty

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 1620 · function

```
void UE::Learning::Action::FModifier::Empty()
```

AST · строки 1620–1641

```
1622 Вызывает Types.Empty()
1623 Вызывает Tags.Empty()
1624 Вызывает ContinuousDataOffsets.Empty()
1625 Вызывает ContinuousDataNums.Empty()
1626 Вызывает DiscreteDataOffsets.Empty()
1627 Вызывает DiscreteDataNums.Empty()
1628 Вызывает ElementDataOffsets.Empty()
1629 Вызывает ElementDataNums.Empty()
1630 Вызывает MaskedDataOffsets.Empty()
1631 Вызывает MaskedDataNums.Empty()
1633 Вызывает ContinuousMaskeds.Empty()
1634 Вызывает ContinuousMaskedValues.Empty()
1635 Вызывает DiscreteValues.Empty()
1636 Вызывает SubElementModifiers.Empty()
1637 Вызывает SubElementNames.Empty()
1638 Вызывает MaskedElementNames.Empty()
1640 Операция — Generation++
```

<a id="sym-253912"></a>

## UE::Learning::Action::FModifier::IsEmpty

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 1643 · function

```
bool UE::Learning::Action::FModifier::IsEmpty() const
```

Возвращает результат Types.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1643–1646

```
1645 Возвращает Types.IsEmpty()
```

<a id="sym-253913"></a>

## UE::Learning::Action::FModifier::Reset

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 1648 · function

```
void UE::Learning::Action::FModifier::Reset()
```

AST · строки 1648–1669

```
1650 Вызывает Types.Reset()
1651 Вызывает Tags.Reset()
1652 Вызывает ContinuousDataOffsets.Reset()
1653 Вызывает ContinuousDataNums.Reset()
1654 Вызывает DiscreteDataOffsets.Reset()
1655 Вызывает DiscreteDataNums.Reset()
1656 Вызывает ElementDataOffsets.Reset()
1657 Вызывает ElementDataNums.Reset()
1658 Вызывает MaskedDataOffsets.Reset()
1659 Вызывает MaskedDataNums.Reset()
1661 Вызывает ContinuousMaskeds.Reset()
1662 Вызывает ContinuousMaskedValues.Reset()
1663 Вызывает DiscreteValues.Reset()
1664 Вызывает SubElementModifiers.Reset()
1665 Вызывает SubElementNames.Reset()
1666 Вызывает MaskedElementNames.Reset()
1668 Операция — Generation++
```

<a id="sym-253914"></a>

## UE::Learning::Action::FModifier::Serialize

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 1671 · function

```
bool UE::Learning::Action::FModifier::Serialize(FArchive & Ar)
```

AST · строки 1671–1715

```
1673 Объявляет — static constexpr int32 Magic = 0x5342479b;
1674 Объявляет — static constexpr int32 Version = 0;
1676 Если (Ar.IsLoading())
1678   Объявляет — int64 Offset = Ar.Tell();
1679   Объявляет — int32 LoadMagic = 0;
1680   Объявляет — int32 LoadVersion = 0;
1681   Операция — Ar << LoadMagic
1682   Если (!ensure(LoadMagic == Magic))
1682     Вызывает Ar.Seek(Offset)
1682     Вызывает Empty()
1682     Возвращает false
1683   Операция — Ar << LoadVersion
1684   Если (!ensure(LoadVersion == Version))
1684     Вызывает Ar.Seek(Offset)
1684     Вызывает Empty()
1684     Возвращает false
1686 Иначе
1688   Объявляет — int32 SaveMagic = Magic;
1689   Объявляет — int32 SaveVersion = Version;
1690   Операция — Ar << SaveMagic
1691   Операция — Ar << SaveVersion
1694 Операция — Ar << Generation
1696 Операция — Ar << Types
1697 Операция — Ar << Tags
1698 Операция — Ar << ContinuousDataOffsets
1699 Операция — Ar << ContinuousDataNums
1700 Операция — Ar << DiscreteDataOffsets
1701 Операция — Ar << DiscreteDataNums
1702 Операция — Ar << ElementDataOffsets
1703 Операция — Ar << ElementDataNums
1704 Операция — Ar << MaskedDataOffsets
1705 Операция — Ar << MaskedDataNums
1707 Операция — Ar << ContinuousMaskeds
1708 Операция — Ar << ContinuousMaskedValues
1709 Операция — Ar << DiscreteValues
1710 Операция — Ar << SubElementModifiers
1711 Операция — Ar << SubElementNames
1712 Операция — Ar << MaskedElementNames
1714 Возвращает true
```

<a id="sym-253915"></a>

## UE::Learning::Action::Private::GetNNEActivationFunction

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 1719 · function

```
NNE::RuntimeBasic::FModelBuilder::EActivationFunction UE::Learning::Action::Private::GetNNEActivationFunction(const EEncodingActivationFunction ActivationFunction)
```

AST · строки 1719–1729

```
1721 Выбор ветви — switch (ActivationFunction)
1723   Ветка EEncodingActivationFunction::ReLU
1723     Возвращает NNE::RuntimeBasic::FModelBuilder::EActivationFunction::ReLU
1724   Ветка EEncodingActivationFunction::ELU
1724     Возвращает NNE::RuntimeBasic::FModelBuilder::EActivationFunction::ELU
1725   Ветка EEncodingActivationFunction::TanH
1725     Возвращает NNE::RuntimeBasic::FModelBuilder::EActivationFunction::TanH
1726   Ветка EEncodingActivationFunction::GELU
1726     Возвращает NNE::RuntimeBasic::FModelBuilder::EActivationFunction::GELU
1727   Ветка default
1727     Вызывает checkNoEntry()
1727     Возвращает NNE::RuntimeBasic::FModelBuilder::EActivationFunction::ReLU
```

<a id="sym-253916"></a>

## UE::Learning::Action::Private::HashFNameStable

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 1731 · function

```
int32 UE::Learning::Action::Private::HashFNameStable(const FName Name)
```

AST · строки 1731–1737

```
1733 Объявляет — const FString NameString = Name.ToString().ToLower();
1734 Возвращает (int32)CityHash32( (const char*)NameString.GetCharArray().GetData(), sizeof(NameString[0]) * NameString.GetCharArray().Num())
```

<a id="sym-253917"></a>

## UE::Learning::Action::Private::HashInt

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 1739 · function

```
int32 UE::Learning::Action::Private::HashInt(const int32 Int)
```

AST · строки 1739–1742

```
1741 Возвращает (int32)CityHash32((const char*)&Int, sizeof(int32))
```

<a id="sym-253918"></a>

## UE::Learning::Action::Private::HashCombine

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 1744 · function

```
int32 UE::Learning::Action::Private::HashCombine(const TArrayView<const int32> Hashes)
```

AST · строки 1744–1747

```
1746 Возвращает (int32)CityHash32((const char*)Hashes.GetData(), Hashes.Num() * Hashes.GetTypeSize())
```

<a id="sym-253919"></a>

## UE::Learning::Action::Private::HashElements

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 1749 · function

```
int32 UE::Learning::Action::Private::HashElements(const FSchema & Schema,const TArrayView<const FName> SchemaElementNames,const int32 Salt)
```

AST · строки 1749–1765

```
1758 Объявляет — int32 Hash = 0x9de53147;
1759 Цикл — for (int32 SchemaElementIdx = 0; SchemaElementIdx < SchemaElementNames.Num(); SchemaElementIdx++)
1761   Обновляет Hash операцией ^= с HashFNameStable(SchemaElementNames[SchemaElementIdx])
1764 Возвращает Hash
```

<a id="sym-253920"></a>

## UE::Learning::Action::Private::HashElements

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 1767 · function

```
int32 UE::Learning::Action::Private::HashElements(const FSchema & Schema,const TArrayView<const FName> SchemaElementNames,const TArrayView<const FSchemaElement> SchemaElements,const int32 Salt)
```

AST · строки 1767–1785

```
1778 Объявляет — int32 Hash = 0x5b3bbe4d;
1779 Цикл — for (int32 SchemaElementIdx = 0; SchemaElementIdx < SchemaElements.Num(); SchemaElementIdx++)
1781   Обновляет Hash операцией ^= с HashCombine({ HashFNameStable(SchemaElementNames[SchemaElementIdx]), GetSchemaObjectsCompatibilityHash(Schema, SchemaElements[SchemaElementIdx], Salt) })
1784 Возвращает Hash
```

<a id="sym-253921"></a>

## UE::Learning::Action::GetSchemaObjectsCompatibilityHash

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 1788 · function

```
int32 UE::Learning::Action::GetSchemaObjectsCompatibilityHash(const FSchema & Schema,const FSchemaElement SchemaElement,const int32 Salt)
```

AST · строки 1788–1857

```
1793 Вызывает check(Schema.IsValid(SchemaElement))
1794 Объявляет — const EType SchemaElementType = Schema.GetType(SchemaElement);
1796 Объявляет — const int32 Hash = Private::HashCombine({ Salt, Private::HashInt((int32)SchemaElementType) });
1798 Выбор ветви — switch (SchemaElementType)
1800   Ветка EType::Null
1800     Возвращает Hash
1802   Ветка EType::Continuous
1802     Возвращает Private::HashCombine({ Hash, Private::HashInt(Schema.GetContinuous(SchemaElement).Num) })
1804   Ветка EType::DiscreteExclusive
1804     Возвращает Private::HashCombine({ Hash, Private::HashInt(Schema.GetDiscreteExclusive(SchemaElement).Num) })
1806   Ветка EType::DiscreteInclusive
1806     Возвращает Private::HashCombine({ Hash, Private::HashInt(Schema.GetDiscreteInclusive(SchemaElement).Num) })
1808   Ветка EType::NamedDiscreteExclusive
1810     Объявляет — const FSchemaNamedDiscreteExclusiveParameters Parameters = Schema.GetNamedDiscreteExclusive(SchemaElement);
1811     Возвращает Private::HashCombine({ Hash, Private::HashElements(Schema, Parameters.ElementNames, Salt) })
1814   Ветка EType::NamedDiscreteInclusive
1816     Объявляет — const FSchemaNamedDiscreteInclusiveParameters Parameters = Schema.GetNamedDiscreteInclusive(SchemaElement);
1817     Возвращает Private::HashCombine({ Hash, Private::HashElements(Schema, Parameters.ElementNames, Salt) })
1820   Ветка EType::And
1822     Объявляет — const FSchemaAndParameters Parameters = Schema.GetAnd(SchemaElement);
1823     Возвращает Private::HashCombine({ Hash, Private::HashElements(Schema, Parameters.ElementNames, Parameters.Elements, Salt) })
1826   Ветка EType::OrExclusive
1828     Объявляет — const FSchemaOrExclusiveParameters Parameters = Schema.GetOrExclusive(SchemaElement);
1829     Возвращает Private::HashCombine({ Hash, Private::HashElements(Schema, Parameters.ElementNames, Parameters.Elements, Salt) })
1832   Ветка EType::OrInclusive
1834     Объявляет — const FSchemaOrInclusiveParameters Parameters = Schema.GetOrInclusive(SchemaElement);
1835     Возвращает Private::HashCombine({ Hash, Private::HashElements(Schema, Parameters.ElementNames, Parameters.Elements, Salt) })
1838   Ветка EType::Array
1840     Объявляет — const FSchemaArrayParameters Parameters = Schema.GetArray(SchemaElement);
1841     Возвращает Private::HashCombine({ Hash, Private::HashInt(Parameters.Num), GetSchemaObjectsCompatibilityHash(Schema, Parameters.Element, Salt) })
1844   Ветка EType::Encoding
1846     Объявляет — const FSchemaEncodingParameters Parameters = Schema.GetEncoding(SchemaElement);
1847     Возвращает GetSchemaObjectsCompatibilityHash(Schema, Parameters.Element, Salt)
1850   Ветка default
1852     Вызывает checkNoEntry()
1853     Возвращает 0
```

<a id="sym-253922"></a>

## UE::Learning::Action::AreSchemaObjectsCompatible

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 1859 · function

```
bool UE::Learning::Action::AreSchemaObjectsCompatible(const FSchema & SchemaA,const FSchemaElement SchemaElementA,const FSchema & SchemaB,const FSchemaElement SchemaElementB)
```

AST · строки 1859–1995

```
1865 Вызывает check(SchemaA.IsValid(SchemaElementA))
1866 Вызывает check(SchemaB.IsValid(SchemaElementB))
1868 Объявляет — const EType SchemaElementTypeA = SchemaA.GetType(SchemaElementA);
1869 Объявляет — const EType SchemaElementTypeB = SchemaB.GetType(SchemaElementB);
1872 Если (SchemaElementTypeA == EType::Encoding)
1872   Возвращает AreSchemaObjectsCompatible(SchemaA, SchemaA.GetEncoding(SchemaElementA).Element, SchemaB, SchemaElementB)
1873 Если (SchemaElementTypeB == EType::Encoding)
1873   Возвращает AreSchemaObjectsCompatible(SchemaA, SchemaElementA, SchemaB, SchemaB.GetEncoding(SchemaElementB).Element)
1876 Если (SchemaElementTypeA != SchemaElementTypeB)
1876   Возвращает false
1879 Если (SchemaA.GetActionVectorSize(SchemaElementA) != SchemaB.GetActionVectorSize(SchemaElementB))
1879   Возвращает false
1881 Выбор ветви — switch (SchemaElementTypeA)
1883   Ветка EType::Null
1883     Возвращает true
1885   Ветка EType::Continuous
1885     Возвращает SchemaA.GetContinuous(SchemaElementA).Num == SchemaB.GetContinuous(SchemaElementB).Num
1887   Ветка EType::DiscreteExclusive
1887     Возвращает SchemaA.GetDiscreteExclusive(SchemaElementA).Num == SchemaB.GetDiscreteExclusive(SchemaElementB).Num
1889   Ветка EType::DiscreteInclusive
1889     Возвращает SchemaA.GetDiscreteInclusive(SchemaElementA).Num == SchemaB.GetDiscreteInclusive(SchemaElementB).Num
1891   Ветка EType::NamedDiscreteExclusive
1893     Объявляет — const FSchemaNamedDiscreteExclusiveParameters ParametersA = SchemaA.GetNamedDiscreteExclusive(SchemaElementA);
1894     Объявляет — const FSchemaNamedDiscreteExclusiveParameters ParametersB = SchemaB.GetNamedDiscreteExclusive(SchemaElementB);
1896     Если (ParametersA.ElementNames.Num() != ParametersB.ElementNames.Num())
1896       Возвращает false
1898     Цикл — for (int32 SchemaElementAIdx = 0; SchemaElementAIdx < ParametersA.ElementNames.Num(); SchemaElementAIdx++)
1900       Объявляет — const int32 SchemaElementBIdx = ParametersB.ElementNames.Find(ParametersA.ElementNames[SchemaElementAIdx]);
1901       Если (SchemaElementBIdx == INDEX_NONE)
1901         Возвращает false
1904     Возвращает true
1907   Ветка EType::NamedDiscreteInclusive
1909     Объявляет — const FSchemaNamedDiscreteInclusiveParameters ParametersA = SchemaA.GetNamedDiscreteInclusive(SchemaElementA);
1910     Объявляет — const FSchemaNamedDiscreteInclusiveParameters ParametersB = SchemaB.GetNamedDiscreteInclusive(SchemaElementB);
1912     Если (ParametersA.ElementNames.Num() != ParametersB.ElementNames.Num())
1912       Возвращает false
1914     Цикл — for (int32 SchemaElementAIdx = 0; SchemaElementAIdx < ParametersA.ElementNames.Num(); SchemaElementAIdx++)
1916       Объявляет — const int32 SchemaElementBIdx = ParametersB.ElementNames.Find(ParametersA.ElementNames[SchemaElementAIdx]);
1917       Если (SchemaElementBIdx == INDEX_NONE)
1917         Возвращает false
1920     Возвращает true
1923   Ветка EType::And
1925     Объявляет — const FSchemaAndParameters ParametersA = SchemaA.GetAnd(SchemaElementA);
1926     Объявляет — const FSchemaAndParameters ParametersB = SchemaB.GetAnd(SchemaElementB);
1928     Если (ParametersA.Elements.Num() != ParametersB.Elements.Num())
1928       Возвращает false
1930     Цикл — for (int32 SchemaElementAIdx = 0; SchemaElementAIdx < ParametersA.Elements.Num(); SchemaElementAIdx++)
1932       Объявляет — const int32 SchemaElementBIdx = ParametersB.ElementNames.Find(ParametersA.ElementNames[SchemaElementAIdx]);
1933       Если (SchemaElementBIdx == INDEX_NONE)
1933         Возвращает false
1934       Если (!AreSchemaObjectsCompatible(SchemaA, ParametersA.Elements[SchemaElementAIdx], SchemaB, ParametersB.Elements[SchemaElementBIdx]))
1934         Возвращает false
1937     Возвращает true
1940   Ветка EType::OrExclusive
1942     Объявляет — const FSchemaOrExclusiveParameters ParametersA = SchemaA.GetOrExclusive(SchemaElementA);
1943     Объявляет — const FSchemaOrExclusiveParameters ParametersB = SchemaB.GetOrExclusive(SchemaElementB);
1945     Если (ParametersA.Elements.Num() != ParametersB.Elements.Num())
1945       Возвращает false
1947     Цикл — for (int32 SchemaElementAIdx = 0; SchemaElementAIdx < ParametersA.Elements.Num(); SchemaElementAIdx++)
1949       Объявляет — const int32 SchemaElementBIdx = ParametersB.ElementNames.Find(ParametersA.ElementNames[SchemaElementAIdx]);
1950       Если (SchemaElementBIdx == INDEX_NONE)
1950         Возвращает false
1951       Если (!AreSchemaObjectsCompatible(SchemaA, ParametersA.Elements[SchemaElementAIdx], SchemaB, ParametersB.Elements[SchemaElementBIdx]))
1951         Возвращает false
1954     Возвращает true
1957   Ветка EType::OrInclusive
1959     Объявляет — const FSchemaOrInclusiveParameters ParametersA = SchemaA.GetOrInclusive(SchemaElementA);
1960     Объявляет — const FSchemaOrInclusiveParameters ParametersB = SchemaB.GetOrInclusive(SchemaElementB);
1962     Если (ParametersA.Elements.Num() != ParametersB.Elements.Num())
1962       Возвращает false
1964     Цикл — for (int32 SchemaElementAIdx = 0; SchemaElementAIdx < ParametersA.Elements.Num(); SchemaElementAIdx++)
1966       Объявляет — const int32 SchemaElementBIdx = ParametersB.ElementNames.Find(ParametersA.ElementNames[SchemaElementAIdx]);
1967       Если (SchemaElementBIdx == INDEX_NONE)
1967         Возвращает false
1968       Если (!AreSchemaObjectsCompatible(SchemaA, ParametersA.Elements[SchemaElementAIdx], SchemaB, ParametersB.Elements[SchemaElementBIdx]))
1968         Возвращает false
1971     Возвращает true
1974   Ветка EType::Array
1976     Объявляет — const FSchemaArrayParameters ParametersA = SchemaA.GetArray(SchemaElementA);
1977     Объявляет — const FSchemaArrayParameters ParametersB = SchemaB.GetArray(SchemaElementB);
1979     Возвращает (ParametersA.Num == ParametersB.Num) && AreSchemaObjectsCompatible(SchemaA, ParametersA.Element, SchemaB, ParametersB.Element)
1982   Ветка EType::Encoding
1984     Вызывает checkf(false, TEXT("Encoding elements should always be forwarded..."))
1985     Возвращает false
1988   Ветка default
1990     Вызывает checkNoEntry()
1991     Возвращает false
```

<a id="sym-253923"></a>

## UE::Learning::Action::MakeDecoderNetworkModelBuilderElementFromSchema

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 1997 · function

```
void UE::Learning::Action::MakeDecoderNetworkModelBuilderElementFromSchema(NNE::RuntimeBasic::FModelBuilderElement & OutElement,NNE::RuntimeBasic::FModelBuilder & Builder,const FSchema & Schema,const FSchemaElement SchemaElement,const FNetworkSettings & NetworkSettings)
```

AST · строки 1997–2238

```
2004 Объявляет — const EType SchemaElementType = Schema.GetType(SchemaElement);
2006 Выбор ветви — switch (SchemaElementType)
2009   Ветка EType::Null
2011     Записывает в OutElement значение Builder.MakeCopy(0)
2012     Выходит из ближайшего цикла или switch — break;
2015   Ветка EType::Continuous
2017     Объявляет — const int32 ValueNum = Schema.GetContinuous(SchemaElement).Num * 2;
2019     Записывает в OutElement значение Builder.MakeDenormalize( ValueNum, Builder.MakeValuesZero(ValueNum), Builder.MakeValuesOne(ValueNum))
2023     Выходит из ближайшего цикла или switch — break;
2026   Ветка EType::DiscreteExclusive
2028     Объявляет — const FSchemaDiscreteExclusiveParameters Parameters = Schema.GetDiscreteExclusive(SchemaElement);
2030     Объявляет — TArray<float, TInlineAllocator<16>> LogPriorProbabilities;
2031     Вызывает LogPriorProbabilities.Append(Parameters.PriorProbabilities)
2032     Цикл — for (int32 Idx = 0; Idx < Parameters.Num; Idx++)
2035       Записывает в LogPriorProbabilities[Idx] значение FMath::Loge(FMath::Max(LogPriorProbabilities[Idx], FLT_MIN))
2038     Записывает в OutElement значение Builder.MakeDenormalize( Parameters.Num, Builder.MakeValuesCopy(LogPriorProbabilities), Builder.MakeValuesOne(Parameters.Num))
2042     Выходит из ближайшего цикла или switch — break;
2045   Ветка EType::DiscreteInclusive
2047     Объявляет — const FSchemaDiscreteInclusiveParameters Parameters = Schema.GetDiscreteInclusive(SchemaElement);
2049     Объявляет — TArray<float, TInlineAllocator<16>> LogPriorProbabilities;
2050     Вызывает LogPriorProbabilities.Append(Parameters.PriorProbabilities)
2051     Цикл — for (int32 Idx = 0; Idx < Parameters.Num; Idx++)
2053       Записывает в LogPriorProbabilities[Idx] значение Private::Logit(LogPriorProbabilities[Idx])
2056     Записывает в OutElement значение Builder.MakeDenormalize( Parameters.Num, Builder.MakeValuesCopy(LogPriorProbabilities), Builder.MakeValuesOne(Parameters.Num))
2060     Выходит из ближайшего цикла или switch — break;
2063   Ветка EType::NamedDiscreteExclusive
2065     Объявляет — const FSchemaNamedDiscreteExclusiveParameters Parameters = Schema.GetNamedDiscreteExclusive(SchemaElement);
2067     Объявляет — TArray<float, TInlineAllocator<16>> LogPriorProbabilities;
2068     Вызывает LogPriorProbabilities.Append(Parameters.PriorProbabilities)
2069     Цикл — for (int32 Idx = 0; Idx < Parameters.ElementNames.Num(); Idx++)
2072       Записывает в LogPriorProbabilities[Idx] значение FMath::Loge(FMath::Max(LogPriorProbabilities[Idx], FLT_MIN))
2075     Записывает в OutElement значение Builder.MakeDenormalize( Parameters.ElementNames.Num(), Builder.MakeValuesCopy(LogPriorProbabilities), Builder.MakeValuesOne(Parameters.ElementNames.Num()))
2079     Выходит из ближайшего цикла или switch — break;
2082   Ветка EType::NamedDiscreteInclusive
2084     Объявляет — const FSchemaNamedDiscreteInclusiveParameters Parameters = Schema.GetNamedDiscreteInclusive(SchemaElement);
2086     Объявляет — TArray<float, TInlineAllocator<16>> LogPriorProbabilities;
2087     Вызывает LogPriorProbabilities.Append(Parameters.PriorProbabilities)
2088     Цикл — for (int32 Idx = 0; Idx < Parameters.ElementNames.Num(); Idx++)
2090       Записывает в LogPriorProbabilities[Idx] значение Private::Logit(LogPriorProbabilities[Idx])
2093     Записывает в OutElement значение Builder.MakeDenormalize( Parameters.ElementNames.Num(), Builder.MakeValuesCopy(LogPriorProbabilities), Builder.MakeValuesOne(Parameters.ElementNames.Num()))
2097     Выходит из ближайшего цикла или switch — break;
2100   Ветка EType::And
2102     Объявляет — const FSchemaAndParameters Parameters = Schema.GetAnd(SchemaElement);
2104     Объявляет — TArray<NNE::RuntimeBasic::FModelBuilderElement, TInlineAllocator<8>> BuilderLayers;
2105     Вызывает BuilderLayers.Reserve(Parameters.Elements.Num())
2106     Перебор — for (const FSchemaElement SubElement : Parameters.Elements)
2108       Объявляет — NNE::RuntimeBasic::FModelBuilderElement BuilderSubElement;
2109       Вызывает MakeDecoderNetworkModelBuilderElementFromSchema(BuilderSubElement, Builder, Schema, SubElement, NetworkSettings)
2110       Вызывает BuilderLayers.Emplace(BuilderSubElement)
2113     Записывает в OutElement значение Builder.MakeConcat(BuilderLayers)
2114     Выходит из ближайшего цикла или switch — break;
2117   Ветка EType::OrExclusive
2119     Объявляет — const FSchemaOrExclusiveParameters Parameters = Schema.GetOrExclusive(SchemaElement);
2121     Объявляет — TArray<NNE::RuntimeBasic::FModelBuilderElement, TInlineAllocator<8>> BuilderLayers;
2122     Вызывает BuilderLayers.Reserve(Parameters.Elements.Num() + 1)
2123     Перебор — for (const FSchemaElement SubElement : Parameters.Elements)
2125       Объявляет — NNE::RuntimeBasic::FModelBuilderElement BuilderSubElement;
2126       Вызывает MakeDecoderNetworkModelBuilderElementFromSchema(BuilderSubElement, Builder, Schema, SubElement, NetworkSettings)
2127       Вызывает BuilderLayers.Emplace(BuilderSubElement)
2130     Объявляет — TArray<float, TInlineAllocator<16>> LogPriorProbabilities;
2131     Вызывает LogPriorProbabilities.Append(Parameters.PriorProbabilities)
2132     Цикл — for (int32 Idx = 0; Idx < Parameters.PriorProbabilities.Num(); Idx++)
2135       Записывает в LogPriorProbabilities[Idx] значение FMath::Loge(FMath::Max(LogPriorProbabilities[Idx], FLT_MIN))
2138     Вызывает BuilderLayers.Emplace(Builder.MakeDenormalize( LogPriorProbabilities.Num(), Builder.MakeValuesCopy(LogPriorProbabilities), Builder.MakeValuesOne(LogPriorProbabilities.Num())))
2143     Записывает в OutElement значение Builder.MakeConcat(BuilderLayers)
2144     Выходит из ближайшего цикла или switch — break;
2147   Ветка EType::OrInclusive
2149     Объявляет — const FSchemaOrInclusiveParameters Parameters = Schema.GetOrInclusive(SchemaElement);
2151     Объявляет — TArray<NNE::RuntimeBasic::FModelBuilderElement, TInlineAllocator<8>> BuilderLayers;
2152     Вызывает BuilderLayers.Reserve(Parameters.Elements.Num() + 1)
2153     Перебор — for (const FSchemaElement SubElement : Parameters.Elements)
2155       Объявляет — NNE::RuntimeBasic::FModelBuilderElement BuilderSubElement;
2156       Вызывает MakeDecoderNetworkModelBuilderElementFromSchema(BuilderSubElement, Builder, Schema, SubElement, NetworkSettings)
2157       Вызывает BuilderLayers.Emplace(BuilderSubElement)
2160     Объявляет — TArray<float, TInlineAllocator<16>> LogPriorProbabilities;
2161     Вызывает LogPriorProbabilities.Append(Parameters.PriorProbabilities)
2162     Цикл — for (int32 Idx = 0; Idx < Parameters.PriorProbabilities.Num(); Idx++)
2164       Записывает в LogPriorProbabilities[Idx] значение Private::Logit(LogPriorProbabilities[Idx])
2167     Вызывает BuilderLayers.Emplace(Builder.MakeDenormalize( LogPriorProbabilities.Num(), Builder.MakeValuesCopy(LogPriorProbabilities), Builder.MakeValuesOne(LogPriorProbabilities.Num())))
2172     Записывает в OutElement значение Builder.MakeConcat(BuilderLayers)
2173     Выходит из ближайшего цикла или switch — break;
2176   Ветка EType::Array
2178     Объявляет — const FSchemaArrayParameters Parameters = Schema.GetArray(SchemaElement);
2180     Объявляет — NNE::RuntimeBasic::FModelBuilderElement BuilderSubElement;
2181     Вызывает MakeDecoderNetworkModelBuilderElementFromSchema(BuilderSubElement, Builder, Schema, Parameters.Element, NetworkSettings)
2182     Записывает в OutElement значение Builder.MakeArray(Parameters.Num, BuilderSubElement)
2183     Выходит из ближайшего цикла или switch — break;
2186   Ветка EType::Encoding
2188     Объявляет — const FSchemaEncodingParameters Parameters = Schema.GetEncoding(SchemaElement);
2190     Объявляет — const int32 SubElementEncodedSize = Schema.GetEncodedVectorSize(Parameters.Element);
2192     Объявляет — NNE::RuntimeBasic::FModelBuilderElement BuilderSubElement;
2193     Вызывает MakeDecoderNetworkModelBuilderElementFromSchema(BuilderSubElement, Builder, Schema, Parameters.Element, NetworkSettings)
2195     Объявляет — NNE::RuntimeBasic::FModelBuilder::FLinearLayerSettings LinearLayerSettings;
2196     Записывает в LinearLayerSettings.Type значение NetworkSettings.bUseCompressedLinearLayers ? NNE::RuntimeBasic::FModelBuilder::ELinearLayerType::Compressed : NNE::RuntimeBasic::FModelBuilder::ELinearLayerType::Normal
2200     Выбор ветви — switch (NetworkSettings.WeightInitialization)
2202       Ветка EWeightInitialization::KaimingGaussian
2202         Записывает в LinearLayerSettings.WeightInitializationSettings.Type значение NNE::RuntimeBasic::FModelBuilder::EWeightInitializationType::KaimingGaussian
2203         Выходит из ближайшего цикла или switch — break;
2204       Ветка EWeightInitialization::KaimingUniform
2204         Записывает в LinearLayerSettings.WeightInitializationSettings.Type значение NNE::RuntimeBasic::FModelBuilder::EWeightInitializationType::KaimingUniform
2205         Выходит из ближайшего цикла или switch — break;
2206       Ветка default
2206         Вызывает checkNoEntry()
2209     Записывает в OutElement значение Builder.MakeSequence({ Builder.MakeActivation(Parameters.EncodingSize, Private::GetNNEActivationFunction(Parameters.ActivationFunction)), Builder.MakeMLP( Parameters.EncodingSize, SubElementEncodedSize, Parameters.EncodingSize, Parameters.LayerNum + 1, // Add 1 to account for input layer Private::GetNNEActivationFunction(Parameters.ActivationFunction), false, LinearLayerSettings), BuilderSubElement, })
2222     Выходит из ближайшего цикла или switch — break;
2225   Ветка default
2227     Вызывает checkNoEntry()
2231 Вызывает checkf(OutElement.GetInputSize() == Schema.GetEncodedVectorSize(SchemaElement), TEXT("Decoder Network Input unexpected size. Got %i, expected %i according to Schema."), OutElement.GetInputSize(), Schema.GetEncodedVectorSize(SchemaElement))
2235 Вызывает checkf(OutElement.GetOutputSize() == Schema.GetActionDistributionVectorSize(SchemaElement), TEXT("Decoder Network Output unexpected size. Got %i, expected %i according to Schema."), OutElement.GetOutputSize(), Schema.GetActionDistributionVectorSize(SchemaElement))
```

<a id="sym-253924"></a>

## UE::Learning::Action::GenerateDecoderNetworkFileDataFromSchema

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 2240 · function

```
void UE::Learning::Action::GenerateDecoderNetworkFileDataFromSchema(TArray<uint8> & OutFileData,uint32 & OutInputSize,uint32 & OutOutputSize,const FSchema & Schema,const FSchemaElement SchemaElement,const FNetworkSettings & NetworkSettings,const uint32 Seed)
```

AST · строки 2240–2255

```
2249 Вызывает check(Schema.IsValid(SchemaElement))
2251 Объявляет — NNE::RuntimeBasic::FModelBuilder Builder(Seed);
2252 Объявляет — NNE::RuntimeBasic::FModelBuilderElement Element;
2253 Вызывает MakeDecoderNetworkModelBuilderElementFromSchema(Element, Builder, Schema, SchemaElement, NetworkSettings)
2254 Вызывает Builder.WriteFileDataAndReset(OutFileData, OutInputSize, OutOutputSize, Element)
```

<a id="sym-253925"></a>

## UE::Learning::Action::SampleVectorFromDistributionVector

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 2257 · function

```
void UE::Learning::Action::SampleVectorFromDistributionVector(uint32 & InOutRandomState,TLearningArrayView<1,float> OutActionVector,const TLearningArrayView<1,const float> ActionDistributionVector,const TLearningArrayView<1,const float> ActionModifierVector,const FSchema & Schema,const FSchemaElement SchemaElement,const float ActionNoiseScale)
```

AST · строки 2257–2702

```
2266 Вызывает check(Schema.IsValid(SchemaElement))
2268 Объявляет — const EType SchemaElementType = Schema.GetType(SchemaElement);
2270 Выбор ветви — switch (SchemaElementType)
2272   Ветка EType::Null
2272     Выходит из ближайшего цикла или switch — break;
2274   Ветка EType::Continuous
2276     Объявляет — const int32 ValueNum = Schema.GetContinuous(SchemaElement).Num;
2277     Вызывает check(ValueNum == OutActionVector.Num())
2278     Вызывает check(ValueNum * 2 == ActionDistributionVector.Num())
2279     Вызывает check(1 + ValueNum * 2 == ActionModifierVector.Num())
2281     Если (ActionModifierVector[0])
2283       Объявляет — TLearningArray<1, bool, TInlineAllocator<32>> Masked;
2284       Вызывает Masked.SetNumUninitialized({ ValueNum })
2285       Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
2287         Записывает в Masked[ValueIdx] значение ActionModifierVector[1 + ValueIdx] == 1.0f
2290       Вызывает Random::SampleDistributionIndependantNormalMasked( OutActionVector, InOutRandomState, ActionDistributionVector.Slice(0, ValueNum), ActionDistributionVector.Slice(ValueNum, ValueNum), Masked, ActionModifierVector.Slice(1 + ValueNum, ValueNum), ActionNoiseScale)
2299     Иначе
2301       Вызывает Random::SampleDistributionIndependantNormal( OutActionVector, InOutRandomState, ActionDistributionVector.Slice(0, ValueNum), ActionDistributionVector.Slice(ValueNum, ValueNum), ActionNoiseScale)
2309     Выходит из ближайшего цикла или switch — break;
2312   Ветка EType::DiscreteExclusive
2314     Объявляет — const int32 ValueNum = Schema.GetDiscreteExclusive(SchemaElement).Num;
2315     Вызывает check(ValueNum == OutActionVector.Num())
2316     Вызывает check(ValueNum == ActionDistributionVector.Num())
2317     Вызывает check(1 + ValueNum == ActionModifierVector.Num())
2319     Если (ActionModifierVector[0])
2321       Объявляет — TLearningArray<1, bool, TInlineAllocator<32>> Masked;
2322       Вызывает Masked.SetNumUninitialized({ ValueNum })
2323       Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
2325         Записывает в Masked[ValueIdx] значение ActionModifierVector[1 + ValueIdx] == 1.0f
2327       Вызывает check(Private::CheckExclusiveMaskValid(Masked))
2329       Вызывает Random::SampleDistributionMultinoulliMasked( OutActionVector, InOutRandomState, ActionDistributionVector, Masked, ActionNoiseScale)
2336     Иначе
2338       Вызывает Random::SampleDistributionMultinoulli( OutActionVector, InOutRandomState, ActionDistributionVector, ActionNoiseScale)
2345     Выходит из ближайшего цикла или switch — break;
2348   Ветка EType::DiscreteInclusive
2350     Объявляет — const int32 ValueNum = Schema.GetDiscreteInclusive(SchemaElement).Num;
2351     Вызывает check(ValueNum == OutActionVector.Num())
2352     Вызывает check(ValueNum == ActionDistributionVector.Num())
2353     Вызывает check(1 + ValueNum == ActionModifierVector.Num())
2355     Если (ActionModifierVector[0])
2357       Объявляет — TLearningArray<1, bool, TInlineAllocator<32>> Masked;
2358       Вызывает Masked.SetNumUninitialized({ ValueNum })
2359       Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
2361         Записывает в Masked[ValueIdx] значение ActionModifierVector[1 + ValueIdx] == 1.0f
2364       Вызывает Random::SampleDistributionBernoulliMasked( OutActionVector, InOutRandomState, ActionDistributionVector, Masked, ActionNoiseScale)
2371     Иначе
2373       Вызывает Random::SampleDistributionBernoulli( OutActionVector, InOutRandomState, ActionDistributionVector, ActionNoiseScale)
2380     Выходит из ближайшего цикла или switch — break;
2383   Ветка EType::NamedDiscreteExclusive
2385     Объявляет — const int32 ValueNum = Schema.GetNamedDiscreteExclusive(SchemaElement).ElementNames.Num();
2386     Вызывает check(ValueNum == OutActionVector.Num())
2387     Вызывает check(ValueNum == ActionDistributionVector.Num())
2388     Вызывает check(1 + ValueNum == ActionModifierVector.Num())
2390     Если (ActionModifierVector[0])
2392       Объявляет — TLearningArray<1, bool, TInlineAllocator<32>> Masked;
2393       Вызывает Masked.SetNumUninitialized({ ValueNum })
2394       Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
2396         Записывает в Masked[ValueIdx] значение ActionModifierVector[1 + ValueIdx] == 1.0f
2398       Вызывает check(Private::CheckExclusiveMaskValid(Masked))
2400       Вызывает Random::SampleDistributionMultinoulliMasked( OutActionVector, InOutRandomState, ActionDistributionVector, Masked, ActionNoiseScale)
2407     Иначе
2409       Вызывает Random::SampleDistributionMultinoulli( OutActionVector, InOutRandomState, ActionDistributionVector, ActionNoiseScale)
2416     Выходит из ближайшего цикла или switch — break;
2419   Ветка EType::NamedDiscreteInclusive
2421     Объявляет — const int32 ValueNum = Schema.GetNamedDiscreteInclusive(SchemaElement).ElementNames.Num();
2422     Вызывает check(ValueNum == OutActionVector.Num())
2423     Вызывает check(ValueNum == ActionDistributionVector.Num())
2424     Вызывает check(1 + ValueNum == ActionModifierVector.Num())
2426     Если (ActionModifierVector[0])
2428       Объявляет — TLearningArray<1, bool, TInlineAllocator<32>> Masked;
2429       Вызывает Masked.SetNumUninitialized({ ValueNum })
2430       Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
2432         Записывает в Masked[ValueIdx] значение ActionModifierVector[1 + ValueIdx] == 1.0f
2435       Вызывает Random::SampleDistributionBernoulliMasked( OutActionVector, InOutRandomState, ActionDistributionVector, Masked, ActionNoiseScale)
2442     Иначе
2444       Вызывает Random::SampleDistributionBernoulli( OutActionVector, InOutRandomState, ActionDistributionVector, ActionNoiseScale)
2451     Выходит из ближайшего цикла или switch — break;
2454   Ветка EType::And
2456     Объявляет — const FSchemaAndParameters Parameters = Schema.GetAnd(SchemaElement);
2458     Объявляет — int32 SubElementActionVectorOffset = 0;
2459     Объявляет — int32 SubElementActionDistributionVectorOffset = 0;
2460     Объявляет — int32 SubElementActionModifierVectorOffset = 1;
2462     Перебор — for (const FSchemaElement SubElement : Parameters.Elements)
2464       Объявляет — const int32 SubElementActionVectorSize = Schema.GetActionVectorSize(SubElement);
2465       Объявляет — const int32 SubElementActionDistributionVectorSize = Schema.GetActionDistributionVectorSize(SubElement);
2466       Объявляет — const int32 SubElementActionModifierVectorSize = Schema.GetActionModifierVectorSize(SubElement);
2468       Вызывает SampleVectorFromDistributionVector( InOutRandomState, OutActionVector.Slice(SubElementActionVectorOffset, SubElementActionVectorSize), ActionDistributionVector.Slice(SubElementActionDistributionVectorOffset, SubElementActionDistributionVectorSize), ActionModifierVector.Slice(SubElementActionModifierVectorOffset, SubElementActionModifierVectorSize), Schema, SubElement, ActionNoiseScale)
2477       Обновляет SubElementActionVectorOffset операцией += с SubElementActionVectorSize
2478       Обновляет SubElementActionDistributionVectorOffset операцией += с SubElementActionDistributionVectorSize
2479       Обновляет SubElementActionModifierVectorOffset операцией += с SubElementActionModifierVectorSize
2482     Вызывает check(SubElementActionVectorOffset == OutActionVector.Num())
2483     Вызывает check(SubElementActionDistributionVectorOffset == ActionDistributionVector.Num())
2484     Вызывает check(SubElementActionModifierVectorOffset == ActionModifierVector.Num())
2486     Выходит из ближайшего цикла или switch — break;
2489   Ветка EType::OrExclusive
2491     Объявляет — const FSchemaOrExclusiveParameters Parameters = Schema.GetOrExclusive(SchemaElement);
2493     Объявляет — const int32 SubElementActionVectorMax = Private::GetMaxActionVectorSize(Schema, Parameters.Elements);
2494     Объявляет — const int32 SubElementActionDistributionVectorTotal = Private::GetTotalActionDistributionVectorSize(Schema, Parameters.Elements);
2495     Объявляет — const int32 SubElementActionModifierVectorTotal = Private::GetTotalActionModifierVectorSize(Schema, Parameters.Elements);
2496     Объявляет — const int32 ElementNum = Parameters.Elements.Num();
2498     Вызывает check(SubElementActionVectorMax + ElementNum == OutActionVector.Num())
2499     Вызывает check(SubElementActionDistributionVectorTotal + ElementNum == ActionDistributionVector.Num())
2500     Вызывает check(1 + ElementNum + SubElementActionModifierVectorTotal == ActionModifierVector.Num())
2503     Вызывает Array::Zero(OutActionVector.Slice(0, SubElementActionVectorMax))
2505     Если (ActionModifierVector[0])
2507       Объявляет — TLearningArray<1, bool, TInlineAllocator<32>> Masked;
2508       Вызывает Masked.SetNumUninitialized({ ElementNum })
2509       Цикл — for (int32 ElementIdx = 0; ElementIdx < ElementNum; ElementIdx++)
2511         Записывает в Masked[ElementIdx] значение ActionModifierVector[1 + ElementIdx] == 1.0f
2513       Вызывает check(Private::CheckExclusiveMaskValid(Masked))
2516       Вызывает Random::SampleDistributionMultinoulliMasked( OutActionVector.Slice(SubElementActionVectorMax, ElementNum), InOutRandomState, ActionDistributionVector.Slice(SubElementActionDistributionVectorTotal, ElementNum), Masked, ActionNoiseScale)
2523     Иначе
2526       Вызывает Random::SampleDistributionMultinoulli( OutActionVector.Slice(SubElementActionVectorMax, ElementNum), InOutRandomState, ActionDistributionVector.Slice(SubElementActionDistributionVectorTotal, ElementNum), ActionNoiseScale)
2533     Объявляет — int32 SubElementsSampled = 0;
2534     Объявляет — int32 SubElementActionDistributionVectorOffset = 0;
2535     Объявляет — int32 SubElementActionModifierVectorOffset = 1 + ElementNum;
2537     Цикл — for (int32 SubElementIdx = 0; SubElementIdx < ElementNum; SubElementIdx++)
2539       Объявляет — const FSchemaElement SubElement = Parameters.Elements[SubElementIdx];
2540       Объявляет — const int32 SubElementActionVectorSize = Schema.GetActionVectorSize(SubElement);
2541       Объявляет — const int32 SubElementActionDistributionVectorSize = Schema.GetActionDistributionVectorSize(SubElement);
2542       Объявляет — const int32 SubElementActionModifierVectorSize = Schema.GetActionModifierVectorSize(SubElement);
2544       Вызывает check(SubElementActionVectorSize <= SubElementActionVectorMax)
2546       Если (OutActionVector[SubElementActionVectorMax + SubElementIdx])
2549         Вызывает SampleVectorFromDistributionVector( InOutRandomState, OutActionVector.Slice(0, SubElementActionVectorSize), ActionDistributionVector.Slice(SubElementActionDistributionVectorOffset, SubElementActionDistributionVectorSize), ActionModifierVector.Slice(SubElementActionModifierVectorOffset, SubElementActionModifierVectorSize), Schema, SubElement, ActionNoiseScale)
2558         Операция — SubElementsSampled++
2561       Обновляет SubElementActionDistributionVectorOffset операцией += с SubElementActionDistributionVectorSize
2562       Обновляет SubElementActionModifierVectorOffset операцией += с SubElementActionModifierVectorSize
2565     Вызывает check(SubElementsSampled == 1)
2566     Вызывает check(SubElementActionDistributionVectorOffset == SubElementActionDistributionVectorTotal)
2567     Вызывает check(SubElementActionModifierVectorOffset == 1 + ElementNum + SubElementActionModifierVectorTotal)
2569     Выходит из ближайшего цикла или switch — break;
2572   Ветка EType::OrInclusive
2574     Объявляет — const FSchemaOrInclusiveParameters Parameters = Schema.GetOrInclusive(SchemaElement);
2576     Объявляет — const int32 SubElementActionVectorTotal = Private::GetTotalActionVectorSize(Schema, Parameters.Elements);
2577     Объявляет — const int32 SubElementActionDistributionVectorTotal = Private::GetTotalActionDistributionVectorSize(Schema, Parameters.Elements);
2578     Объявляет — const int32 SubElementActionModifierVectorTotal = Private::GetTotalActionModifierVectorSize(Schema, Parameters.Elements);
2579     Объявляет — const int32 ElementNum = Parameters.Elements.Num();
2581     Вызывает check(SubElementActionVectorTotal + ElementNum == OutActionVector.Num())
2582     Вызывает check(SubElementActionDistributionVectorTotal + ElementNum == ActionDistributionVector.Num())
2583     Вызывает check(1 + ElementNum + SubElementActionModifierVectorTotal == ActionModifierVector.Num())
2586     Вызывает Array::Zero(OutActionVector.Slice(0, SubElementActionVectorTotal))
2588     Если (ActionModifierVector[0])
2590       Объявляет — TLearningArray<1, bool, TInlineAllocator<32>> Masked;
2591       Вызывает Masked.SetNumUninitialized({ ElementNum })
2592       Цикл — for (int32 ElementIdx = 0; ElementIdx < ElementNum; ElementIdx++)
2594         Записывает в Masked[ElementIdx] значение ActionModifierVector[1 + ElementIdx] == 1.0f
2598       Вызывает Random::SampleDistributionBernoulliMasked( OutActionVector.Slice(SubElementActionVectorTotal, ElementNum), InOutRandomState, ActionDistributionVector.Slice(SubElementActionDistributionVectorTotal, ElementNum), Masked, ActionNoiseScale)
2605     Иначе
2608       Вызывает Random::SampleDistributionBernoulli( OutActionVector.Slice(SubElementActionVectorTotal, ElementNum), InOutRandomState, ActionDistributionVector.Slice(SubElementActionDistributionVectorTotal, ElementNum), ActionNoiseScale)
2615     Объявляет — int32 SubElementActionVectorOffset = 0;
2616     Объявляет — int32 SubElementActionDistributionVectorOffset = 0;
2617     Объявляет — int32 SubElementActionModifierVectorOffset = 1 + ElementNum;
2619     Цикл — for (int32 SubElementIdx = 0; SubElementIdx < ElementNum; SubElementIdx++)
2621       Объявляет — const FSchemaElement SubElement = Parameters.Elements[SubElementIdx];
2622       Объявляет — const int32 SubElementActionVectorSize = Schema.GetActionVectorSize(SubElement);
2623       Объявляет — const int32 SubElementActionDistributionVectorSize = Schema.GetActionDistributionVectorSize(SubElement);
2624       Объявляет — const int32 SubElementActionModifierVectorSize = Schema.GetActionModifierVectorSize(SubElement);
2626       Если (OutActionVector[SubElementActionVectorTotal + SubElementIdx])
2629         Вызывает SampleVectorFromDistributionVector( InOutRandomState, OutActionVector.Slice(SubElementActionVectorOffset, SubElementActionVectorSize), ActionDistributionVector.Slice(SubElementActionDistributionVectorOffset, SubElementActionDistributionVectorSize), ActionModifierVector.Slice(SubElementActionModifierVectorOffset, SubElementActionModifierVectorSize), Schema, SubElement, ActionNoiseScale)
2639       Обновляет SubElementActionVectorOffset операцией += с SubElementActionVectorSize
2640       Обновляет SubElementActionDistributionVectorOffset операцией += с SubElementActionDistributionVectorSize
2641       Обновляет SubElementActionModifierVectorOffset операцией += с SubElementActionModifierVectorSize
2644     Вызывает check(SubElementActionVectorOffset == SubElementActionVectorTotal)
2645     Вызывает check(SubElementActionDistributionVectorOffset == SubElementActionDistributionVectorTotal)
2646     Вызывает check(SubElementActionModifierVectorOffset == 1 + ElementNum + SubElementActionModifierVectorTotal)
2648     Выходит из ближайшего цикла или switch — break;
2651   Ветка EType::Array
2653     Объявляет — const FSchemaArrayParameters Parameters = Schema.GetArray(SchemaElement);
2655     Объявляет — const int32 SubElementActionVectorSize = Schema.GetActionVectorSize(Parameters.Element);
2656     Объявляет — const int32 SubElementActionDistributionVectorSize = Schema.GetActionDistributionVectorSize(Parameters.Element);
2657     Объявляет — const int32 SubElementActionModifierVectorSize = Schema.GetActionModifierVectorSize(Parameters.Element);
2659     Вызывает check(SubElementActionVectorSize * Parameters.Num == OutActionVector.Num())
2660     Вызывает check(SubElementActionDistributionVectorSize * Parameters.Num == ActionDistributionVector.Num())
2661     Вызывает check(1 + SubElementActionModifierVectorSize * Parameters.Num == ActionModifierVector.Num())
2663     Цикл — for (int32 ElementIdx = 0; ElementIdx < Parameters.Num; ElementIdx++)
2665       Вызывает SampleVectorFromDistributionVector( InOutRandomState, OutActionVector.Slice(ElementIdx * SubElementActionVectorSize, SubElementActionVectorSize), ActionDistributionVector.Slice(ElementIdx * SubElementActionDistributionVectorSize, SubElementActionDistributionVectorSize), ActionModifierVector.Slice(1 + ElementIdx * SubElementActionModifierVectorSize, SubElementActionModifierVectorSize), Schema, Parameters.Element, ActionNoiseScale)
2675     Выходит из ближайшего цикла или switch — break;
2678   Ветка EType::Encoding
2680     Объявляет — const FSchemaEncodingParameters Parameters = Schema.GetEncoding(SchemaElement);
2681     Объявляет — const int32 SubElementActionModifierVectorSize = Schema.GetActionModifierVectorSize(Parameters.Element);
2683     Вызывает SampleVectorFromDistributionVector( InOutRandomState, OutActionVector, ActionDistributionVector, ActionModifierVector.Slice(1, SubElementActionModifierVectorSize), Schema, Parameters.Element, ActionNoiseScale)
2692     Выходит из ближайшего цикла или switch — break;
2695   Ветка default
2697     Вызывает checkNoEntry()
2698     Завершает вызов без значения
```

<a id="sym-253926"></a>

## UE::Learning::Action::SetVectorFromObject

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 2704 · function

```
void UE::Learning::Action::SetVectorFromObject(TLearningArrayView<1,float> OutActionVector,const FSchema & Schema,const FSchemaElement SchemaElement,const FObject & Object,const FObjectElement ObjectElement)
```

AST · строки 2704–2976

```
2711 Вызывает check(Schema.IsValid(SchemaElement))
2712 Вызывает check(Object.IsValid(ObjectElement))
2713 Вызывает check(OutActionVector.Num() == Schema.GetActionVectorSize(SchemaElement))
2717 Объявляет — const EType SchemaElementType = Schema.GetType(SchemaElement);
2718 Объявляет — const EType ObjectElementType = Object.GetType(ObjectElement);
2719 Вызывает check(ObjectElementType == SchemaElementType)
2723 Вызывает Array::Zero(OutActionVector)
2727 Выбор ветви — switch (SchemaElementType)
2730   Ветка EType::Null
2730     Завершает вызов без значения
2732   Ветка EType::Continuous
2736     Объявляет — const FSchemaContinuousParameters SchemaParameters = Schema.GetContinuous(SchemaElement);
2738     Объявляет — TArrayView<const float> ActionValues = Object.GetContinuous(ObjectElement).Values;
2739     Вызывает check(Schema.GetActionVectorSize(SchemaElement) == ActionValues.Num())
2740     Вызывает check(Schema.GetActionVectorSize(SchemaElement) == OutActionVector.Num())
2741     Вызывает check(Schema.GetActionVectorSize(SchemaElement) == SchemaParameters.Num)
2745     Объявляет — const int32 ValueNum = SchemaParameters.Num;
2747     Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
2749       Объявляет — float Value = ActionValues[ValueIdx];
2750       Если (SchemaParameters.NormalizationOption == ENormalization::Manual)
2752         Обновляет Value операцией -= с SchemaParameters.Offsets[ValueIdx]
2753         Объявляет — const float StdDev = FMath::Max(SchemaParameters.Scales[ValueIdx], UE_SMALL_NUMBER);
2754         Обновляет Value операцией /= с StdDev
2756       Записывает в OutActionVector[ValueIdx] значение Value
2759     Завершает вызов без значения
2762   Ветка EType::DiscreteExclusive
2764     Объявляет — const int32 ActionValue = Object.GetDiscreteExclusive(ObjectElement).DiscreteIndex;
2765     Вызывает check(Schema.GetActionVectorSize(SchemaElement) > ActionValue && ActionValue >= 0)
2766     Вызывает check(Schema.GetActionVectorSize(SchemaElement) == OutActionVector.Num())
2770     Записывает в OutActionVector[ActionValue] значение 1.0f
2771     Завершает вызов без значения
2774   Ветка EType::DiscreteInclusive
2776     Объявляет — const TArrayView<const int32> ActionValues = Object.GetDiscreteInclusive(ObjectElement).DiscreteIndices;
2777     Вызывает check(Schema.GetActionVectorSize(SchemaElement) >= ActionValues.Num())
2778     Вызывает check(Schema.GetActionVectorSize(SchemaElement) == OutActionVector.Num())
2782     Цикл — for (int32 ActionValueIdx = 0; ActionValueIdx < ActionValues.Num(); ActionValueIdx++)
2784       Вызывает check(Schema.GetActionVectorSize(SchemaElement) > ActionValues[ActionValueIdx] && ActionValues[ActionValueIdx] >= 0)
2785       Записывает в OutActionVector[ActionValues[ActionValueIdx]] значение 1.0f
2788     Завершает вызов без значения
2791   Ветка EType::NamedDiscreteExclusive
2793     Объявляет — const TArrayView<const FName> SchemaNames = Schema.GetNamedDiscreteExclusive(SchemaElement).ElementNames;
2794     Объявляет — const FName ActionValue = Object.GetNamedDiscreteExclusive(ObjectElement).ElementName;
2795     Вызывает check(Schema.GetActionVectorSize(SchemaElement) == OutActionVector.Num())
2798     Объявляет — const int32 ActionIndex = SchemaNames.Find(ActionValue);
2799     Вызывает check(ActionIndex != INDEX_NONE)
2800     Записывает в OutActionVector[ActionIndex] значение 1.0f
2801     Завершает вызов без значения
2804   Ветка EType::NamedDiscreteInclusive
2806     Объявляет — const TArrayView<const FName> SchemaNames = Schema.GetNamedDiscreteInclusive(SchemaElement).ElementNames;
2807     Объявляет — const TArrayView<const FName> ActionValues = Object.GetNamedDiscreteInclusive(ObjectElement).ElementNames;
2808     Вызывает check(Schema.GetActionVectorSize(SchemaElement) >= ActionValues.Num())
2809     Вызывает check(Schema.GetActionVectorSize(SchemaElement) == OutActionVector.Num())
2812     Цикл — for (int32 ActionValueIdx = 0; ActionValueIdx < ActionValues.Num(); ActionValueIdx++)
2814       Объявляет — const int32 ActionIndex = SchemaNames.Find(ActionValues[ActionValueIdx]);
2815       Вызывает check(ActionIndex != INDEX_NONE)
2816       Записывает в OutActionVector[ActionIndex] значение 1.0f
2818     Завершает вызов без значения
2821   Ветка EType::And
2825     Объявляет — const FSchemaAndParameters SchemaParameters = Schema.GetAnd(SchemaElement);
2826     Объявляет — const FObjectAndParameters ObjectParameters = Object.GetAnd(ObjectElement);
2827     Вызывает check(SchemaParameters.Elements.Num() == ObjectParameters.Elements.Num())
2831     Объявляет — int32 SubElementOffset = 0;
2833     Цикл — for (int32 SchemaElementIdx = 0; SchemaElementIdx < SchemaParameters.Elements.Num(); SchemaElementIdx++)
2835       Объявляет — const int32 ObjectElementIndex = ObjectParameters.ElementNames.Find(SchemaParameters.ElementNames[SchemaElementIdx]);
2836       Вызывает check(ObjectElementIndex != INDEX_NONE)
2838       Объявляет — const int32 SubElementSize = Schema.GetActionVectorSize(SchemaParameters.Elements[SchemaElementIdx]);
2840       Вызывает SetVectorFromObject( OutActionVector.Slice(SubElementOffset, SubElementSize), Schema, SchemaParameters.Elements[SchemaElementIdx], Object, ObjectParameters.Elements[ObjectElementIndex])
2847       Обновляет SubElementOffset операцией += с SubElementSize
2850     Вызывает check(SubElementOffset == OutActionVector.Num())
2851     Завершает вызов без значения
2854   Ветка EType::OrExclusive
2858     Объявляет — const FSchemaOrExclusiveParameters SchemaParameters = Schema.GetOrExclusive(SchemaElement);
2859     Объявляет — const FObjectOrExclusiveParameters ObjectParameters = Object.GetOrExclusive(ObjectElement);
2861     Объявляет — const int32 SchemaElementIndex = SchemaParameters.ElementNames.Find(ObjectParameters.ElementName);
2862     Вызывает check(SchemaElementIndex != INDEX_NONE)
2866     Объявляет — const int32 SubElementSize = Schema.GetActionVectorSize(SchemaParameters.Elements[SchemaElementIndex]);
2868     Вызывает SetVectorFromObject( OutActionVector.Slice(0, SubElementSize), Schema, SchemaParameters.Elements[SchemaElementIndex], Object, ObjectParameters.Element)
2877     Объявляет — const int32 MaxSubElementSize = Private::GetMaxActionVectorSize(Schema, SchemaParameters.Elements);
2879     Записывает в OutActionVector[MaxSubElementSize + SchemaElementIndex] значение 1.0f
2881     Вызывает check(OutActionVector.Num() == MaxSubElementSize + SchemaParameters.Elements.Num())
2882     Завершает вызов без значения
2885   Ветка EType::OrInclusive
2889     Объявляет — const FSchemaOrInclusiveParameters SchemaParameters = Schema.GetOrInclusive(SchemaElement);
2890     Объявляет — const FObjectOrInclusiveParameters ObjectParameters = Object.GetOrInclusive(ObjectElement);
2891     Вызывает check(ObjectParameters.Elements.Num() <= SchemaParameters.Elements.Num())
2895     Объявляет — int32 SubElementOffset = 0;
2897     Цикл — for (int32 ObjectElementIdx = 0; ObjectElementIdx < ObjectParameters.Elements.Num(); ObjectElementIdx++)
2899       Объявляет — const int32 SchemaElementIdx = SchemaParameters.ElementNames.Find(ObjectParameters.ElementNames[ObjectElementIdx]);
2900       Вызывает check(SchemaElementIdx != INDEX_NONE)
2902       Объявляет — const int32 SubElementSize = Schema.GetActionVectorSize(SchemaParameters.Elements[SchemaElementIdx]);
2904       Вызывает SetVectorFromObject( OutActionVector.Slice(SubElementOffset, SubElementSize), Schema, SchemaParameters.Elements[SchemaElementIdx], Object, ObjectParameters.Elements[ObjectElementIdx])
2911       Обновляет SubElementOffset операцией += с SubElementSize
2916     Вызывает check(SubElementOffset + SchemaParameters.Elements.Num() == OutActionVector.Num())
2918     Цикл — for (int32 ObjectElementIdx = 0; ObjectElementIdx < ObjectParameters.Elements.Num(); ObjectElementIdx++)
2920       Объявляет — const int32 SchemaElementIdx = SchemaParameters.ElementNames.Find(ObjectParameters.ElementNames[ObjectElementIdx]);
2921       Вызывает check(SchemaElementIdx != INDEX_NONE)
2923       Записывает в OutActionVector[SubElementOffset + SchemaElementIdx] значение 1.0f
2926     Завершает вызов без значения
2929   Ветка EType::Array
2933     Объявляет — const FSchemaArrayParameters SchemaParameters = Schema.GetArray(SchemaElement);
2934     Объявляет — const FObjectArrayParameters ObjectParameters = Object.GetArray(ObjectElement);
2935     Вызывает check(SchemaParameters.Num == ObjectParameters.Elements.Num())
2939     Объявляет — const int32 SubElementSize = Schema.GetActionVectorSize(SchemaParameters.Element);
2941     Цикл — for (int32 ElementIdx = 0; ElementIdx < SchemaParameters.Num; ElementIdx++)
2943       Вызывает SetVectorFromObject( OutActionVector.Slice(ElementIdx * SubElementSize, SubElementSize), Schema, SchemaParameters.Element, Object, ObjectParameters.Elements[ElementIdx])
2951     Завершает вызов без значения
2954   Ветка EType::Encoding
2956     Объявляет — const FSchemaEncodingParameters SchemaParameters = Schema.GetEncoding(SchemaElement);
2957     Объявляет — const FObjectEncodingParameters ObjectParameters = Object.GetEncoding(ObjectElement);
2959     Вызывает SetVectorFromObject( OutActionVector, Schema, SchemaParameters.Element, Object, ObjectParameters.Element)
2966     Завершает вызов без значения
2969   Ветка default
2971     Вызывает checkNoEntry()
2972     Завершает вызов без значения
```

<a id="sym-253927"></a>

## UE::Learning::Action::GetObjectFromVector

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 2978 · function

```
void UE::Learning::Action::GetObjectFromVector(FObject & OutObject,FObjectElement & OutObjectElement,const FSchema & Schema,const FSchemaElement SchemaElement,const TLearningArrayView<1,const float> ActionVector)
```

AST · строки 2978–3276

```
2985 Вызывает check(Schema.IsValid(SchemaElement))
2989 Объявляет — const EType SchemaElementType = Schema.GetType(SchemaElement);
2990 Объявляет — const FName SchemaElementTag = Schema.GetTag(SchemaElement);
2994 Объявляет — const int32 ActionVectorSize = ActionVector.Num();
2995 Вызывает check(ActionVectorSize == Schema.GetActionVectorSize(SchemaElement))
2999 Выбор ветви — switch (SchemaElementType)
3002   Ветка EType::Null
3004     Записывает в OutObjectElement значение OutObject.CreateNull(SchemaElementTag)
3005     Завершает вызов без значения
3008   Ветка EType::Continuous
3010     Объявляет — const FSchemaContinuousParameters SchemaParameters = Schema.GetContinuous(SchemaElement);
3011     Вызывает check(ActionVectorSize == SchemaParameters.Num)
3013     Объявляет — const int32 ValueNum = SchemaParameters.Num;
3015     Объявляет — TLearningArray<1, float, TInlineAllocator<32>> ActionValues;
3016     Вызывает ActionValues.SetNumUninitialized({ ValueNum })
3018     Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
3020       Объявляет — float Value = ActionVector[ValueIdx];
3022       Если (SchemaParameters.NormalizationOption == ENormalization::Manual)
3024         Объявляет — const float StdDev = FMath::Max(SchemaParameters.Scales[ValueIdx], UE_SMALL_NUMBER);
3025         Обновляет Value операцией *= с StdDev
3026         Обновляет Value операцией += с SchemaParameters.Offsets[ValueIdx]
3028       Записывает в ActionValues[ValueIdx] значение Value
3032     Записывает в OutObjectElement значение OutObject.CreateContinuous({ MakeArrayView(ActionValues.GetData(), ActionValues.Num()) }, SchemaElementTag)
3033     Завершает вызов без значения
3036   Ветка EType::DiscreteExclusive
3038     Вызывает check(ActionVectorSize == Schema.GetDiscreteExclusive(SchemaElement).Num)
3041     Объявляет — int32 ExclusiveIndex = INDEX_NONE;
3042     Цикл — for (int32 Idx = 0; Idx < ActionVectorSize; Idx++)
3044       Вызывает check(ActionVector[Idx] == 0.0f || ActionVector[Idx] == 1.0f)
3045       Если (ActionVector[Idx])
3047         Записывает в ExclusiveIndex значение Idx
3048         Выходит из ближайшего цикла или switch — break;
3051     Вызывает check(ExclusiveIndex != INDEX_NONE)
3053     Записывает в OutObjectElement значение OutObject.CreateDiscreteExclusive({ ExclusiveIndex }, SchemaElementTag)
3054     Завершает вызов без значения
3057   Ветка EType::DiscreteInclusive
3059     Вызывает check(ActionVectorSize == Schema.GetDiscreteInclusive(SchemaElement).Num)
3062     Объявляет — TArray<int32, TInlineAllocator<8>> InclusiveIndices;
3063     Вызывает InclusiveIndices.Reserve(ActionVectorSize)
3064     Цикл — for (int32 Idx = 0; Idx < ActionVectorSize; Idx++)
3066       Вызывает check(ActionVector[Idx] == 0.0f || ActionVector[Idx] == 1.0f)
3067       Если (ActionVector[Idx])
3069         Вызывает InclusiveIndices.Add(Idx)
3073     Записывает в OutObjectElement значение OutObject.CreateDiscreteInclusive({ InclusiveIndices }, SchemaElementTag)
3074     Завершает вызов без значения
3077   Ветка EType::NamedDiscreteExclusive
3079     Объявляет — const TArrayView<const FName> SchemaNames = Schema.GetNamedDiscreteExclusive(SchemaElement).ElementNames;
3080     Вызывает check(ActionVectorSize == Schema.GetNamedDiscreteExclusive(SchemaElement).ElementNames.Num())
3083     Объявляет — FName ExclusiveName = NAME_None;
3084     Цикл — for (int32 Idx = 0; Idx < ActionVectorSize; Idx++)
3086       Вызывает check(ActionVector[Idx] == 0.0f || ActionVector[Idx] == 1.0f)
3087       Если (ActionVector[Idx])
3089         Записывает в ExclusiveName значение SchemaNames[Idx]
3090         Выходит из ближайшего цикла или switch — break;
3093     Вызывает check(ExclusiveName != NAME_None)
3095     Записывает в OutObjectElement значение OutObject.CreateNamedDiscreteExclusive({ ExclusiveName }, SchemaElementTag)
3096     Завершает вызов без значения
3099   Ветка EType::NamedDiscreteInclusive
3101     Объявляет — const TArrayView<const FName> SchemaNames = Schema.GetNamedDiscreteInclusive(SchemaElement).ElementNames;
3102     Вызывает check(ActionVectorSize == Schema.GetNamedDiscreteInclusive(SchemaElement).ElementNames.Num())
3105     Объявляет — TArray<FName, TInlineAllocator<8>> InclusiveNames;
3106     Вызывает InclusiveNames.Reserve(ActionVectorSize)
3107     Цикл — for (int32 Idx = 0; Idx < ActionVectorSize; Idx++)
3109       Вызывает check(ActionVector[Idx] == 0.0f || ActionVector[Idx] == 1.0f)
3110       Если (ActionVector[Idx])
3112         Вызывает InclusiveNames.Add(SchemaNames[Idx])
3116     Записывает в OutObjectElement значение OutObject.CreateNamedDiscreteInclusive({ InclusiveNames }, SchemaElementTag)
3117     Завершает вызов без значения
3120   Ветка EType::And
3122     Объявляет — const FSchemaAndParameters Parameters = Schema.GetAnd(SchemaElement);
3126     Объявляет — TArray<FObjectElement, TInlineAllocator<8>> SubElements;
3127     Вызывает SubElements.SetNumUninitialized(Parameters.Elements.Num())
3129     Объявляет — int32 SubElementOffset = 0;
3130     Цикл — for (int32 SchemaElementIdx = 0; SchemaElementIdx < Parameters.Elements.Num(); SchemaElementIdx++)
3132       Объявляет — const int32 SubElementSize = Schema.GetActionVectorSize(Parameters.Elements[SchemaElementIdx]);
3134       Вызывает GetObjectFromVector( OutObject, SubElements[SchemaElementIdx], Schema, Parameters.Elements[SchemaElementIdx], ActionVector.Slice(SubElementOffset, SubElementSize))
3141       Обновляет SubElementOffset операцией += с SubElementSize
3143     Вызывает check(SubElementOffset == ActionVectorSize)
3145     Записывает в OutObjectElement значение OutObject.CreateAnd({ Parameters.ElementNames, SubElements }, SchemaElementTag)
3146     Завершает вызов без значения
3149   Ветка EType::OrExclusive
3151     Объявляет — const FSchemaOrExclusiveParameters Parameters = Schema.GetOrExclusive(SchemaElement);
3155     Объявляет — const int32 MaxSubElementSize = Private::GetMaxActionVectorSize(Schema, Parameters.Elements);
3157     Объявляет — int32 SchemaElementIndex = INDEX_NONE;
3158     Цикл — for (int32 SubElementIdx = 0; SubElementIdx < Parameters.Elements.Num(); SubElementIdx++)
3160       Вызывает check(ActionVector[MaxSubElementSize + SubElementIdx] == 0.0f || ActionVector[MaxSubElementSize + SubElementIdx] == 1.0f)
3161       Если (ActionVector[MaxSubElementSize + SubElementIdx])
3163         Записывает в SchemaElementIndex значение SubElementIdx
3164         Выходит из ближайшего цикла или switch — break;
3167     Вызывает check(SchemaElementIndex != INDEX_NONE)
3171     Объявляет — const int32 SubElementSize = Schema.GetActionVectorSize(Parameters.Elements[SchemaElementIndex]);
3173     Объявляет — FObjectElement SubElement;
3174     Вызывает GetObjectFromVector( OutObject, SubElement, Schema, Parameters.Elements[SchemaElementIndex], ActionVector.Slice(0, SubElementSize))
3181     Записывает в OutObjectElement значение OutObject.CreateOrExclusive({ Parameters.ElementNames[SchemaElementIndex], SubElement }, SchemaElementTag)
3182     Завершает вызов без значения
3185   Ветка EType::OrInclusive
3187     Объявляет — const FSchemaOrInclusiveParameters Parameters = Schema.GetOrInclusive(SchemaElement);
3191     Объявляет — const int32 TotalSubElementSize = Private::GetTotalActionVectorSize(Schema, Parameters.Elements);
3195     Объявляет — TArray<FName, TInlineAllocator<8>> SubElementNames;
3196     Объявляет — TArray<FObjectElement, TInlineAllocator<8>> SubElements;
3197     Вызывает SubElementNames.Reserve(Parameters.Elements.Num())
3198     Вызывает SubElements.Reserve(Parameters.Elements.Num())
3200     Объявляет — int32 SubElementOffset = 0;
3201     Цикл — for (int32 SubElementIdx = 0; SubElementIdx < Parameters.Elements.Num(); SubElementIdx++)
3203       Объявляет — const int32 SubElementSize = Schema.GetActionVectorSize(Parameters.Elements[SubElementIdx]);
3205       Вызывает check(ActionVector[TotalSubElementSize + SubElementIdx] == 0.0f || ActionVector[TotalSubElementSize + SubElementIdx] == 1.0f)
3206       Если (ActionVector[TotalSubElementSize + SubElementIdx])
3208         Объявляет — FObjectElement SubElement;
3209         Вызывает GetObjectFromVector( OutObject, SubElement, Schema, Parameters.Elements[SubElementIdx], ActionVector.Slice(SubElementOffset, SubElementSize))
3216         Вызывает SubElementNames.Add(Parameters.ElementNames[SubElementIdx])
3217         Вызывает SubElements.Add(SubElement)
3220       Обновляет SubElementOffset операцией += с SubElementSize
3222     Вызывает check(SubElementOffset + Parameters.Elements.Num() == ActionVectorSize)
3224     Записывает в OutObjectElement значение OutObject.CreateOrInclusive({ SubElementNames, SubElements }, SchemaElementTag)
3225     Завершает вызов без значения
3228   Ветка EType::Array
3230     Объявляет — const FSchemaArrayParameters Parameters = Schema.GetArray(SchemaElement);
3232     Объявляет — TArray<FObjectElement, TInlineAllocator<8>> SubElements;
3233     Вызывает SubElements.SetNumUninitialized(Parameters.Num)
3237     Объявляет — const int32 SubElementSize = Schema.GetActionVectorSize(Parameters.Element);
3239     Цикл — for (int32 ElementIdx = 0; ElementIdx < Parameters.Num; ElementIdx++)
3241       Вызывает GetObjectFromVector( OutObject, SubElements[ElementIdx], Schema, Parameters.Element, ActionVector.Slice(ElementIdx * SubElementSize, SubElementSize))
3249     Записывает в OutObjectElement значение OutObject.CreateArray({ SubElements }, SchemaElementTag)
3250     Завершает вызов без значения
3253   Ветка EType::Encoding
3255     Объявляет — const FSchemaEncodingParameters Parameters = Schema.GetEncoding(SchemaElement);
3257     Объявляет — FObjectElement SubElement;
3258     Вызывает GetObjectFromVector( OutObject, SubElement, Schema, Parameters.Element, ActionVector)
3265     Записывает в OutObjectElement значение OutObject.CreateEncoding({ SubElement }, SchemaElementTag)
3266     Завершает вызов без значения
3269   Ветка default
3271     Вызывает checkNoEntry()
3272     Записывает в OutObjectElement значение FObjectElement()
3273     Завершает вызов без значения
```

<a id="sym-253928"></a>

## UE::Learning::Action::SetVectorFromModifier

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 3278 · function

```
void UE::Learning::Action::SetVectorFromModifier(TLearningArrayView<1,float> OutActionModifierVector,const FSchema & Schema,const FSchemaElement SchemaElement,const FModifier & Modifier,const FModifierElement ModifierElement)
```

AST · строки 3278–3566

```
3285 Вызывает check(Schema.IsValid(SchemaElement))
3286 Вызывает check(Modifier.IsValid(ModifierElement))
3287 Вызывает check(OutActionModifierVector.Num() == Schema.GetActionModifierVectorSize(SchemaElement))
3291 Объявляет — const EType SchemaElementType = Schema.GetType(SchemaElement);
3292 Объявляет — const EType ModifierElementType = Modifier.GetType(ModifierElement);
3293 Вызывает check(ModifierElementType == EType::Null || ModifierElementType == SchemaElementType)
3297 Вызывает Array::Zero(OutActionModifierVector)
3299 Если (ModifierElementType == EType::Null)
3301   Завершает вызов без значения
3306 Записывает в OutActionModifierVector[0] значение 1.0f
3310 Выбор ветви — switch (SchemaElementType)
3313   Ветка EType::Null
3316     Вызывает checkNoEntry()
3317     Выходит из ближайшего цикла или switch — break;
3320   Ветка EType::Continuous
3324     Объявляет — const FSchemaContinuousParameters SchemaParameters = Schema.GetContinuous(SchemaElement);
3325     Объявляет — const int32 ValueNum = SchemaParameters.Num;
3327     Объявляет — const TArrayView<const bool> Masked = Modifier.GetContinuous(ModifierElement).Masked;
3328     Объявляет — const TArrayView<const float> MaskedValues = Modifier.GetContinuous(ModifierElement).MaskedValues;
3329     Вызывает check(Masked.Num() == ValueNum)
3330     Вызывает check(MaskedValues.Num() == ValueNum)
3331     Вызывает check(Schema.GetActionModifierVectorSize(SchemaElement) == 1 + Masked.Num() + MaskedValues.Num())
3333     Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
3335       Записывает в OutActionModifierVector[1 + ValueIdx] значение Masked[ValueIdx] ? 1.0f : 0.0f
3336       Записывает в OutActionModifierVector[1 + ValueNum + ValueIdx] значение MaskedValues[ValueIdx]
3339     Завершает вызов без значения
3342   Ветка EType::DiscreteExclusive
3344     Объявляет — const TArrayView<const int32> MaskIndices = Modifier.GetDiscreteExclusive(ModifierElement).MaskedIndices;
3345     Вызывает check(Schema.GetDiscreteExclusive(SchemaElement).Num >= MaskIndices.Num())
3347     Цикл — for (int32 MaskIndicesIdx = 0; MaskIndicesIdx < MaskIndices.Num(); MaskIndicesIdx++)
3349       Вызывает check(Schema.GetDiscreteExclusive(SchemaElement).Num > MaskIndices[MaskIndicesIdx] && MaskIndices[MaskIndicesIdx] >= 0)
3350       Записывает в OutActionModifierVector[1 + MaskIndices[MaskIndicesIdx]] значение 1.0f
3353     Завершает вызов без значения
3356   Ветка EType::DiscreteInclusive
3358     Объявляет — const TArrayView<const int32> MaskIndices = Modifier.GetDiscreteInclusive(ModifierElement).MaskedIndices;
3359     Вызывает check(Schema.GetDiscreteInclusive(SchemaElement).Num >= MaskIndices.Num())
3361     Цикл — for (int32 MaskIndicesIdx = 0; MaskIndicesIdx < MaskIndices.Num(); MaskIndicesIdx++)
3363       Вызывает check(Schema.GetDiscreteInclusive(SchemaElement).Num > MaskIndices[MaskIndicesIdx] && MaskIndices[MaskIndicesIdx] >= 0)
3364       Записывает в OutActionModifierVector[1 + MaskIndices[MaskIndicesIdx]] значение 1.0f
3367     Завершает вызов без значения
3370   Ветка EType::NamedDiscreteExclusive
3372     Объявляет — const TArrayView<const FName> MaskNames = Modifier.GetNamedDiscreteExclusive(ModifierElement).MaskedElementNames;
3373     Вызывает check(Schema.GetNamedDiscreteExclusive(SchemaElement).ElementNames.Num() >= MaskNames.Num())
3375     Цикл — for (int32 MaskNameIdx = 0; MaskNameIdx < MaskNames.Num(); MaskNameIdx++)
3377       Объявляет — const int32 MaskIdx = Schema.GetNamedDiscreteExclusive(SchemaElement).ElementNames.Find(MaskNames[MaskNameIdx]);
3378       Вызывает check(MaskIdx != INDEX_NONE)
3379       Записывает в OutActionModifierVector[1 + MaskIdx] значение 1.0f
3382     Завершает вызов без значения
3385   Ветка EType::NamedDiscreteInclusive
3387     Объявляет — const TArrayView<const FName> MaskNames = Modifier.GetNamedDiscreteInclusive(ModifierElement).MaskedElementNames;
3388     Вызывает check(Schema.GetNamedDiscreteInclusive(SchemaElement).ElementNames.Num() >= MaskNames.Num())
3390     Цикл — for (int32 MaskNameIdx = 0; MaskNameIdx < MaskNames.Num(); MaskNameIdx++)
3392       Объявляет — const int32 MaskIdx = Schema.GetNamedDiscreteInclusive(SchemaElement).ElementNames.Find(MaskNames[MaskNameIdx]);
3393       Вызывает check(MaskIdx != INDEX_NONE)
3394       Записывает в OutActionModifierVector[1 + MaskIdx] значение 1.0f
3397     Завершает вызов без значения
3400   Ветка EType::And
3402     Объявляет — const FSchemaAndParameters SchemaParameters = Schema.GetAnd(SchemaElement);
3403     Объявляет — const FModifierAndParameters ModifierParameters = Modifier.GetAnd(ModifierElement);
3405     Вызывает check(OutActionModifierVector.Num() == 1 + Private::GetTotalActionModifierVectorSize(Schema, SchemaParameters.Elements))
3409     Объявляет — int32 SubElementOffset = 1;
3411     Цикл — for (int32 SchemaElementIdx = 0; SchemaElementIdx < SchemaParameters.Elements.Num(); SchemaElementIdx++)
3413       Объявляет — const int32 SubElementSize = Schema.GetActionModifierVectorSize(SchemaParameters.Elements[SchemaElementIdx]);
3415       Объявляет — const int32 ModifierElementIndex = ModifierParameters.ElementNames.Find(SchemaParameters.ElementNames[SchemaElementIdx]);
3416       Если (ModifierElementIndex != INDEX_NONE)
3418         Вызывает SetVectorFromModifier( OutActionModifierVector.Slice(SubElementOffset, SubElementSize), Schema, SchemaParameters.Elements[SchemaElementIdx], Modifier, ModifierParameters.Elements[ModifierElementIndex])
3426       Обновляет SubElementOffset операцией += с SubElementSize
3429     Вызывает check(SubElementOffset == OutActionModifierVector.Num())
3430     Завершает вызов без значения
3433   Ветка EType::OrExclusive
3435     Объявляет — const FSchemaOrExclusiveParameters SchemaParameters = Schema.GetOrExclusive(SchemaElement);
3436     Объявляет — const FModifierOrExclusiveParameters ModifierParameters = Modifier.GetOrExclusive(ModifierElement);
3438     Вызывает check(OutActionModifierVector.Num() == 1 + SchemaParameters.Elements.Num() + Private::GetTotalActionModifierVectorSize(Schema, SchemaParameters.Elements))
3442     Цикл — for (int32 MaskElementIdx = 0; MaskElementIdx < ModifierParameters.MaskedElements.Num(); MaskElementIdx++)
3444       Объявляет — const int32 SchemaMaskElementIdx = SchemaParameters.ElementNames.Find(ModifierParameters.MaskedElements[MaskElementIdx]);
3445       Вызывает check(SchemaMaskElementIdx != INDEX_NONE)
3446       Записывает в OutActionModifierVector[1 + SchemaMaskElementIdx] значение 1.0f
3451     Объявляет — int32 SubElementOffset = 1 + SchemaParameters.Elements.Num();
3453     Цикл — for (int32 SchemaElementIdx = 0; SchemaElementIdx < SchemaParameters.Elements.Num(); SchemaElementIdx++)
3455       Объявляет — const int32 SubElementSize = Schema.GetActionModifierVectorSize(SchemaParameters.Elements[SchemaElementIdx]);
3457       Объявляет — const int32 ModifierElementIndex = ModifierParameters.ElementNames.Find(SchemaParameters.ElementNames[SchemaElementIdx]);
3458       Если (ModifierElementIndex != INDEX_NONE)
3460         Вызывает SetVectorFromModifier( OutActionModifierVector.Slice(SubElementOffset, SubElementSize), Schema, SchemaParameters.Elements[SchemaElementIdx], Modifier, ModifierParameters.Elements[ModifierElementIndex])
3468       Обновляет SubElementOffset операцией += с SubElementSize
3471     Вызывает check(SubElementOffset == OutActionModifierVector.Num())
3472     Завершает вызов без значения
3475   Ветка EType::OrInclusive
3477     Объявляет — const FSchemaOrInclusiveParameters SchemaParameters = Schema.GetOrInclusive(SchemaElement);
3478     Объявляет — const FModifierOrInclusiveParameters ModifierParameters = Modifier.GetOrInclusive(ModifierElement);
3480     Вызывает check(OutActionModifierVector.Num() == 1 + SchemaParameters.Elements.Num() + Private::GetTotalActionModifierVectorSize(Schema, SchemaParameters.Elements))
3484     Цикл — for (int32 MaskElementIdx = 0; MaskElementIdx < ModifierParameters.MaskedElements.Num(); MaskElementIdx++)
3486       Объявляет — const int32 SchemaMaskElementIdx = SchemaParameters.ElementNames.Find(ModifierParameters.MaskedElements[MaskElementIdx]);
3487       Вызывает check(SchemaMaskElementIdx != INDEX_NONE)
3488       Записывает в OutActionModifierVector[1 + SchemaMaskElementIdx] значение 1.0f
3493     Объявляет — int32 SubElementOffset = 1 + SchemaParameters.Elements.Num();
3495     Цикл — for (int32 SchemaElementIdx = 0; SchemaElementIdx < SchemaParameters.Elements.Num(); SchemaElementIdx++)
3497       Объявляет — const int32 SubElementSize = Schema.GetActionModifierVectorSize(SchemaParameters.Elements[SchemaElementIdx]);
3499       Объявляет — const int32 ModifierElementIndex = ModifierParameters.ElementNames.Find(SchemaParameters.ElementNames[SchemaElementIdx]);
3500       Если (ModifierElementIndex != INDEX_NONE)
3502         Вызывает SetVectorFromModifier( OutActionModifierVector.Slice(SubElementOffset, SubElementSize), Schema, SchemaParameters.Elements[SchemaElementIdx], Modifier, ModifierParameters.Elements[ModifierElementIndex])
3510       Обновляет SubElementOffset операцией += с SubElementSize
3513     Вызывает check(SubElementOffset == OutActionModifierVector.Num())
3514     Завершает вызов без значения
3517   Ветка EType::Array
3521     Объявляет — const FSchemaArrayParameters SchemaParameters = Schema.GetArray(SchemaElement);
3522     Объявляет — const FModifierArrayParameters ModifierParameters = Modifier.GetArray(ModifierElement);
3523     Вызывает check(SchemaParameters.Num == ModifierParameters.Elements.Num())
3527     Объявляет — const int32 SubElementSize = Schema.GetActionModifierVectorSize(SchemaParameters.Element);
3529     Цикл — for (int32 ElementIdx = 0; ElementIdx < SchemaParameters.Num; ElementIdx++)
3531       Вызывает SetVectorFromModifier( OutActionModifierVector.Slice(1 + ElementIdx * SubElementSize, SubElementSize), Schema, SchemaParameters.Element, Modifier, ModifierParameters.Elements[ElementIdx])
3539     Завершает вызов без значения
3542   Ветка EType::Encoding
3544     Объявляет — const FSchemaEncodingParameters SchemaParameters = Schema.GetEncoding(SchemaElement);
3545     Объявляет — const FModifierEncodingParameters ModifierParameters = Modifier.GetEncoding(ModifierElement);
3547     Объявляет — const int32 SubElementSize = Schema.GetActionModifierVectorSize(SchemaParameters.Element);
3549     Вызывает SetVectorFromModifier( OutActionModifierVector.Slice(1, SubElementSize), Schema, SchemaParameters.Element, Modifier, ModifierParameters.Element)
3556     Завершает вызов без значения
3559   Ветка default
3561     Вызывает checkNoEntry()
3562     Завершает вызов без значения
```

<a id="sym-253929"></a>

## UE::Learning::Action::GetModifierFromVector

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 3568 · function

```
void UE::Learning::Action::GetModifierFromVector(FModifier & OutModifier,FModifierElement & OutModifierElement,const FSchema & Schema,const FSchemaElement SchemaElement,const TLearningArrayView<1,const float> ActionModifierVector)
```

AST · строки 3568–3888

```
3575 Вызывает check(Schema.IsValid(SchemaElement))
3579 Объявляет — const EType SchemaElementType = Schema.GetType(SchemaElement);
3580 Объявляет — const FName SchemaElementTag = Schema.GetTag(SchemaElement);
3584 Объявляет — const int32 ActionModifierVectorSize = ActionModifierVector.Num();
3585 Вызывает check(ActionModifierVectorSize == Schema.GetActionModifierVectorSize(SchemaElement))
3590 Вызывает check(ActionModifierVectorSize > 0)
3592 Если (ActionModifierVector[0] == 0.0f)
3594   Записывает в OutModifierElement значение OutModifier.CreateNull(SchemaElementTag)
3595   Завершает вызов без значения
3597 Иначе
3599   Вызывает check(ActionModifierVector[0] == 1.0f)
3604 Выбор ветви — switch (SchemaElementType)
3607   Ветка EType::Null
3609     Записывает в OutModifierElement значение OutModifier.CreateNull(SchemaElementTag)
3610     Завершает вызов без значения
3613   Ветка EType::Continuous
3615     Объявляет — const FSchemaContinuousParameters SchemaParameters = Schema.GetContinuous(SchemaElement);
3616     Вызывает check(ActionModifierVectorSize == 1 + 2 * SchemaParameters.Num)
3618     Объявляет — const int32 ValueNum = SchemaParameters.Num;
3620     Объявляет — TLearningArray<1, bool, TInlineAllocator<32>> ActionMasked;
3621     Объявляет — TLearningArray<1, float, TInlineAllocator<32>> ActionMaskedValues;
3622     Вызывает ActionMasked.SetNumUninitialized({ ValueNum })
3623     Вызывает ActionMaskedValues.SetNumUninitialized({ ValueNum })
3625     Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
3627       Записывает в ActionMasked[ValueIdx] значение ActionModifierVector[1 + ValueIdx] == 1.0f
3628       Записывает в ActionMaskedValues[ValueIdx] значение ActionModifierVector[1 + ValueNum + ValueIdx]
3631     Записывает в OutModifierElement значение OutModifier.CreateContinuous({ MakeArrayView(ActionMasked.GetData(), ActionMasked.Num()), MakeArrayView(ActionMaskedValues.GetData(), ActionMaskedValues.Num()) }, SchemaElementTag)
3635     Завершает вызов без значения
3638   Ветка EType::DiscreteExclusive
3640     Объявляет — const int32 ValueNum = Schema.GetDiscreteExclusive(SchemaElement).Num;
3641     Вызывает check(ActionModifierVectorSize == 1 + ValueNum)
3644     Объявляет — TArray<int32, TInlineAllocator<8>> MaskedIndices;
3645     Вызывает MaskedIndices.Reserve(ValueNum)
3646     Цикл — for (int32 Idx = 0; Idx < ValueNum; Idx++)
3648       Вызывает check(ActionModifierVector[1 + Idx] == 0.0f || ActionModifierVector[1 + Idx] == 1.0f)
3649       Если (ActionModifierVector[1 + Idx] == 1.0f)
3651         Вызывает MaskedIndices.Add(Idx)
3655     Записывает в OutModifierElement значение OutModifier.CreateDiscreteExclusive({ MaskedIndices }, SchemaElementTag)
3656     Завершает вызов без значения
3659   Ветка EType::DiscreteInclusive
3661     Объявляет — const int32 ValueNum = Schema.GetDiscreteInclusive(SchemaElement).Num;
3662     Вызывает check(ActionModifierVectorSize == 1 + ValueNum)
3665     Объявляет — TArray<int32, TInlineAllocator<8>> MaskedIndices;
3666     Вызывает MaskedIndices.Reserve(ValueNum)
3667     Цикл — for (int32 Idx = 0; Idx < ValueNum; Idx++)
3669       Вызывает check(ActionModifierVector[1 + Idx] == 0.0f || ActionModifierVector[1 + Idx] == 1.0f)
3670       Если (ActionModifierVector[1 + Idx] == 1.0f)
3672         Вызывает MaskedIndices.Add(Idx)
3676     Записывает в OutModifierElement значение OutModifier.CreateDiscreteInclusive({ MaskedIndices }, SchemaElementTag)
3677     Завершает вызов без значения
3680   Ветка EType::NamedDiscreteExclusive
3682     Объявляет — const TArrayView<const FName> ElementNames = Schema.GetNamedDiscreteExclusive(SchemaElement).ElementNames;
3683     Вызывает check(ActionModifierVectorSize == 1 + ElementNames.Num())
3686     Объявляет — TArray<FName, TInlineAllocator<8>> MaskedNames;
3687     Вызывает MaskedNames.Reserve(ElementNames.Num())
3688     Цикл — for (int32 Idx = 0; Idx < ElementNames.Num(); Idx++)
3690       Вызывает check(ActionModifierVector[1 + Idx] == 0.0f || ActionModifierVector[1 + Idx] == 1.0f)
3691       Если (ActionModifierVector[1 + Idx] == 1.0f)
3693         Вызывает MaskedNames.Add(ElementNames[Idx])
3697     Записывает в OutModifierElement значение OutModifier.CreateNamedDiscreteExclusive({ MaskedNames }, SchemaElementTag)
3698     Завершает вызов без значения
3701   Ветка EType::NamedDiscreteInclusive
3703     Объявляет — const TArrayView<const FName> ElementNames = Schema.GetNamedDiscreteInclusive(SchemaElement).ElementNames;
3704     Вызывает check(ActionModifierVectorSize == 1 + ElementNames.Num())
3707     Объявляет — TArray<FName, TInlineAllocator<8>> MaskedNames;
3708     Вызывает MaskedNames.Reserve(ElementNames.Num())
3709     Цикл — for (int32 Idx = 0; Idx < ElementNames.Num(); Idx++)
3711       Вызывает check(ActionModifierVector[1 + Idx] == 0.0f || ActionModifierVector[1 + Idx] == 1.0f)
3712       Если (ActionModifierVector[1 + Idx] == 1.0f)
3714         Вызывает MaskedNames.Add(ElementNames[Idx])
3718     Записывает в OutModifierElement значение OutModifier.CreateNamedDiscreteInclusive({ MaskedNames }, SchemaElementTag)
3719     Завершает вызов без значения
3722   Ветка EType::And
3724     Объявляет — const FSchemaAndParameters Parameters = Schema.GetAnd(SchemaElement);
3728     Объявляет — TArray<FModifierElement, TInlineAllocator<8>> SubElements;
3729     Вызывает SubElements.SetNumUninitialized(Parameters.Elements.Num())
3731     Объявляет — int32 SubElementOffset = 1;
3732     Цикл — for (int32 SchemaElementIdx = 0; SchemaElementIdx < Parameters.Elements.Num(); SchemaElementIdx++)
3734       Объявляет — const int32 SubElementSize = Schema.GetActionModifierVectorSize(Parameters.Elements[SchemaElementIdx]);
3736       Вызывает GetModifierFromVector( OutModifier, SubElements[SchemaElementIdx], Schema, Parameters.Elements[SchemaElementIdx], ActionModifierVector.Slice(SubElementOffset, SubElementSize))
3743       Обновляет SubElementOffset операцией += с SubElementSize
3745     Вызывает check(SubElementOffset == ActionModifierVectorSize)
3747     Записывает в OutModifierElement значение OutModifier.CreateAnd({ Parameters.ElementNames, SubElements }, SchemaElementTag)
3748     Завершает вызов без значения
3751   Ветка EType::OrExclusive
3753     Объявляет — const FSchemaOrExclusiveParameters Parameters = Schema.GetOrExclusive(SchemaElement);
3754     Объявляет — const int32 SubElementNum = Parameters.Elements.Num();
3758     Объявляет — TArray<FName, TInlineAllocator<8>> MaskedElements;
3759     Вызывает MaskedElements.Reserve(SubElementNum)
3761     Цикл — for (int32 Idx = 0; Idx < SubElementNum; Idx++)
3763       Вызывает check(ActionModifierVector[1 + Idx] == 0.0f || ActionModifierVector[1 + Idx] == 1.0f)
3764       Если (ActionModifierVector[1 + Idx] == 1.0f)
3766         Вызывает MaskedElements.Add(Parameters.ElementNames[Idx])
3772     Объявляет — TArray<FModifierElement, TInlineAllocator<8>> SubElements;
3773     Вызывает SubElements.SetNumUninitialized(SubElementNum)
3775     Объявляет — int32 SubElementOffset = 1 + SubElementNum;
3776     Цикл — for (int32 SchemaElementIdx = 0; SchemaElementIdx < SubElementNum; SchemaElementIdx++)
3778       Объявляет — const int32 SubElementSize = Schema.GetActionModifierVectorSize(Parameters.Elements[SchemaElementIdx]);
3780       Вызывает GetModifierFromVector( OutModifier, SubElements[SchemaElementIdx], Schema, Parameters.Elements[SchemaElementIdx], ActionModifierVector.Slice(SubElementOffset, SubElementSize))
3787       Обновляет SubElementOffset операцией += с SubElementSize
3789     Вызывает check(SubElementOffset == ActionModifierVectorSize)
3791     Записывает в OutModifierElement значение OutModifier.CreateOrExclusive({ Parameters.ElementNames, SubElements, MaskedElements }, SchemaElementTag)
3792     Завершает вызов без значения
3795   Ветка EType::OrInclusive
3797     Объявляет — const FSchemaOrInclusiveParameters Parameters = Schema.GetOrInclusive(SchemaElement);
3798     Объявляет — const int32 SubElementNum = Parameters.Elements.Num();
3802     Объявляет — TArray<FName, TInlineAllocator<8>> MaskedElements;
3803     Вызывает MaskedElements.Reserve(SubElementNum)
3805     Цикл — for (int32 Idx = 0; Idx < SubElementNum; Idx++)
3807       Вызывает check(ActionModifierVector[1 + Idx] == 0.0f || ActionModifierVector[1 + Idx] == 1.0f)
3808       Если (ActionModifierVector[1 + Idx] == 1.0f)
3810         Вызывает MaskedElements.Add(Parameters.ElementNames[Idx])
3816     Объявляет — TArray<FModifierElement, TInlineAllocator<8>> SubElements;
3817     Вызывает SubElements.SetNumUninitialized(SubElementNum)
3819     Объявляет — int32 SubElementOffset = 1 + SubElementNum;
3820     Цикл — for (int32 SchemaElementIdx = 0; SchemaElementIdx < SubElementNum; SchemaElementIdx++)
3822       Объявляет — const int32 SubElementSize = Schema.GetActionModifierVectorSize(Parameters.Elements[SchemaElementIdx]);
3824       Вызывает GetModifierFromVector( OutModifier, SubElements[SchemaElementIdx], Schema, Parameters.Elements[SchemaElementIdx], ActionModifierVector.Slice(SubElementOffset, SubElementSize))
3831       Обновляет SubElementOffset операцией += с SubElementSize
3833     Вызывает check(SubElementOffset == ActionModifierVectorSize)
3835     Записывает в OutModifierElement значение OutModifier.CreateOrInclusive({ Parameters.ElementNames, SubElements, MaskedElements }, SchemaElementTag)
3836     Завершает вызов без значения
3839   Ветка EType::Array
3841     Объявляет — const FSchemaArrayParameters Parameters = Schema.GetArray(SchemaElement);
3843     Объявляет — TArray<FModifierElement, TInlineAllocator<8>> SubElements;
3844     Вызывает SubElements.SetNumUninitialized(Parameters.Num)
3848     Объявляет — const int32 SubElementSize = Schema.GetActionModifierVectorSize(Parameters.Element);
3850     Цикл — for (int32 ElementIdx = 0; ElementIdx < Parameters.Num; ElementIdx++)
3852       Вызывает GetModifierFromVector( OutModifier, SubElements[ElementIdx], Schema, Parameters.Element, ActionModifierVector.Slice(1 + ElementIdx * SubElementSize, SubElementSize))
3860     Записывает в OutModifierElement значение OutModifier.CreateArray({ SubElements }, SchemaElementTag)
3861     Завершает вызов без значения
3864   Ветка EType::Encoding
3866     Объявляет — const FSchemaEncodingParameters Parameters = Schema.GetEncoding(SchemaElement);
3867     Объявляет — const int32 SubElementSize = Schema.GetActionModifierVectorSize(Parameters.Element);
3869     Объявляет — FModifierElement SubElement;
3870     Вызывает GetModifierFromVector( OutModifier, SubElement, Schema, Parameters.Element, ActionModifierVector.Slice(1, SubElementSize))
3877     Записывает в OutModifierElement значение OutModifier.CreateEncoding({ SubElement }, SchemaElementTag)
3878     Завершает вызов без значения
3881   Ветка default
3883     Вызывает checkNoEntry()
3884     Записывает в OutModifierElement значение FModifierElement()
3885     Завершает вызов без значения
```

<a id="sym-253930"></a>

## operator <<

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 3892 · function

```
FArchive & operator <<(FArchive & Ar,UE::Learning::Action::FSchemaElement & SchemaElement)
```

Границы Ctags · строки 3892–3897

```
3894 Операция — Ar << SchemaElement.Generation
3895 Операция — Ar << SchemaElement.Index
3896 Возвращает Ar
```

<a id="sym-253931"></a>

## operator <<

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 3899 · function

```
FArchive & operator <<(FArchive & Ar,UE::Learning::Action::FObjectElement & ObjectElement)
```

Границы Ctags · строки 3899–3904

```
3901 Операция — Ar << ObjectElement.Generation
3902 Операция — Ar << ObjectElement.Index
3903 Возвращает Ar
```

<a id="sym-253932"></a>

## operator <<

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 3906 · function

```
FArchive & operator <<(FArchive & Ar,UE::Learning::Action::FModifierElement & ModifierElement)
```

Границы Ctags · строки 3906–3911

```
3908 Операция — Ar << ModifierElement.Generation
3909 Операция — Ar << ModifierElement.Index
3910 Возвращает Ar
```

<a id="sym-253933"></a>

## operator ==

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 3913 · function

```
bool operator ==(const UE::Learning::Action::FSchemaElement & Lhs,const UE::Learning::Action::FSchemaElement & Rhs)
```

AST · строки 3913–3916

```
3915 Возвращает Lhs.Generation == Rhs.Generation && Lhs.Index == Rhs.Index
```

<a id="sym-253934"></a>

## operator ==

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 3918 · function

```
bool operator ==(const UE::Learning::Action::FObjectElement & Lhs,const UE::Learning::Action::FObjectElement & Rhs)
```

AST · строки 3918–3921

```
3920 Возвращает Lhs.Generation == Rhs.Generation && Lhs.Index == Rhs.Index
```

<a id="sym-253935"></a>

## operator ==

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 3923 · function

```
bool operator ==(const UE::Learning::Action::FModifierElement & Lhs,const UE::Learning::Action::FModifierElement & Rhs)
```

AST · строки 3923–3926

```
3925 Возвращает Lhs.Generation == Rhs.Generation && Lhs.Index == Rhs.Index
```

<a id="sym-253936"></a>

## GetTypeHash

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 3928 · function

```
uint32 GetTypeHash(const UE::Learning::Action::FSchemaElement & SchemaElement)
```

Возвращает результат GetTypeHash с аргументами TPair<int32, int32>{ SchemaElement.Generation, SchemaElement.Index }. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3928–3931

```
3930 Возвращает GetTypeHash(TPair<int32, int32>{ SchemaElement.Generation, SchemaElement.Index })
```

<a id="sym-253937"></a>

## GetTypeHash

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 3933 · function

```
uint32 GetTypeHash(const UE::Learning::Action::FObjectElement & ObjectElement)
```

Возвращает результат GetTypeHash с аргументами TPair<int32, int32>{ ObjectElement.Generation, ObjectElement.Index }. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3933–3936

```
3935 Возвращает GetTypeHash(TPair<int32, int32>{ ObjectElement.Generation, ObjectElement.Index })
```

<a id="sym-253938"></a>

## GetTypeHash

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAction.cpp, строка 3938 · function

```
uint32 GetTypeHash(const UE::Learning::Action::FModifierElement & ModifierElement)
```

Возвращает результат GetTypeHash с аргументами TPair<int32, int32>{ ModifierElement.Generation, ModifierElement.Index }. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3938–3941

```
3940 Возвращает GetTypeHash(TPair<int32, int32>{ ModifierElement.Generation, ModifierElement.Index })
```

<a id="sym-253939"></a>

## UE::Learning::FAdamOptimizer::FAdamOptimizer

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAdamOptimizer.cpp, строка 13 · function

```
UE::Learning::FAdamOptimizer::FAdamOptimizer(const uint32 InSeed,const FAdamOptimizerSettings & InSettings)
```

AST · строки 13–13

```
13 Инициализирует — : Seed(InSeed), Settings(InSettings)
13 Пустое тело функции.
```

<a id="sym-253940"></a>

## UE::Learning::FAdamOptimizer::Resize

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAdamOptimizer.cpp, строка 15 · function

```
void UE::Learning::FAdamOptimizer::Resize(const int32 SampleNum,const int32 DimensionsNum)
```

AST · строки 15–28

```
17 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Learning::FAdamOptimizer::Resize)
19 Вызывает Iterations.SetNumUninitialized({ DimensionsNum })
20 Вызывает Estimate.SetNumUninitialized({ DimensionsNum })
21 Вызывает Gradient.SetNumUninitialized({ DimensionsNum })
23 Вызывает M0.SetNumUninitialized({ DimensionsNum })
24 Вызывает M1.SetNumUninitialized({ DimensionsNum })
25 Вызывает M1HatMax.SetNumUninitialized({ DimensionsNum })
27 Вызывает GaussianSamples.SetNumUninitialized({ SampleNum, DimensionsNum })
```

<a id="sym-253941"></a>

## UE::Learning::FAdamOptimizer::Sample

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAdamOptimizer.cpp, строка 30 · function

```
void UE::Learning::FAdamOptimizer::Sample(TLearningArrayView<2,float> OutSamples)
```

AST · строки 30–64

```
32 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Learning::FAdamOptimizer::Sample)
34 Объявляет — const int32 SampleNum = OutSamples.Num<0>();
35 Объявляет — const int32 DimNum = OutSamples.Num<1>();
37 Вызывает Random::SampleGaussianArray( GaussianSamples.Flatten(), Seed)
41 Ветка препроцессора — #if UE_LEARNING_ISPC
42   Вызывает ispc::LearningSampleAdamOptimizer( OutSamples.GetData(), GaussianSamples.GetData(), Estimate.GetData(), Settings.FiniteDifferenceStd, SampleNum, DimNum)
49   Ветка препроцессора — #else
51     Вызывает Array::Copy(OutSamples[0], Estimate)
54     Цикл — for (int32 SampleIdx = 1; SampleIdx < SampleNum; SampleIdx++)
56       Цикл — for (int32 DimIdx = 0; DimIdx < DimNum; DimIdx++)
58         Записывает в OutSamples[SampleIdx][DimIdx] значение Estimate[DimIdx] + Settings.FiniteDifferenceStd * GaussianSamples[SampleIdx][DimIdx]
63 Вызывает Array::Check(OutSamples)
```

<a id="sym-253942"></a>

## UE::Learning::FAdamOptimizer::Reset

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAdamOptimizer.cpp, строка 66 · function

```
void UE::Learning::FAdamOptimizer::Reset(TLearningArrayView<2,float> OutSamples,const TLearningArrayView<1,const float> InitialGuess)
```

AST · строки 66–79

```
68 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Learning::FAdamOptimizer::Reset)
70 Вызывает Array::Zero(Iterations)
71 Вызывает Array::Copy(Estimate, InitialGuess)
72 Вызывает Array::Zero(Gradient)
73 Вызывает Array::Zero(M0)
74 Вызывает Array::Zero(M1)
75 Вызывает Array::Zero(M1HatMax)
76 Вызывает Array::Zero(GaussianSamples)
78 Вызывает Sample(OutSamples)
```

<a id="sym-253943"></a>

## UE::Learning::FAdamOptimizer::Update

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningAdamOptimizer.cpp, строка 81 · function

```
void UE::Learning::FAdamOptimizer::Update(TLearningArrayView<2,float> InOutSamples,const TLearningArrayView<1,const float> Losses,const ELogSetting LogSettings)
```

AST · строки 81–176

```
86 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Learning::FAdamOptimizer::Update)
88 Объявляет — const int32 SampleNum = InOutSamples.Num<0>();
89 Объявляет — const int32 DimNum = InOutSamples.Num<1>();
91 Вызывает Array::Check(InOutSamples)
92 Вызывает Array::Check(Losses)
95 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Learning::FAdamOptimizer::Update::EstimateGradient)
97 Ветка препроцессора — #if UE_LEARNING_ISPC
98   Вызывает ispc::LearningEstimateGradient( Gradient.GetData(), InOutSamples.GetData(), Losses.GetData(), SampleNum, DimNum)
104   Ветка препроцессора — #else
105     Вызывает Array::Zero(Gradient)
107     Цикл — for (int32 SampleIdx = 1; SampleIdx < SampleNum; SampleIdx++)
110       Объявляет — float Length = 0.0f;
111       Цикл — for (int32 DimIdx = 0; DimIdx < DimNum; DimIdx++)
113         Обновляет Length операцией += с FMath::Square(InOutSamples[SampleIdx][DimIdx] - InOutSamples[0][DimIdx])
115       Записывает в Length значение FMath::Max(FMath::Sqrt(Length), SMALL_NUMBER)
117       Объявляет — const float LossGradient = (Losses[SampleIdx] - Losses[0]) / Length;
120       Цикл — for (int32 DimIdx = 0; DimIdx < DimNum; DimIdx++)
122         Объявляет — const float ControlGradient = (InOutSamples[SampleIdx][DimIdx] - InOutSamples[0][DimIdx]) / Length;
124         Обновляет Gradient[DimIdx] операцией += с (DimNum * LossGradient * ControlGradient) / (SampleNum - 1)
129 Вызывает Array::Check(Gradient)
133 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Learning::FAdamOptimizer::Update::UpdateEstimate)
135 Ветка препроцессора — #if UE_LEARNING_ISPC
136   Вызывает ispc::LearningUpdateAdamEstimate( Iterations.GetData(), Estimate.GetData(), M0.GetData(), M1.GetData(), M1HatMax.GetData(), Gradient.GetData(), Settings.LearningRate, Settings.Beta1, Settings.Beta2, DimNum)
147   Ветка препроцессора — #else
148     Цикл — for (int32 DimIdx = 0; DimIdx < DimNum; DimIdx++)
151       Операция — Iterations[DimIdx]++
154       Записывает в M0[DimIdx] значение Settings.Beta1 * M0[DimIdx] + (1.0f - Settings.Beta1) * Gradient[DimIdx]
155       Записывает в M1[DimIdx] значение Settings.Beta2 * M1[DimIdx] + (1.0f - Settings.Beta2) * FMath::Square(Gradient[DimIdx])
158       Объявляет — const float M0Hat = M0[DimIdx] / (1.0f - FMath::Pow(Settings.Beta1, Iterations[DimIdx]));
159       Объявляет — const float M1Hat = M1[DimIdx] / (1.0f - FMath::Pow(Settings.Beta2, Iterations[DimIdx]));
162       Записывает в M1HatMax[DimIdx] значение FMath::Max(M1HatMax[DimIdx], M1Hat)
165       Обновляет Estimate[DimIdx] операцией -= с (Settings.LearningRate * M0Hat) / (FMath::Sqrt(M1HatMax[DimIdx]) + UE_SMALL_NUMBER)
170 Если (LogSettings != ELogSetting::Silent)
172   Вызывает UE_LOGF(LogLearning, Display, "Adam Iteration %6i | Loss: %5.3f", (int32)Iterations[0], (float)Losses[0])
175 Вызывает Sample(InOutSamples)
```

<a id="sym-253944"></a>

## UE::Learning::FIndexSet::TryMakeSlice

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningArray.cpp, строка 13 · function

```
bool UE::Learning::FIndexSet::TryMakeSlice()
```

AST · строки 13–55

```
15 Если (IsSlice())
17   Возвращает true
20 Объявляет — const int32 IdxNum = Indices.Num<0>();
22 Если (IdxNum == 0)
24   Записывает в SliceStart значение 0
25   Записывает в SliceNum значение 0
26   Записывает в Indices значение TLearningArrayView<1, const int32>()
27   Возвращает true
30 Если (IdxNum == 1)
32   Записывает в SliceStart значение Indices[0]
33   Записывает в SliceNum значение 1
34   Записывает в Indices значение TLearningArrayView<1, const int32>()
35   Возвращает true
38 Объявляет — int32 MinIdx = INT32_MAX;
39 Объявляет — int32 MaxIdx = INT32_MIN;
40 Цикл — for (int32 Idx = 0; Idx < IdxNum; Idx++)
42   Записывает в MinIdx значение FMath::Min(MinIdx, Indices[Idx])
43   Записывает в MaxIdx значение FMath::Max(MaxIdx, Indices[Idx])
46 Если (MaxIdx - MinIdx + 1 == IdxNum)
48   Записывает в SliceStart значение MinIdx
49   Записывает в SliceNum значение IdxNum
50   Записывает в Indices значение TLearningArrayView<1, const int32>()
51   Возвращает true
54 Возвращает false
```

<a id="sym-253945"></a>

## UE::Learning::SlicedParallelFor

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningArray.cpp, строка 57 · function

```
void UE::Learning::SlicedParallelFor(const int32 Num,const int32 MinSliceElementNum,const TFunctionRef<void (int32 Start,int32 Length)> Body)
```

AST · строки 57–87

```
59 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Learning::SlicedParallelFor)
61 Вызывает check(Num >= 0)
63 Если (Num <= 0)
65   Завершает вызов без значения
68 Вызывает check(MinSliceElementNum >= 1)
70 Объявляет — const int32 IdealTaskNum = ParallelForImpl::GetNumberOfThreadTasks(Num, MinSliceElementNum, EParallelForFlags::None);
71 Объявляет — const int32 IdealSliceLength = FMath::DivideAndRoundUp(Num, IdealTaskNum);
72 Объявляет — const int32 ActualTaskNum = FMath::DivideAndRoundUp(Num, IdealSliceLength);
74 Если (ActualTaskNum == 1)
76   Вызывает Body(0, Num)
78 Иначе
80   Вызывает ParallelFor(ActualTaskNum, [IdealSliceLength, Num, Body](int32 Index) { const int32 StartIndex = Index * IdealSliceLength; const int32 StopIndex = FMath::Min((Index + 1) * IdealSliceLength, Num); Body(StartIndex, StopIndex - StartIndex); })
```

<a id="sym-253946"></a>

## UE::Learning::SlicedParallelFor::__anon167005440102

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningArray.cpp, строка 81 · function

```
UE::Learning::SlicedParallelFor::__anon167005440102(int32 Index)
```

Лямбда AST · строки 81–85

```
80 Захват лямбды — [IdealSliceLength, Num, Body]
82 Объявляет — const int32 StartIndex = Index * IdealSliceLength;
83 Объявляет — const int32 StopIndex = FMath::Min((Index + 1) * IdealSliceLength, Num);
84 Вызывает Body(StartIndex, StopIndex - StartIndex)
```

<a id="sym-253947"></a>

## UE::Learning::Array::FloatArrayZero32

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningArray.cpp, строка 91 · function

```
void UE::Learning::Array::FloatArrayZero32(float * Data,const int32 Num)
```

AST · строки 91–101

```
93 Ветка препроцессора — #if UE_LEARNING_ISPC
94   Вызывает ispc::LearningFrameAttributeZero(Data, Num)
95   Ветка препроцессора — #else
96     Цикл — for (int32 Idx = 0; Idx < Num; Idx++)
98       Записывает в Data[Idx] значение 0.0f
```

<a id="sym-253948"></a>

## UE::Learning::Array::FloatArraySet32

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningArray.cpp, строка 103 · function

```
void UE::Learning::Array::FloatArraySet32(float * Data,const int32 Num,const float Value)
```

AST · строки 103–113

```
105 Ветка препроцессора — #if UE_LEARNING_ISPC
106   Вызывает ispc::LearningFrameAttributeSet(Data, Num, Value)
107   Ветка препроцессора — #else
108     Цикл — for (int32 Idx = 0; Idx < Num; Idx++)
110       Записывает в Data[Idx] значение Value
```

<a id="sym-253949"></a>

## UE::Learning::Array::FloatArrayCopy32

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningArray.cpp, строка 115 · function

```
void UE::Learning::Array::FloatArrayCopy32(float * Dst,float * Src,const int32 Num)
```

AST · строки 115–125

```
117 Ветка препроцессора — #if UE_LEARNING_ISPC
118   Вызывает ispc::LearningFrameAttributeCopy(Dst, Src, Num)
119   Ветка препроцессора — #else
120     Цикл — for (int32 Idx = 0; Idx < Num; Idx++)
122       Записывает в Dst[Idx] значение Src[Idx]
```

<a id="sym-253950"></a>

## UE::Learning::FCMAOptimizer::DefaultSampleNum

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningCMAOptimizer.cpp, строка 14 · function

```
int32 UE::Learning::FCMAOptimizer::DefaultSampleNum(const int32 DimensionNum)
```

AST · строки 14–17

```
16 Возвращает 4 + FMath::Floor(3 * FMath::Loge((float)DimensionNum))
```

<a id="sym-253951"></a>

## UE::Learning::FCMAOptimizer::FCMAOptimizer

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningCMAOptimizer.cpp, строка 19 · function

```
UE::Learning::FCMAOptimizer::FCMAOptimizer(const uint32 InSeed,const FCMAOptimizerSettings & InSettings)
```

AST · строки 19–19

```
19 Инициализирует — : Seed(InSeed), Settings(InSettings)
19 Пустое тело функции.
```

<a id="sym-253952"></a>

## UE::Learning::FCMAOptimizer::Resize

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningCMAOptimizer.cpp, строка 21 · function

```
void UE::Learning::FCMAOptimizer::Resize(const int32 SampleNum,const int32 DimensionsNum)
```

AST · строки 21–36

```
23 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Learning::FCMAOptimizer::Resize)
25 Вызывает PathSigma.SetNumUninitialized({ DimensionsNum })
26 Вызывает PathCovariance.SetNumUninitialized({ DimensionsNum })
27 Вызывает Mean.SetNumUninitialized({ DimensionsNum })
28 Вызывает Covariance.SetNumUninitialized({ DimensionsNum, DimensionsNum })
29 Вызывает OldMean.SetNumUninitialized({ DimensionsNum })
30 Вызывает LossRanking.SetNumUninitialized({ SampleNum })
31 Вызывает UpdateDirection.SetNumUninitialized({ DimensionsNum })
32 Вызывает CovarianceTransform.SetNumUninitialized({ DimensionsNum, DimensionsNum })
33 Вызывает CovarianceInverseSqrt.SetNumUninitialized({ DimensionsNum, DimensionsNum })
34 Вызывает GaussianSamples.SetNumUninitialized({ SampleNum, DimensionsNum })
35 Вызывает Weights.SetNumUninitialized({ SampleNum })
```

<a id="sym-253953"></a>

## UE::Learning::FCMAOptimizer::Sample

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningCMAOptimizer.cpp, строка 38 · function

```
void UE::Learning::FCMAOptimizer::Sample(TLearningArrayView<2,float> OutSamples)
```

AST · строки 38–57

```
40 Вызывает Random::SampleGaussianArray(GaussianSamples.Flatten(), Seed)
42 Ветка препроцессора — #if UE_LEARNING_ISPC
43   Вызывает ispc::LearningTransformCMASamples( OutSamples.GetData(), GaussianSamples.GetData(), Mean.GetData(), CovarianceTransform.GetData(), OutSamples.Num<0>(), OutSamples.Num<1>(), Sigma)
51   Ветка препроцессора — #else
52     Записывает в OutEigenMatrix(OutSamples).noalias() значение ((InEigenColMatrix(CovarianceTransform) * (Sigma * InEigenMatrix(GaussianSamples).transpose())).colwise() + InEigenVector(Mean)).transpose()
56 Вызывает Array::Check(OutSamples)
```

<a id="sym-253954"></a>

## UE::Learning::FCMAOptimizer::Reset

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningCMAOptimizer.cpp, строка 59 · function

```
void UE::Learning::FCMAOptimizer::Reset(TLearningArrayView<2,float> OutSamples,const TLearningArrayView<1,const float> InitialGuess)
```

AST · строки 59–123

```
63 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Learning::FCMAOptimizer::Reset)
65 Объявляет — const int32 SampleNum = Weights.Num<0>();
66 Объявляет — const int32 DimNum = InitialGuess.Num<0>();
68 Записывает в Iterations значение 0
69 Записывает в Sigma значение Settings.InitialStepSize
71 Вызывает Array::Zero(PathSigma)
72 Вызывает Array::Zero(PathCovariance)
73 Вызывает Array::Copy(Mean, InitialGuess)
74 Вызывает Array::Zero(Covariance)
75 Вызывает Array::Copy(OldMean, InitialGuess)
76 Вызывает Array::Zero(LossRanking)
77 Вызывает Array::Zero(UpdateDirection)
78 Вызывает Array::Zero(CovarianceTransform)
79 Вызывает Array::Zero(CovarianceInverseSqrt)
80 Вызывает Array::Zero(GaussianSamples)
84 Цикл — for (int32 DimIdx = 0; DimIdx < DimNum; DimIdx++)
86   Записывает в Covariance[DimIdx][DimIdx] значение 1.0f
87   Записывает в CovarianceTransform[DimIdx][DimIdx] значение 1.0f
88   Записывает в CovarianceInverseSqrt[DimIdx][DimIdx] значение 1.0f
93 Записывает в Mu значение FMath::Floor(SampleNum * Settings.SurvialRatio)
95 Вызывает Array::Zero(Weights)
97 Объявляет — float TotalWeight = 0.0f;
98 Цикл — for (int32 WeightIdx = 0; WeightIdx < Mu; WeightIdx++)
100   Объявляет — float Weight = FMath::Loge((float)SampleNum / 2 + 0.5f) - FMath::Loge((float)WeightIdx + 1);
101   Записывает в Weights[WeightIdx] значение Weight
102   Обновляет TotalWeight операцией += с Weight
107 Цикл — for (int32 WeightIdx = 0; WeightIdx < Mu; WeightIdx++)
109   Обновляет Weights[WeightIdx] операцией /= с TotalWeight
114 Объявляет — float SquaredTotalWeight = 0.0f;
115 Цикл — for (int32 WeightIdx = 0; WeightIdx < Mu; WeightIdx++)
117   Обновляет SquaredTotalWeight операцией += с FMath::Square(Weights[WeightIdx])
120 Записывает в MuEff значение 1.0f / SquaredTotalWeight
122 Вызывает Sample(OutSamples)
```

<a id="sym-253955"></a>

## UE::Learning::ArgSort

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningCMAOptimizer.cpp, строка 125 · function

```
void UE::Learning::ArgSort(TLearningArrayView<1,int32> OutValueOrder,const TLearningArrayView<1,const float> Values)
```

AST · строки 125–138

```
129 Цикл — for (int32 Idx = 0; Idx < Values.Num(); Idx++)
131   Записывает в OutValueOrder[Idx] значение Idx
134 Вызывает TArrayView<int32>(OutValueOrder.GetData(), OutValueOrder.Num()).Sort([Values](const int32& Lhs, const int32& Rhs) { return Values[Lhs] < Values[Rhs]; })
```

<a id="sym-253956"></a>

## UE::Learning::ArgSort::__anonbcff08190102

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningCMAOptimizer.cpp, строка 135 · function

```
UE::Learning::ArgSort::__anonbcff08190102(const int32& Lhs, const int32& Rhs)
```

Лямбда AST · строки 135–137

```
134 Захват лямбды — [Values]
136 Возвращает Values[Lhs] < Values[Rhs]
```

<a id="sym-253957"></a>

## UE::Learning::FCMAOptimizer::Update

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningCMAOptimizer.cpp, строка 140 · function

```
void UE::Learning::FCMAOptimizer::Update(TLearningArrayView<2,float> InOutSamples,const TLearningArrayView<1,const float> Losses,const ELogSetting LogSettings)
```

AST · строки 140–315

```
145 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Learning::FCMAOptimizer::Update)
147 Вызывает Array::Check(InOutSamples)
148 Вызывает Array::Check(Losses)
150 Объявляет — const int32 DimNum = InOutSamples.Num<1>();
151 Объявляет — const int32 SampleNum = InOutSamples.Num<0>();
155 Операция — Iterations++
159 Объявляет — const float CC = (4 + MuEff / DimNum) / (DimNum + 4 + 2 * MuEff / DimNum);
160 Объявляет — const float CS = (MuEff + 2) / (DimNum + MuEff + 5);
161 Объявляет — const float C1 = 2 / (FMath::Square(DimNum + 1.3f) + DimNum);
162 Объявляет — const float Cmu = FMath::Min( 1 - C1, 2 * (MuEff - 2 + 1 / MuEff) / (FMath::Square(DimNum + 2) + MuEff));
165 Объявляет — const float Damps = 2 * MuEff / SampleNum + 0.3f + CS;
166 Объявляет — const float CN = CS / Damps;
170 Вызывает ArgSort(LossRanking, Losses)
172 Объявляет — float AvgLoss = 0.0f;
173 Цикл — for (int32 LossIdx = 0; LossIdx < SampleNum; LossIdx++)
175   Обновляет AvgLoss операцией += с Losses[LossIdx] / SampleNum
178 Если (LogSettings != ELogSetting::Silent)
180   Вызывает UE_LOGF(LogLearning, Display, "CMA Iteration %6i | Avg Loss: %5.3f | Best Loss: %5.3f | Sigma: %5.3f", Iterations, AvgLoss, (float)Losses[LossRanking[0]], Sigma)
187 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Learning::FCMAOptimizer::Update::AdjustMean)
189 Ветка препроцессора — #if UE_LEARNING_ISPC
190   Вызывает ispc::LearningAdjustCMAMean( Mean.GetData(), OldMean.GetData(), Weights.GetData(), LossRanking.GetData(), InOutSamples.GetData(), Mu, DimNum)
198   Ветка препроцессора — #else
199     Вызывает Array::Copy(OldMean, Mean)
200     Вызывает Array::Zero(Mean)
202     Цикл — for (int32 LossIdx = 0; LossIdx < Mu; LossIdx++)
204       Объявляет — const float LossWeight = Weights[LossIdx];
205       Объявляет — const int32 ControlIdx = LossRanking[LossIdx];
207       Цикл — for (int32 DimIdx = 0; DimIdx < DimNum; DimIdx++)
209         Обновляет Mean[DimIdx] операцией += с LossWeight * InOutSamples[ControlIdx][DimIdx]
218 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Learning::FCMAOptimizer::Update::ComputeUpdateDirection)
220 Ветка препроцессора — #if UE_LEARNING_ISPC
221   Вызывает ispc::LearningComputeCMAUpdateDirection( UpdateDirection.GetData(), Mean.GetData(), OldMean.GetData(), CovarianceInverseSqrt.GetData(), Mean.Num())
227   Ветка препроцессора — #else
228     Записывает в OutEigenVector(UpdateDirection).noalias() значение InEigenColMatrix(CovarianceInverseSqrt) * (InEigenVector(Mean) - InEigenVector(OldMean))
234 Объявляет — bool bHsig = false;
237 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Learning::FCMAOptimizer::Update::UpdatePaths)
239 Объявляет — float SumSquarePs = 0.0f;
241 Объявляет — float CSN = FMath::Sqrt(CS * (2 - CS) * MuEff) / Sigma;
242 Цикл — for (int32 DimIdx = 0; DimIdx < DimNum; DimIdx++)
244   Записывает в PathSigma[DimIdx] значение (1 - CS) * PathSigma[DimIdx] + CSN * UpdateDirection[DimIdx]
247 Объявляет — float CCN = FMath::Sqrt(CC * (2 - CC) * MuEff) / Sigma;
249 Записывает в SumSquarePs значение 0.0f
250 Цикл — for (int32 DimIdx = 0; DimIdx < DimNum; DimIdx++)
252   Обновляет SumSquarePs операцией += с FMath::Square(PathSigma[DimIdx])
255 Записывает в bHsig значение (SumSquarePs / DimNum / (1 - FMath::Pow(1 - CS, 2 * Iterations)) < 2 + 4.0f / (DimNum + 1))
259 Цикл — for (int32 DimIdx = 0; DimIdx < DimNum; DimIdx++)
261   Записывает в PathCovariance[DimIdx] значение (1 - CC) * PathCovariance[DimIdx] + CCN * ((float)bHsig) * (Mean[DimIdx] - OldMean[DimIdx])
268 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Learning::FCMAOptimizer::Update::UpdateCovariance)
271 Объявляет — const float C1A = C1 * (1 - (1 - FMath::Square((float)bHsig)) * CC * (2 - CC));
272 Объявляет — const float Scale = 1.0f - C1A - Cmu;
274 Ветка препроцессора — #if UE_LEARNING_ISPC
275   Вызывает ispc::LearningUpdateCMACovariance( Covariance.GetData(), PathCovariance.GetData(), Scale, C1, DimNum)
281   Ветка препроцессора — #else
282     Цикл — for (int32 DimX = 0; DimX < DimNum; DimX++)
284       Цикл — for (int32 DimY = 0; DimY < DimNum; DimY++)
286         Записывает в Covariance[DimX][DimY] значение Scale * Covariance[DimX][DimY] + C1 * PathCovariance[DimX] * PathCovariance[DimY]
291 Объявляет — float SumSquarePs = 0.0f;
292 Цикл — for (int32 DimIdx = 0; DimIdx < DimNum; DimIdx++)
294   Обновляет SumSquarePs операцией += с FMath::Square(PathSigma[DimIdx])
297 Обновляет Sigma операцией *= с FMath::Exp(FMath::Min(1.0f, CN * (SumSquarePs / DimNum - 1) / 2))
302 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Learning::FCMAOptimizer::Update::SamplingTransform)
304 Объявляет — Eigen::SelfAdjointEigenSolver<Eigen::MatrixXf> EigenSolver(InEigenColMatrix(Covariance));
305 Вызывает check(EigenSolver.info() == Eigen::Success)
307 Записывает в OutEigenColMatrix(CovarianceTransform).noalias() значение EigenSolver.eigenvectors() * EigenSolver.eigenvalues().cwiseMax(0).cwiseSqrt().asDiagonal()
308 Записывает в OutEigenColMatrix(CovarianceInverseSqrt).noalias() значение EigenSolver.operatorInverseSqrt()
311 Вызывает Array::Check(CovarianceTransform)
312 Вызывает Array::Check(CovarianceInverseSqrt)
314 Вызывает Sample(InOutSamples)
```

<a id="sym-253958"></a>

## UE::Learning::FResetInstanceBuffer::Reserve

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningCompletion.cpp, строка 7 · function

```
void UE::Learning::FResetInstanceBuffer::Reserve(const int32 InMaxInstanceNum)
```

Передаёт управление ResetInstances.Reserve с аргументами InMaxInstanceNum. Сам вызов записан как отдельная инструкция.

AST · строки 7–10

```
9 Вызывает ResetInstances.Reserve(InMaxInstanceNum)
```

<a id="sym-253959"></a>

## UE::Learning::FResetInstanceBuffer::SetResetInstances

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningCompletion.cpp, строка 12 · function

```
void UE::Learning::FResetInstanceBuffer::SetResetInstances(const FIndexSet Instances)
```

AST · строки 12–22

```
14 Вызывает ResetInstances.Reset()
15 Перебор — for (const int32 InstanceIdx : Instances)
17   Вызывает ResetInstances.Add(InstanceIdx)
20 Записывает в ResetInstancesSet значение ResetInstances
21 Вызывает ResetInstancesSet.TryMakeSlice()
```

<a id="sym-253960"></a>

## UE::Learning::FResetInstanceBuffer::SetResetInstancesFromCompletions

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningCompletion.cpp, строка 24 · function

```
void UE::Learning::FResetInstanceBuffer::SetResetInstancesFromCompletions(const TLearningArrayView<1,const ECompletionMode> Completions,const FIndexSet Instances)
```

AST · строки 24–37

```
26 Вызывает ResetInstances.Reset()
27 Перебор — for (const int32 InstanceIdx : Instances)
29   Если (Completions[InstanceIdx] != ECompletionMode::Running)
31     Вызывает ResetInstances.Add(InstanceIdx)
35 Записывает в ResetInstancesSet значение ResetInstances
36 Вызывает ResetInstancesSet.TryMakeSlice()
```

<a id="sym-253961"></a>

## UE::Learning::FResetInstanceBuffer::GetResetInstanceNum

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningCompletion.cpp, строка 39 · function

```
const int32 UE::Learning::FResetInstanceBuffer::GetResetInstanceNum() const
```

Возвращает результат ResetInstances.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–39

```
39 Возвращает ResetInstances.Num()
```

<a id="sym-253962"></a>

## UE::Learning::FResetInstanceBuffer::GetResetInstancesArray

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningCompletion.cpp, строка 41 · function

```
const TArray<int32> & UE::Learning::FResetInstanceBuffer::GetResetInstancesArray() const
```

Границы Ctags · строки 41–41

```
41 Возвращает ResetInstances
```

<a id="sym-253963"></a>

## UE::Learning::FResetInstanceBuffer::GetResetInstances

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningCompletion.cpp, строка 43 · function

```
const FIndexSet UE::Learning::FResetInstanceBuffer::GetResetInstances() const
```

AST · строки 43–43

```
43 Возвращает ResetInstancesSet
```

<a id="sym-253964"></a>

## UE::Learning::Completion::CompletionModeString

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningCompletion.cpp, строка 47 · function

```
const TCHAR * UE::Learning::Completion::CompletionModeString(const ECompletionMode Completion)
```

AST · строки 47–56

```
49 Выбор ветви — switch (Completion)
51   Ветка ECompletionMode::Running
51     Возвращает TEXT("Running")
52   Ветка ECompletionMode::Truncated
52     Возвращает TEXT("Truncated")
53   Ветка ECompletionMode::Terminated
53     Возвращает TEXT("Terminated")
54   Ветка default
54     Вызывает checkNoEntry()
54     Возвращает TEXT("Unknown")
```

<a id="sym-253965"></a>

## UE::Learning::Completion::Or

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningCompletion.cpp, строка 58 · function

```
ECompletionMode UE::Learning::Completion::Or(const ECompletionMode Lhs,const ECompletionMode Rhs)
```

AST · строки 58–69

```
60 Если ((Lhs == ECompletionMode::Running && Rhs != ECompletionMode::Running) || (Lhs == ECompletionMode::Truncated && Rhs == ECompletionMode::Terminated))
63   Возвращает Rhs
65 Иначе
67   Возвращает Lhs
```

<a id="sym-253966"></a>

## UE::Learning::Completion::EvaluateEndOfEpisodeCompletions

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningCompletion.cpp, строка 71 · function

```
void UE::Learning::Completion::EvaluateEndOfEpisodeCompletions(TLearningArrayView<1,ECompletionMode> InOutCompletions,const TLearningArrayView<1,const int32> EpisodeStepNums,const int32 EpisodeMaxStepNum,const FIndexSet Instances)
```

AST · строки 71–81

```
77 Перебор — for (const int32 InstanceIdx : Instances)
79   Записывает в InOutCompletions[InstanceIdx] значение EpisodeStepNums[InstanceIdx] == EpisodeMaxStepNum ? ECompletionMode::Truncated : ECompletionMode::Running
```

<a id="sym-253967"></a>

## UE::Learning::FNeuralNetworkCritic::FNeuralNetworkCritic

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningCritic.cpp, строка 7 · function

```
UE::Learning::FNeuralNetworkCritic::FNeuralNetworkCritic(const int32 InMaxInstanceNum,const int32 InObservationEncodedNum,const int32 InMemoryStateNum,const TSharedPtr<FNeuralNetwork> & InNeuralNetwork,const FNeuralNetworkInferenceSettings & InInferenceSettings)
```

AST · строки 7–23

```
13 Инициализирует — : ObservationEncodedNum(InObservationEncodedNum) , MemoryStateNum(InMemoryStateNum)
16 Вызывает check(InNeuralNetwork->GetInputSize() == ObservationEncodedNum + MemoryStateNum)
17 Вызывает check(InNeuralNetwork->GetOutputSize() == 1)
19 Вызывает Input.SetNumUninitialized({ InMaxInstanceNum, ObservationEncodedNum + MemoryStateNum })
20 Вызывает Array::Zero(Input)
22 Записывает в NeuralNetworkFunction значение MakeShared<FNeuralNetworkFunction>(InMaxInstanceNum, InNeuralNetwork, InInferenceSettings)
```

<a id="sym-253968"></a>

## UE::Learning::FNeuralNetworkCritic::Evaluate

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningCritic.cpp, строка 25 · function

```
void UE::Learning::FNeuralNetworkCritic::Evaluate(TLearningArrayView<1,float> OutputReturns,const TLearningArrayView<2,const float> InputObservationVectorsEncoded,const TLearningArrayView<2,const float> InputMemoryState,const FIndexSet Instances)
```

AST · строки 25–52

```
31 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Learning::FNeuralNetworkCritic::Evaluate)
33 Вызывает Array::Check(InputObservationVectorsEncoded, Instances)
34 Вызывает Array::Check(InputMemoryState, Instances)
38 Перебор — for (const int32 InstanceIdx : Instances)
40   Вызывает Array::Copy(Input[InstanceIdx].Slice(0, ObservationEncodedNum), InputObservationVectorsEncoded[InstanceIdx])
41   Вызывает Array::Copy(Input[InstanceIdx].Slice(ObservationEncodedNum, MemoryStateNum), InputMemoryState[InstanceIdx])
46 Вызывает NeuralNetworkFunction->Evaluate( TLearningArrayView<2, float>(OutputReturns.GetData(), { OutputReturns.Num(), 1 }), Input, Instances)
51 Вызывает Array::Check(OutputReturns, Instances)
```

<a id="sym-253969"></a>

## UE::Learning::FNeuralNetworkCritic::UpdateNeuralNetwork

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningCritic.cpp, строка 54 · function

```
void UE::Learning::FNeuralNetworkCritic::UpdateNeuralNetwork(const TSharedPtr<FNeuralNetwork> & NewNeuralNetwork)
```

Передаёт управление NeuralNetworkFunction->UpdateNeuralNetwork с аргументами NewNeuralNetwork. Сам вызов записан как отдельная инструкция.

AST · строки 54–57

```
56 Вызывает NeuralNetworkFunction->UpdateNeuralNetwork(NewNeuralNetwork)
```

<a id="sym-253970"></a>

## UE::Learning::FNeuralNetworkCritic::GetNeuralNetwork

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningCritic.cpp, строка 59 · function

```
const TSharedPtr<FNeuralNetwork> & UE::Learning::FNeuralNetworkCritic::GetNeuralNetwork() const
```

Возвращает результат NeuralNetworkFunction->GetNeuralNetwork без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 59–62

```
61 Возвращает NeuralNetworkFunction->GetNeuralNetwork()
```

<a id="sym-253971"></a>

## Eigen::ComputationInfoString

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningEigen.h, строка 77 · function

```
const TCHAR * Eigen::ComputationInfoString(ComputationInfo Info)
```

AST · строки 77–87

```
79 Выбор ветви — switch (Info)
81   Ветка ComputationInfo::InvalidInput
81     Возвращает TEXT("Invalid Input")
82   Ветка ComputationInfo::NoConvergence
82     Возвращает TEXT("No Convergence")
83   Ветка ComputationInfo::NumericalIssue
83     Возвращает TEXT("Numerical Issues")
84   Ветка ComputationInfo::Success
84     Возвращает TEXT("Success")
85   Ветка default
85     Возвращает TEXT("Unknown")
```

<a id="sym-253972"></a>

## UE::Learning::FrameAttribute::Private::ApproxAcos

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 18 · function

```
float UE::Learning::FrameAttribute::Private::ApproxAcos(const float X)
```

AST · строки 18–24

```
20 Объявляет — const float Y = FMath::Abs(X);
21 Объявляет — const float P = -0.1565827 * Y + 1.570796;
22 Объявляет — const float Q = P * FMath::Sqrt(FMath::Max(1.0 - Y, 0.0));
23 Возвращает X >= 0.0 ? Q : UE_PI - Q
```

<a id="sym-253973"></a>

## UE::Learning::FrameAttribute::Private::InertializationPartialIntegral

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 26 · function

```
float UE::Learning::FrameAttribute::Private::InertializationPartialIntegral(const float X,const float V,const float Time,const float BlendTime)
```

AST · строки 26–37

```
32 Объявляет — const float Z = FMath::Max(BlendTime, UE_SMALL_NUMBER);
33 Объявляет — const float T = FMath::Clamp(Time / Z, 0.0f, 1.0f);
34 Возвращает X * ((Z / 2) * T * T * T * T - Z * T * T * T + Z * T) + V * (((Z * Z) / 4) * T * T * T * T - ((2 * Z * Z) / 3) * T * T * T + ((Z * Z) / 2) * T * T)
```

<a id="sym-253974"></a>

## UE::Learning::FrameAttribute::Private::InertializationFullIntegral

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 39 · function

```
float UE::Learning::FrameAttribute::Private::InertializationFullIntegral(const float X,const float V,const float BlendTime)
```

AST · строки 39–46

```
44 Объявляет — const float Z = FMath::Max(BlendTime, UE_SMALL_NUMBER);
45 Возвращает X * (Z / 2) + V * ((Z * Z) / 12)
```

<a id="sym-253975"></a>

## UE::Learning::FrameAttribute::Private::InertializationPosition

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 48 · function

```
float UE::Learning::FrameAttribute::Private::InertializationPosition(const float X,const float V,const float Time,const float BlendTime)
```

AST · строки 48–57

```
54 Объявляет — const float Z = FMath::Max(BlendTime, UE_SMALL_NUMBER);
55 Объявляет — const float T = FMath::Clamp(Time / Z, 0.0f, 1.0f);
56 Возвращает X * (2 * T * T * T - 3 * T * T + 1) + V * (Z * T * T * T - Z * 2 * T * T + Z * T)
```

<a id="sym-253976"></a>

## UE::Learning::FrameAttribute::Private::InertializationVelocity

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 59 · function

```
float UE::Learning::FrameAttribute::Private::InertializationVelocity(const float X,const float V,const float Time,const float BlendTime)
```

AST · строки 59–68

```
65 Объявляет — const float Z = FMath::Max(BlendTime, UE_SMALL_NUMBER);
66 Объявляет — const float T = FMath::Clamp(Time / Z, 0.0f, 1.0f);
67 Возвращает X * ((6 / Z) * T * T - (6 / Z) * T) + V * (3 * T * T - 4 * T + 1)
```

<a id="sym-253977"></a>

## UE::Learning::FrameAttribute::Private::InertializationPositionIntersectionTime

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 70 · function

```
float UE::Learning::FrameAttribute::Private::InertializationPositionIntersectionTime(const float X,const float V,const float BlendTime)
```

AST · строки 70–77

```
75 Объявляет — const float Z = FMath::Max(BlendTime, UE_SMALL_NUMBER);
76 Возвращает (-Z * X) / (2 * X + Z * V)
```

<a id="sym-253978"></a>

## UE::Learning::FrameAttribute::Private::InertializationVelocityIntersectionTime

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 79 · function

```
float UE::Learning::FrameAttribute::Private::InertializationVelocityIntersectionTime(const float X,const float V,const float BlendTime)
```

AST · строки 79–86

```
84 Объявляет — const float Z = FMath::Max(BlendTime, UE_SMALL_NUMBER);
85 Возвращает (Z * Z * V) / (6 * X + 3 * Z * V)
```

<a id="sym-253979"></a>

## UE::Learning::FrameAttribute::Private::InertializationAccelerationIntersectionTime

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 88 · function

```
float UE::Learning::FrameAttribute::Private::InertializationAccelerationIntersectionTime(const float X,const float V,const float BlendTime)
```

AST · строки 88–95

```
93 Объявляет — const float Z = FMath::Max(BlendTime, UE_SMALL_NUMBER);
94 Возвращает (3 * Z * X + 2 * Z * Z * V) / (6 * X + 3 * Z * V)
```

<a id="sym-253980"></a>

## UE::Learning::FrameAttribute::Private::InertializationMaximumPositionMagnitude

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 97 · function

```
float UE::Learning::FrameAttribute::Private::InertializationMaximumPositionMagnitude(const float X,const float V,const float BlendTime)
```

AST · строки 97–107

```
102 Объявляет — const float Z = FMath::Max(BlendTime, UE_SMALL_NUMBER);
103 Объявляет — const float T = InertializationVelocityIntersectionTime(X, V, Z);
105 Возвращает T > 0.0f && T < Z ? FMath::Max(FMath::Abs(X), FMath::Abs(InertializationPosition(X, V, T, Z))) : FMath::Abs(X)
```

<a id="sym-253981"></a>

## UE::Learning::FrameAttribute::Private::InertializationMaximumVelocityMagnitude

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 109 · function

```
float UE::Learning::FrameAttribute::Private::InertializationMaximumVelocityMagnitude(const float X,const float V,const float BlendTime)
```

AST · строки 109–119

```
114 Объявляет — const float Z = FMath::Max(BlendTime, UE_SMALL_NUMBER);
115 Объявляет — const float T = InertializationAccelerationIntersectionTime(X, V, Z);
117 Возвращает T > 0.0f && T < Z ? FMath::Max(FMath::Abs(V), FMath::Abs(InertializationVelocity(X, V, T, Z))) : FMath::Abs(V)
```

<a id="sym-253982"></a>

## UE::Learning::FrameAttribute::Private::InertializationIntegralMagnitude

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 121 · function

```
float UE::Learning::FrameAttribute::Private::InertializationIntegralMagnitude(const float X,const float V,const float BlendTime)
```

AST · строки 121–134

```
126 Объявляет — const float Z = FMath::Max(BlendTime, UE_SMALL_NUMBER);
127 Объявляет — const float T = InertializationPositionIntersectionTime(X, V, Z);
128 Объявляет — const float IntegralT = InertializationPartialIntegral(X, V, T, Z);
129 Объявляет — const float IntegralZ = InertializationFullIntegral(X, V, Z);
131 Возвращает T > 0.0f && T < Z ? FMath::Abs(IntegralZ - IntegralT) + FMath::Abs(IntegralT) : FMath::Abs(IntegralZ)
```

<a id="sym-253983"></a>

## UE::Learning::FrameAttribute::Private::FindMinimum

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 136 · function

```
bool UE::Learning::FrameAttribute::Private::FindMinimum(int32 & OutChannelIdx,int32 & OutFrameIdx,float & OutMinimumValue,const TLearningArrayView<2,const float> Values)
```

AST · строки 136–173

```
142 Ветка препроцессора — #if UE_LEARNING_ISPC
143   Возвращает ispc::LearningFrameAttributeFindMinimum( OutChannelIdx, OutFrameIdx, OutMinimumValue, Values.GetData(), Values.Num<0>(), Values.Num<1>())
150   Ветка препроцессора — #else
151     Записывает в OutChannelIdx значение INDEX_NONE
152     Записывает в OutFrameIdx значение INDEX_NONE
153     Записывает в OutMinimumValue значение UE_MAX_FLT
155     Объявляет — const int32 ChannelNum = Values.Num<0>();
156     Объявляет — const int32 FrameNum = Values.Num<1>();
158     Цикл — for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++)
160       Цикл — for (int32 FrameIdx = 0; FrameIdx < FrameNum; FrameIdx++)
162         Если (Values[ChannelIdx][FrameIdx] < OutMinimumValue)
164           Записывает в OutChannelIdx значение ChannelIdx
165           Записывает в OutFrameIdx значение FrameIdx
166           Записывает в OutMinimumValue значение Values[ChannelIdx][FrameIdx]
171     Возвращает OutChannelIdx != INDEX_NONE
```

<a id="sym-253984"></a>

## UE::Learning::FrameAttribute::Private::FindMaximum

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 175 · function

```
bool UE::Learning::FrameAttribute::Private::FindMaximum(int32 & OutChannelIdx,int32 & OutFrameIdx,float & OutMaximumValue,const TLearningArrayView<2,const float> Values)
```

AST · строки 175–212

```
181 Ветка препроцессора — #if UE_LEARNING_ISPC
182   Возвращает ispc::LearningFrameAttributeFindMaximum( OutChannelIdx, OutFrameIdx, OutMaximumValue, Values.GetData(), Values.Num<0>(), Values.Num<1>())
189   Ветка препроцессора — #else
190     Записывает в OutChannelIdx значение INDEX_NONE
191     Записывает в OutFrameIdx значение INDEX_NONE
192     Записывает в OutMaximumValue значение -UE_MAX_FLT
194     Объявляет — const int32 ChannelNum = Values.Num<0>();
195     Объявляет — const int32 FrameNum = Values.Num<1>();
197     Цикл — for (int32 ChannelIdx = 0; ChannelIdx < ChannelNum; ChannelIdx++)
199       Цикл — for (int32 FrameIdx = 0; FrameIdx < FrameNum; FrameIdx++)
201         Если (Values[ChannelIdx][FrameIdx] > OutMaximumValue)
203           Записывает в OutChannelIdx значение ChannelIdx
204           Записывает в OutFrameIdx значение FrameIdx
205           Записывает в OutMaximumValue значение Values[ChannelIdx][FrameIdx]
210     Возвращает OutChannelIdx != INDEX_NONE
```

<a id="sym-253985"></a>

## UE::Learning::FrameAttribute::Private::Zero

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 214 · function

```
void UE::Learning::FrameAttribute::Private::Zero(TLearningArrayView<1,float> Out)
```

AST · строки 214–225

```
216 Ветка препроцессора — #if UE_LEARNING_ISPC
217   Вызывает ispc::LearningFrameAttributeZero(Out.GetData(), Out.Num())
218   Ветка препроцессора — #else
219     Объявляет — const int32 ValueNum = Out.Num();
220     Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
222       Записывает в Out[ValueIdx] значение 0.0f
```

<a id="sym-253986"></a>

## UE::Learning::FrameAttribute::Private::Set

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 227 · function

```
void UE::Learning::FrameAttribute::Private::Set(TLearningArrayView<1,float> Out,const float Value)
```

AST · строки 227–238

```
229 Ветка препроцессора — #if UE_LEARNING_ISPC
230   Вызывает ispc::LearningFrameAttributeSet(Out.GetData(), Out.Num(), Value)
231   Ветка препроцессора — #else
232     Объявляет — const int32 ValueNum = Out.Num();
233     Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
235       Записывает в Out[ValueIdx] значение Value
```

<a id="sym-253987"></a>

## UE::Learning::FrameAttribute::Private::Copy

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 240 · function

```
void UE::Learning::FrameAttribute::Private::Copy(TLearningArrayView<1,float> Out,const TLearningArrayView<1,const float> In)
```

AST · строки 240–253

```
242 Вызывает check(Out.Num() == In.Num())
244 Ветка препроцессора — #if UE_LEARNING_ISPC
245   Вызывает ispc::LearningFrameAttributeCopy(Out.GetData(), In.GetData(), Out.Num())
246   Ветка препроцессора — #else
247     Объявляет — const int32 ValueNum = Out.Num();
248     Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
250       Записывает в Out[ValueIdx] значение In[ValueIdx]
```

<a id="sym-253988"></a>

## UE::Learning::FrameAttribute::Private::Equal

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 255 · function

```
bool UE::Learning::FrameAttribute::Private::Equal(const TLearningArrayView<1,const float> Lhs,const TLearningArrayView<1,const float> Rhs)
```

AST · строки 255–269

```
257 Вызывает check(Lhs.Num() == Rhs.Num())
259 Ветка препроцессора — #if UE_LEARNING_ISPC
260   Возвращает ispc::LearningFrameAttributeEqual(Lhs.GetData(), Rhs.GetData(), Lhs.Num())
261   Ветка препроцессора — #else
262     Объявляет — const int32 ValueNum = Lhs.Num();
263     Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
265       Если (Lhs[ValueIdx] != Rhs[ValueIdx])
265         Возвращает false
267     Возвращает true
```

<a id="sym-253989"></a>

## UE::Learning::FrameAttribute::Private::Select

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 271 · function

```
void UE::Learning::FrameAttribute::Private::Select(TLearningArrayView<1,float> Out,const TLearningArrayView<1,const float> Cond,const TLearningArrayView<1,const float> True,const TLearningArrayView<1,const float> False)
```

AST · строки 271–291

```
273 Вызывает check(Out.Num() == Cond.Num())
274 Вызывает check(Out.Num() == True.Num())
275 Вызывает check(Out.Num() == False.Num())
277 Ветка препроцессора — #if UE_LEARNING_ISPC
278   Вызывает ispc::LearningFrameAttributeSelect( Out.GetData(), Cond.GetData(), True.GetData(), False.GetData(), Out.Num())
284   Ветка препроцессора — #else
285     Объявляет — const int32 ValueNum = Out.Num();
286     Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
288       Записывает в Out[ValueIdx] значение Cond[ValueIdx] ? True[ValueIdx] : False[ValueIdx]
```

<a id="sym-253990"></a>

## UE::Learning::FrameAttribute::Private::Add

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 293 · function

```
void UE::Learning::FrameAttribute::Private::Add(TLearningArrayView<1,float> Out,const TLearningArrayView<1,const float> Lhs,const TLearningArrayView<1,const float> Rhs)
```

AST · строки 293–311

```
295 Вызывает check(Out.Num() == Lhs.Num())
296 Вызывает check(Out.Num() == Rhs.Num())
298 Ветка препроцессора — #if UE_LEARNING_ISPC
299   Вызывает ispc::LearningFrameAttributeAdd( Out.GetData(), Lhs.GetData(), Rhs.GetData(), Out.Num())
304   Ветка препроцессора — #else
305     Объявляет — const int32 ValueNum = Out.Num();
306     Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
308       Записывает в Out[ValueIdx] значение Lhs[ValueIdx] + Rhs[ValueIdx]
```

<a id="sym-253991"></a>

## UE::Learning::FrameAttribute::Private::Sub

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 313 · function

```
void UE::Learning::FrameAttribute::Private::Sub(TLearningArrayView<1,float> Out,const TLearningArrayView<1,const float> Lhs,const TLearningArrayView<1,const float> Rhs)
```

AST · строки 313–331

```
315 Вызывает check(Out.Num() == Lhs.Num())
316 Вызывает check(Out.Num() == Rhs.Num())
318 Ветка препроцессора — #if UE_LEARNING_ISPC
319   Вызывает ispc::LearningFrameAttributeSub( Out.GetData(), Lhs.GetData(), Rhs.GetData(), Out.Num())
324   Ветка препроцессора — #else
325     Объявляет — const int32 ValueNum = Out.Num();
326     Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
328       Записывает в Out[ValueIdx] значение Lhs[ValueIdx] - Rhs[ValueIdx]
```

<a id="sym-253992"></a>

## UE::Learning::FrameAttribute::Private::Mul

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 333 · function

```
void UE::Learning::FrameAttribute::Private::Mul(TLearningArrayView<1,float> Out,const TLearningArrayView<1,const float> Lhs,const TLearningArrayView<1,const float> Rhs)
```

AST · строки 333–351

```
335 Вызывает check(Out.Num() == Lhs.Num())
336 Вызывает check(Out.Num() == Rhs.Num())
338 Ветка препроцессора — #if UE_LEARNING_ISPC
339   Вызывает ispc::LearningFrameAttributeMul( Out.GetData(), Lhs.GetData(), Rhs.GetData(), Out.Num())
344   Ветка препроцессора — #else
345     Объявляет — const int32 ValueNum = Out.Num();
346     Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
348       Записывает в Out[ValueIdx] значение Lhs[ValueIdx] * Rhs[ValueIdx]
```

<a id="sym-253993"></a>

## UE::Learning::FrameAttribute::Private::Div

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 353 · function

```
void UE::Learning::FrameAttribute::Private::Div(TLearningArrayView<1,float> Out,const TLearningArrayView<1,const float> Lhs,const TLearningArrayView<1,const float> Rhs)
```

AST · строки 353–371

```
355 Вызывает check(Out.Num() == Lhs.Num())
356 Вызывает check(Out.Num() == Rhs.Num())
358 Ветка препроцессора — #if UE_LEARNING_ISPC
359   Вызывает ispc::LearningFrameAttributeDiv( Out.GetData(), Lhs.GetData(), Rhs.GetData(), Out.Num())
364   Ветка препроцессора — #else
365     Объявляет — const int32 ValueNum = Out.Num();
366     Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
368       Записывает в Out[ValueIdx] значение Lhs[ValueIdx] / Rhs[ValueIdx]
```

<a id="sym-253994"></a>

## UE::Learning::FrameAttribute::Private::Max

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 373 · function

```
void UE::Learning::FrameAttribute::Private::Max(TLearningArrayView<1,float> Out,const TLearningArrayView<1,const float> Lhs,const TLearningArrayView<1,const float> Rhs)
```

AST · строки 373–391

```
375 Вызывает check(Out.Num() == Lhs.Num())
376 Вызывает check(Out.Num() == Rhs.Num())
378 Ветка препроцессора — #if UE_LEARNING_ISPC
379   Вызывает ispc::LearningFrameAttributeMax( Out.GetData(), Lhs.GetData(), Rhs.GetData(), Out.Num())
384   Ветка препроцессора — #else
385     Объявляет — const int32 ValueNum = Out.Num();
386     Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
388       Записывает в Out[ValueIdx] значение FMath::Max(Lhs[ValueIdx], Rhs[ValueIdx])
```

<a id="sym-253995"></a>

## UE::Learning::FrameAttribute::Private::Min

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 393 · function

```
void UE::Learning::FrameAttribute::Private::Min(TLearningArrayView<1,float> Out,const TLearningArrayView<1,const float> Lhs,const TLearningArrayView<1,const float> Rhs)
```

AST · строки 393–411

```
395 Вызывает check(Out.Num() == Lhs.Num())
396 Вызывает check(Out.Num() == Rhs.Num())
398 Ветка препроцессора — #if UE_LEARNING_ISPC
399   Вызывает ispc::LearningFrameAttributeMin( Out.GetData(), Lhs.GetData(), Rhs.GetData(), Out.Num())
404   Ветка препроцессора — #else
405     Объявляет — const int32 ValueNum = Out.Num();
406     Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
408       Записывает в Out[ValueIdx] значение FMath::Min(Lhs[ValueIdx], Rhs[ValueIdx])
```

<a id="sym-253996"></a>

## UE::Learning::FrameAttribute::Private::Dot

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 413 · function

```
void UE::Learning::FrameAttribute::Private::Dot(TLearningArrayView<1,float> InOut,const TLearningArrayView<1,const float> Lhs,const TLearningArrayView<1,const float> Rhs)
```

AST · строки 413–422

```
415 Вызывает check(InOut.Num() == Lhs.Num())
416 Вызывает check(InOut.Num() == Rhs.Num())
417 Объявляет — const int32 ValueNum = InOut.Num();
418 Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
420   Обновляет InOut[ValueIdx] операцией += с Lhs[ValueIdx] * Rhs[ValueIdx]
```

<a id="sym-253997"></a>

## UE::Learning::FrameAttribute::Private::Cross

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 424 · function

```
void UE::Learning::FrameAttribute::Private::Cross(TLearningArrayView<1,float> OutX,TLearningArrayView<1,float> OutY,TLearningArrayView<1,float> OutZ,const TLearningArrayView<1,const float> LhsX,const TLearningArrayView<1,const float> LhsY,const TLearningArrayView<1,const float> LhsZ,const TLearningArrayView<1,const float> RhsX,const TLearningArrayView<1,const float> RhsY,const TLearningArrayView<1,const float> RhsZ)
```

AST · строки 424–456

```
435 Вызывает check(OutX.Num() == OutY.Num())
436 Вызывает check(OutX.Num() == OutZ.Num())
437 Вызывает check(OutX.Num() == LhsX.Num())
438 Вызывает check(OutX.Num() == LhsY.Num())
439 Вызывает check(OutX.Num() == LhsZ.Num())
440 Вызывает check(OutX.Num() == RhsX.Num())
441 Вызывает check(OutX.Num() == RhsY.Num())
442 Вызывает check(OutX.Num() == RhsZ.Num())
444 Объявляет — const int32 ValueNum = OutX.Num();
446 Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
448   Объявляет — const FVector3f Lhs = FVector3f(LhsX[ValueIdx], LhsY[ValueIdx], LhsZ[ValueIdx]);
449   Объявляет — const FVector3f Rhs = FVector3f(RhsX[ValueIdx], RhsY[ValueIdx], RhsZ[ValueIdx]);
450   Объявляет — const FVector3f Out = Lhs.Cross(Rhs);
452   Записывает в OutX[ValueIdx] значение Out.X
453   Записывает в OutY[ValueIdx] значение Out.Y
454   Записывает в OutZ[ValueIdx] значение Out.Z
```

<a id="sym-253998"></a>

## UE::Learning::FrameAttribute::Private::Neg

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 458 · function

```
void UE::Learning::FrameAttribute::Private::Neg(TLearningArrayView<1,float> Out,const TLearningArrayView<1,const float> In)
```

AST · строки 458–466

```
460 Вызывает check(Out.Num() == In.Num())
461 Объявляет — const int32 ValueNum = Out.Num();
462 Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
464   Записывает в Out[ValueIdx] значение -In[ValueIdx]
```

<a id="sym-253999"></a>

## UE::Learning::FrameAttribute::Private::Inv

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 468 · function

```
void UE::Learning::FrameAttribute::Private::Inv(TLearningArrayView<1,float> Out,const TLearningArrayView<1,const float> In)
```

AST · строки 468–476

```
470 Вызывает check(Out.Num() == In.Num())
471 Объявляет — const int32 ValueNum = Out.Num();
472 Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
474   Записывает в Out[ValueIdx] значение 1.0f / In[ValueIdx]
```

<a id="sym-254000"></a>

## UE::Learning::FrameAttribute::Private::Abs

Plugins/Experimental/LearningCore/Source/Learning/Private/LearningFrameAttribute.cpp, строка 478 · function

```
void UE::Learning::FrameAttribute::Private::Abs(TLearningArrayView<1,float> Out,const TLearningArrayView<1,const float> In)
```

AST · строки 478–486

```
480 Вызывает check(Out.Num() == In.Num())
481 Объявляет — const int32 ValueNum = Out.Num();
482 Цикл — for (int32 ValueIdx = 0; ValueIdx < ValueNum; ValueIdx++)
484   Записывает в Out[ValueIdx] значение FMath::Abs(In[ValueIdx])
```

