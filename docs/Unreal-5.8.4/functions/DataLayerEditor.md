# DataLayerEditor

[Все модули](README.md)

## `` DataLayerEditorSubsystem:AddActorToDataLayer ``

Добавляет актор в слой данных.

@param       Actor           Актор для добавления в слой данных
@param       DataLayer       Слой данных, в который необходимо выполнить добавление
@return                              "true", если актор был добавлен.  "false" возвращается, если актор уже принадлежит слою данных.

Результат — `` bool ``.

Категория — DataLayers.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Actor `` | `` AActor* `` | — | — |
| `` DataLayer `` | `` UDataLayerInstance* `` | — | — |

`` /Script/DataLayerEditor.DataLayerEditorSubsystem:AddActorToDataLayer ``

## `` DataLayerEditorSubsystem:AddActorToDataLayers ``

Добавляет соответствующего актора в DataLayers.

@param       Actor           Актор, добавляемый в соответствующий DataLayers
@param       DataLayers      Действительный список DataLayers.
@return                              true, если хотя бы в один соответствующий DataLayers был добавлен актор.

Результат — `` bool ``.

Категория — DataLayers.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Actor `` | `` AActor* `` | — | — |
| `` DataLayers `` | `` TArray<UDataLayerInstance*> `` | out, reference, const | — |

`` /Script/DataLayerEditor.DataLayerEditorSubsystem:AddActorToDataLayers ``

## `` DataLayerEditorSubsystem:AddActorsToDataLayer ``

Добавление акторов в DataLayer

@param       Actors          Акторы для добавления в DataLayer
@param       DataLayer       Слой данных, в который необходимо выполнить добавление
@return                              "true", если хотя бы один актор был добавлен в слой данных.  "false" возвращается, если все акторы уже принадлежат к слою данных.

Результат — `` bool ``.

Категория — DataLayers.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Actors `` | `` TArray<AActor*> `` | out, reference, const | — |
| `` DataLayer `` | `` UDataLayerInstance* `` | — | — |

`` /Script/DataLayerEditor.DataLayerEditorSubsystem:AddActorsToDataLayer ``

## `` DataLayerEditorSubsystem:AddActorsToDataLayers ``

Добавить акторов в DataLayers

@param       Actors          Акторы, добавляемые в DataLayers
@param       DataLayers      Действительный список DataLayers.
@return                              true, если хотя бы в один DataLayers был добавлен хотя бы один актор.  возвращает false, если все акторы уже принадлежат к определённым DataLayers.

Результат — `` bool ``.

Категория — DataLayers.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Actors `` | `` TArray<AActor*> `` | out, reference, const | — |
| `` DataLayers `` | `` TArray<UDataLayerInstance*> `` | out, reference, const | — |

`` /Script/DataLayerEditor.DataLayerEditorSubsystem:AddActorsToDataLayers ``

## `` DataLayerEditorSubsystem:AddSelectedActorsToDataLayer ``

Добавляет выбранные акторы в слой данных.

@param       DataLayer       Слой данных DataLayer.
@return                              "true", если был добавлен хотя бы один актор.  false возвращается, если все выбранные акторы уже принадлежат слою данных.

Результат — `` bool ``.

Категория — DataLayers.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` DataLayer `` | `` UDataLayerInstance* `` | — | — |

`` /Script/DataLayerEditor.DataLayerEditorSubsystem:AddSelectedActorsToDataLayer ``

## `` DataLayerEditorSubsystem:AddSelectedActorsToDataLayers ``

Добавляет выбранных акторов в DataLayers.

@param       DataLayers      Действительный список DataLayers.
@return                              "true", если был добавлен хотя бы один актор.  возвращает false, если все выбранные акторы уже принадлежат к DataLayers.

Результат — `` bool ``.

Категория — DataLayers.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` DataLayers `` | `` TArray<UDataLayerInstance*> `` | out, reference, const | — |

`` /Script/DataLayerEditor.DataLayerEditorSubsystem:AddSelectedActorsToDataLayers ``

## `` DataLayerEditorSubsystem:AddToActorEditorContext ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — DataLayers.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InDataLayerInstance `` | `` UDataLayerInstance* `` | — | — |

`` /Script/DataLayerEditor.DataLayerEditorSubsystem:AddToActorEditorContext ``

## `` DataLayerEditorSubsystem:AppendActorsFromDataLayer ``

Добавляет все акторы, связанные с указанным слоем данных.

@param  DataLayer                       Слой данных, для которого необходимо найти акторы.
@param  InOutActors                     Список, в который будут добавлены найденные акторы.

Результат — `` void ``.

Категория — DataLayers.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` DataLayer `` | `` UDataLayerInstance* `` | — | — |
| `` InOutActors `` | `` TArray<AActor*> `` | out | — |

`` /Script/DataLayerEditor.DataLayerEditorSubsystem:AppendActorsFromDataLayer ``

## `` DataLayerEditorSubsystem:AppendActorsFromDataLayers ``

Добавляет все акторы, связанных С ЛЮБЫМ из указанных слоёв данных.

@param  DataLayers                      Слои данных, для которых необходимо найти акторы.
@param  InOutActors                     Список, в который будут добавлены найденные акторы.

Результат — `` void ``.

Категория — DataLayers.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` DataLayers `` | `` TArray<UDataLayerInstance*> `` | out, reference, const | — |
| `` InOutActors `` | `` TArray<AActor*> `` | out | — |

`` /Script/DataLayerEditor.DataLayerEditorSubsystem:AppendActorsFromDataLayers ``

## `` DataLayerEditorSubsystem:CreateDataLayer ``

В метаданных движка назначение этой функции не описано.

Результат — `` UDataLayerInstance* ``.

Флаги — Final, Native, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ParentDataLayer `` | `` UDataLayerInstance* `` | — | — |

`` /Script/DataLayerEditor.DataLayerEditorSubsystem:CreateDataLayer ``

## `` DataLayerEditorSubsystem:CreateDataLayerInstance ``

Создаёт объект UDataLayerInstance

@param       Parameters Параметры создания экземпляра слоя данных
@return      Новый созданный объект UDataLayerInstance

Результат — `` UDataLayerInstance* ``.

Категория — DataLayers.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Parameters `` | `` FDataLayerCreationParameters `` | out, reference, const | — |

`` /Script/DataLayerEditor.DataLayerEditorSubsystem:CreateDataLayerInstance ``

## `` DataLayerEditorSubsystem:DeleteDataLayer ``

Удаляет предоставленный DataLayer

@param DataLayerToDelete             Действительный DataLayer

Результат — `` void ``.

Категория — DataLayers.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` DataLayerToDelete `` | `` UDataLayerInstance* `` | — | — |

`` /Script/DataLayerEditor.DataLayerEditorSubsystem:DeleteDataLayer ``

## `` DataLayerEditorSubsystem:DeleteDataLayers ``

Удаляет все предоставленные DataLayer

@param DataLayersToDelete             Действительный список DataLayer.

Результат — `` void ``.

Категория — DataLayers.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` DataLayersToDelete `` | `` TArray<UDataLayerInstance*> `` | out, reference, const | — |

`` /Script/DataLayerEditor.DataLayerEditorSubsystem:DeleteDataLayers ``

## `` DataLayerEditorSubsystem:GetActorEditorContextCurrentExternalDataLayer ``

В метаданных движка назначение этой функции не описано.

Результат — `` UExternalDataLayerAsset* ``.

Категория — DataLayers.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/DataLayerEditor.DataLayerEditorSubsystem:GetActorEditorContextCurrentExternalDataLayer ``

## `` DataLayerEditorSubsystem:GetActorsFromDataLayer ``

Получает все акторы, связанные с указанным слоем данных. Является аналогом AppendActorsFromDataLayer с тем отличием, что возвращает, а не добавляет акторы.

@param  DataLayer                       Слой данных, для которого необходимо найти акторы.
@return                                         Список для назначения найденных акторов.

Результат — `` TArray<AActor*> ``.

Категория — DataLayers.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` DataLayer `` | `` UDataLayerInstance* `` | — | — |

`` /Script/DataLayerEditor.DataLayerEditorSubsystem:GetActorsFromDataLayer ``

## `` DataLayerEditorSubsystem:GetActorsFromDataLayers ``

Получает все акторы, связанные С ЛЮБЫМ из указанных слоёв DataLayer. Является аналогом AppendActorsFromDataLayers, с тем отличием, что возвращает, а не добавляет акторы.

@param  DataLayers                      Слои данных, для которых необходимо найти акторы.
@return                                         Список для назначения найденных акторов.

Результат — `` TArray<AActor*> ``.

Категория — DataLayers.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` DataLayers `` | `` TArray<UDataLayerInstance*> `` | out, reference, const | — |

`` /Script/DataLayerEditor.DataLayerEditorSubsystem:GetActorsFromDataLayers ``

## `` DataLayerEditorSubsystem:GetAllDataLayers ``

Возвращает все слои данных

Результат — `` TArray<UDataLayerInstance*> ``.

Категория — DataLayers.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/DataLayerEditor.DataLayerEditorSubsystem:GetAllDataLayers ``

## `` DataLayerEditorSubsystem:GetDataLayer ``

В метаданных движка назначение этой функции не описано.

Результат — `` UDataLayerInstance* ``.

Флаги — Final, Native, Public, HasOutParms, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ActorDataLayer `` | `` FActorDataLayer `` | out, reference, const | — |

`` /Script/DataLayerEditor.DataLayerEditorSubsystem:GetDataLayer ``

## `` DataLayerEditorSubsystem:GetDataLayerFromLabel ``

В метаданных движка назначение этой функции не описано.

Результат — `` UDataLayerInstance* ``.

Флаги — Final, Native, Public, HasOutParms, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` DataLayerLabel `` | `` FName `` | out, reference, const | — |

`` /Script/DataLayerEditor.DataLayerEditorSubsystem:GetDataLayerFromLabel ``

## `` DataLayerEditorSubsystem:GetDataLayerInstance ``

Получает UDataLayerInstance, связанный с DataLayerAsset

@param       DataLayerAsset  DataLayerAsset, связанный с UDataLayerInstance
@return                                      Возвращает UDataLayerInstance предоставленного DataLayerAsset

Результат — `` UDataLayerInstance* ``.

Категория — DataLayers.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` DataLayerAsset `` | `` UDataLayerAsset* `` | const | — |

`` /Script/DataLayerEditor.DataLayerEditorSubsystem:GetDataLayerInstance ``

## `` DataLayerEditorSubsystem:GetDataLayerInstances ``

Получает экземпляры UDataLayerInstances, связанные с каждым из ресурсов DataLayerAssets

@param       DataLayerAssets Массив ресурсов DataLayerAssets, связанных с экземплярами UDataLayerInstances
@return                                      Массив экземпляров UDataLayerInstances, соответствующих ресурсу DataLayerAsset в массиве DataLayerAssets

Результат — `` TArray<UDataLayerInstance*> ``.

Категория — DataLayers.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` DataLayerAssets `` | `` TArray<UDataLayerAsset*> `` | const | — |

`` /Script/DataLayerEditor.DataLayerEditorSubsystem:GetDataLayerInstances ``

## `` DataLayerEditorSubsystem:IsActorValidForDataLayer ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Флаги — Final, Native, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Actor `` | `` AActor* `` | — | — |

`` /Script/DataLayerEditor.DataLayerEditorSubsystem:IsActorValidForDataLayer ``

## `` DataLayerEditorSubsystem:IsActorValidForDataLayerInstances ``

Контроль нахождения указанного актора в соответствующем состоянии для взаимодействия с DataLayers

@param  Actor                           Проверяемый актор
@param  DataLayerInstances  Слои данных, используемые для проверки

Результат — `` bool ``.

Категория — DataLayers.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Actor `` | `` AActor* `` | — | — |
| `` DataLayerInstances `` | `` TArray<UDataLayerInstance*> `` | out, reference, const | — |

`` /Script/DataLayerEditor.DataLayerEditorSubsystem:IsActorValidForDataLayerInstances ``

## `` DataLayerEditorSubsystem:MakeAllDataLayersVisible ``

Установить true для видимости всех DataLayer

Результат — `` void ``.

Категория — DataLayers.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/DataLayerEditor.DataLayerEditorSubsystem:MakeAllDataLayersVisible ``

## `` DataLayerEditorSubsystem:RemoveActorFromAllDataLayers ``

Удаляет актора из всех DataLayers.

@param       Actor                   Изменяемый актор
@return                                      true, если актора можно изменять.

Результат — `` bool ``.

Категория — DataLayers.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Actor `` | `` AActor* `` | — | — |

`` /Script/DataLayerEditor.DataLayerEditorSubsystem:RemoveActorFromAllDataLayers ``

## `` DataLayerEditorSubsystem:RemoveActorFromDataLayer ``

Удаляет актора из указанного DataLayer.

@param       Actor                  Актор, который необходимо удалить из предоставленного DataLayer
@param       DataLayerToRemove       DataLayer для удаления актора
@return                                      Возвращает true, если актор был удалён из DataLayer.  false возвращается, если актор уже принадлежал DataLayer.

Результат — `` bool ``.

Категория — DataLayers.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Actor `` | `` AActor* `` | — | — |
| `` DataLayerToRemove `` | `` UDataLayerInstance* `` | — | — |

`` /Script/DataLayerEditor.DataLayerEditorSubsystem:RemoveActorFromDataLayer ``

## `` DataLayerEditorSubsystem:RemoveActorFromDataLayers ``

Удаляет соответствующего актора из DataLayers.

@param       Actor           Актор, удаляемый из соответствующего DataLayers
@param       DataLayers      Действительный список DataLayers.
@return                              true, если хотя бы из одного соответствующего DataLayers был удалён актор.

Результат — `` bool ``.

Категория — DataLayers.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Actor `` | `` AActor* `` | — | — |
| `` DataLayers `` | `` TArray<UDataLayerInstance*> `` | out, reference, const | — |

`` /Script/DataLayerEditor.DataLayerEditorSubsystem:RemoveActorFromDataLayers ``

## `` DataLayerEditorSubsystem:RemoveActorsFromAllDataLayers ``

Удаляет актора из всех DataLayers.

@param       Actor                   Изменяемые акторы
@return                                      true если любого актора можно изменять.

Результат — `` bool ``.

Категория — DataLayers.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Actors `` | `` TArray<AActor*> `` | out, reference, const | — |

`` /Script/DataLayerEditor.DataLayerEditorSubsystem:RemoveActorsFromAllDataLayers ``

## `` DataLayerEditorSubsystem:RemoveActorsFromDataLayer ``

Удаляет акторов из указанного DataLayer.

@param       Actors                  Акторы, которые необходимо удалить из предоставленного DataLayer
@param       DataLayerToRemove       DataLayer для удаления акторов
@return                                      Возвращает true, если хотя бы один актор был удалён из DataLayer.  "false" возвращается, если все акторы уже принадлежат к слою данных.

Результат — `` bool ``.

Категория — DataLayers.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Actors `` | `` TArray<AActor*> `` | out, reference, const | — |
| `` DataLayer `` | `` UDataLayerInstance* `` | — | — |

`` /Script/DataLayerEditor.DataLayerEditorSubsystem:RemoveActorsFromDataLayer ``

## `` DataLayerEditorSubsystem:RemoveActorsFromDataLayers ``

Удалить акторов из DataLayers

@param       Actors          Акторы, удаляемые из DataLayers
@param       DataLayers      Действительный список DataLayers.
@return                              Возвращает true, если хотя бы из одного DataLayers был удалён хотя бы один актор.  возвращает false, если ни один актор не принадлежат к каким-либо DataLayers.

Результат — `` bool ``.

Категория — DataLayers.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Actors `` | `` TArray<AActor*> `` | out, reference, const | — |
| `` DataLayers `` | `` TArray<UDataLayerInstance*> `` | out, reference, const | — |

`` /Script/DataLayerEditor.DataLayerEditorSubsystem:RemoveActorsFromDataLayers ``

## `` DataLayerEditorSubsystem:RemoveFromActorEditorContext ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — DataLayers.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InDataLayerInstance `` | `` UDataLayerInstance* `` | — | — |

`` /Script/DataLayerEditor.DataLayerEditorSubsystem:RemoveFromActorEditorContext ``

## `` DataLayerEditorSubsystem:RemoveSelectedActorsFromDataLayer ``

Удаляет выбранных акторов из DataLayer.

@param       DataLayer       Слой данных DataLayer.
@return                              "true", если был добавлен хотя бы один актор.  false возвращается, если все выбранные акторы уже принадлежат слою данных.

Результат — `` bool ``.

Категория — DataLayers.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` DataLayer `` | `` UDataLayerInstance* `` | — | — |

`` /Script/DataLayerEditor.DataLayerEditorSubsystem:RemoveSelectedActorsFromDataLayer ``

## `` DataLayerEditorSubsystem:RemoveSelectedActorsFromDataLayers ``

Удаляет выбранных акторов из DataLayers.

@param       DataLayers      Действительный список DataLayers.
@return                              true, если был удалён хотя бы один актор.

Результат — `` bool ``.

Категория — DataLayers.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` DataLayers `` | `` TArray<UDataLayerInstance*> `` | out, reference, const | — |

`` /Script/DataLayerEditor.DataLayerEditorSubsystem:RemoveSelectedActorsFromDataLayers ``

## `` DataLayerEditorSubsystem:RenameDataLayer ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Флаги — Final, Native, Public, HasOutParms.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` DataLayer `` | `` UDataLayerInstance* `` | — | — |
| `` NewDataLayerLabel `` | `` FName `` | out, reference, const | — |

`` /Script/DataLayerEditor.DataLayerEditorSubsystem:RenameDataLayer ``

## `` DataLayerEditorSubsystem:SelectActorsInDataLayer ``

Выбирает/отменяет выбор акторов, принадлежащих DataLayer.

@param       DataLayer                                               Действительный DataLayer.
@param       bSelect                                                 Если true, акторы выбираются; если false, выбор акторов отменяется.
@param       bNotify                                                 Если true, редактор будет уведомлён об изменении выбора; если false, редактор не будет уведомлён.
@param       bSelectEvenIfHidden     [опционально]      Если true, даже скрытые акторы будут выбраны; если false, скрытые акторы не будут выбраны.
@return                                                                      Возвращает true, если выбор был сделан/отменён хотя бы для одного актора.

Результат — `` bool ``.

Категория — DataLayers.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` DataLayer `` | `` UDataLayerInstance* `` | — | — |
| `` bSelect `` | `` bool `` | const | — |
| `` bNotify `` | `` bool `` | const | — |
| `` bSelectEvenIfHidden `` | `` bool `` | const | `` false `` |

`` /Script/DataLayerEditor.DataLayerEditorSubsystem:SelectActorsInDataLayer ``

## `` DataLayerEditorSubsystem:SelectActorsInDataLayers ``

Выбирает/отменяет выбор акторов, принадлежащих DataLayers.

@param       DataLayers                                              Действительный список DataLayers.
@param       bSelect                                                 Если true, акторы выбираются; если false, выбор акторов отменяется.
@param       bNotify                                                 Если true, редактор будет уведомлён об изменении выбора; если false, редактор не будет уведомлён.
@param       bSelectEvenIfHidden     [опционально]      Если true, даже скрытые акторы будут выбраны; если false, скрытые акторы не будут выбраны.
@return                                                                      Возвращает true, если выбор был сделан/отменён хотя бы для одного актора.

Результат — `` bool ``.

Категория — DataLayers.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` DataLayers `` | `` TArray<UDataLayerInstance*> `` | out, reference, const | — |
| `` bSelect `` | `` bool `` | const | — |
| `` bNotify `` | `` bool `` | const | — |
| `` bSelectEvenIfHidden `` | `` bool `` | const | `` false `` |

`` /Script/DataLayerEditor.DataLayerEditorSubsystem:SelectActorsInDataLayers ``

## `` DataLayerEditorSubsystem:SetActorEditorContextCurrentExternalDataLayer ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — DataLayers.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InExternalDataLayerAsset `` | `` UExternalDataLayerAsset* `` | const | — |

`` /Script/DataLayerEditor.DataLayerEditorSubsystem:SetActorEditorContextCurrentExternalDataLayer ``

## `` DataLayerEditorSubsystem:SetDataLayerInitialRuntimeState ``

Задаёт исходное состояние среды выполнения слоёв данных

@param       DataLayer                                               Затрагиваемый слой данных
@param       InitialRuntimeState                             Исходное состояние среды выполнения.

Результат — `` void ``.

Категория — DataLayers.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` DataLayer `` | `` UDataLayerInstance* `` | — | — |
| `` InitialRuntimeState `` | `` EDataLayerRuntimeState `` | — | — |

`` /Script/DataLayerEditor.DataLayerEditorSubsystem:SetDataLayerInitialRuntimeState ``

## `` DataLayerEditorSubsystem:SetDataLayerIsDynamicallyLoadedInEditor ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — DataLayers.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` DataLayer `` | `` UDEPRECATED_DataLayer* `` | — | — |
| `` bIsLoadedInEditor `` | `` bool `` | const | — |
| `` bIsFromUserChange `` | `` bool `` | const | — |

`` /Script/DataLayerEditor.DataLayerEditorSubsystem:SetDataLayerIsDynamicallyLoadedInEditor ``

## `` DataLayerEditorSubsystem:SetDataLayerIsInitiallyVisible ``

Задаёт исходное состояние видимости слоёв данных в редакторе

@param       DataLayer                                               Затрагиваемый слой данных
@param       InitialRuntimeState                             Исходное состояние видимости в редакторе.

Результат — `` void ``.

Категория — DataLayers.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` DataLayer `` | `` UDataLayerInstance* `` | — | — |
| `` bIsInitiallyVisible `` | `` bool `` | — | — |

`` /Script/DataLayerEditor.DataLayerEditorSubsystem:SetDataLayerIsInitiallyVisible ``

## `` DataLayerEditorSubsystem:SetDataLayerIsLoadedInEditor ``

Соответствующим образом переключает флажок IsLoadedInEditor DataLayer

@param       DataLayer                                               DataLayer, к которому применяется изменение.
@param       bIsLoadedInEditor                               Новое значение флажка IsLoadedInEditor.
                                                                                     Если true, то при загрузке редактор учитывает этот DataLayer при принятии решения о том, загружать ли часть актора в DataLayer.
                                                                                     Актор не будет загружен в редактор, если все DataLayers не имеют статуса LoadedInEditor.
@param       bIsFromUserChange                               Определяет, инициировано ли изменение пользователем.

Результат — `` bool ``.

Категория — DataLayers.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` DataLayer `` | `` UDataLayerInstance* `` | — | — |
| `` bIsLoadedInEditor `` | `` bool `` | const | — |
| `` bIsFromUserChange `` | `` bool `` | const | — |

`` /Script/DataLayerEditor.DataLayerEditorSubsystem:SetDataLayerIsLoadedInEditor ``

## `` DataLayerEditorSubsystem:SetDataLayerVisibility ``

Меняет видимость DataLayers на соответствующее значение

@param       DataLayer       DataLayer, к которому применяется изменение.
@param       bIsVisible      Если true, то DataLayer будет видимым; если false, DataLayer не будет видимым.

Результат — `` void ``.

Категория — DataLayers.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` DataLayer `` | `` UDataLayerInstance* `` | — | — |
| `` bIsVisible `` | `` bool `` | const | — |

`` /Script/DataLayerEditor.DataLayerEditorSubsystem:SetDataLayerVisibility ``

## `` DataLayerEditorSubsystem:SetDataLayersIsDynamicallyLoadedInEditor ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — DataLayers.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` DataLayers `` | `` TArray<UDEPRECATED_DataLayer*> `` | out, reference, const | — |
| `` bIsLoadedInEditor `` | `` bool `` | const | — |
| `` bIsFromUserChange `` | `` bool `` | const | — |

`` /Script/DataLayerEditor.DataLayerEditorSubsystem:SetDataLayersIsDynamicallyLoadedInEditor ``

## `` DataLayerEditorSubsystem:SetDataLayersIsLoadedInEditor ``

Переключает флажок IsLoadedInEditor в DataLayers в соответствующее состояние

@param       DataLayers                                              DataLayers, к которым применяется изменение
@param       bIsLoadedInEditor                               Новое значение флажка IsLoadedInEditor.
                                                                                     Если true, то при загрузке редактор учитывает этот DataLayer при принятии решения о том, загружать ли часть актора в DataLayer.
                                                                                     Актор не будет загружен в редактор, если все DataLayers не имеют статуса LoadedInEditor.
@param       bIsFromUserChange                               Определяет, инициировано ли изменение пользователем.

Результат — `` bool ``.

Категория — DataLayers.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` DataLayers `` | `` TArray<UDataLayerInstance*> `` | out, reference, const | — |
| `` bIsLoadedInEditor `` | `` bool `` | const | — |
| `` bIsFromUserChange `` | `` bool `` | const | — |

`` /Script/DataLayerEditor.DataLayerEditorSubsystem:SetDataLayersIsLoadedInEditor ``

## `` DataLayerEditorSubsystem:SetDataLayersVisibility ``

Меняет видимость DataLayers на соответствующее значение

@param       DataLayers      DataLayers, к которым применяется изменение
@param       bIsVisible      Если true, то DataLayers будут видимы; если false, то DataLayers не будут видимы

Результат — `` void ``.

Категория — DataLayers.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` DataLayers `` | `` TArray<UDataLayerInstance*> `` | out, reference, const | — |
| `` bIsVisible `` | `` bool `` | const | — |

`` /Script/DataLayerEditor.DataLayerEditorSubsystem:SetDataLayersVisibility ``

## `` DataLayerEditorSubsystem:SetParentDataLayer ``

Задаёт родительский слой DataLayer для указанного слоя DataLayer

 @param DataLayer            Дочерний слой DataLayer.
 @param ParentDataLayer      Родительский слой DataLayer.

 @return     true, если успех, false, если неудача.

Результат — `` bool ``.

Категория — DataLayers.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` DataLayer `` | `` UDataLayerInstance* `` | — | — |
| `` ParentDataLayer `` | `` UDataLayerInstance* `` | — | — |

`` /Script/DataLayerEditor.DataLayerEditorSubsystem:SetParentDataLayer ``

## `` DataLayerEditorSubsystem:SetParentDataLayerForDataLayers ``

Задаёт родительский слой данных для указанного списка слоёв данных

 @param DataLayers           Дочерние слои данных.
 @param ParentDataLayer      Родительский слой данных.

Результат — `` void ``.

Категория — DataLayers.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` DataLayers `` | `` TArray<UDataLayerInstance*> `` | out, reference, const | — |
| `` ParentDataLayer `` | `` UDataLayerInstance* `` | — | — |

`` /Script/DataLayerEditor.DataLayerEditorSubsystem:SetParentDataLayerForDataLayers ``

## `` DataLayerEditorSubsystem:ToggleDataLayerIsDynamicallyLoadedInEditor ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — DataLayers.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` DataLayer `` | `` UDEPRECATED_DataLayer* `` | — | — |
| `` bIsFromUserChange `` | `` bool `` | const | — |

`` /Script/DataLayerEditor.DataLayerEditorSubsystem:ToggleDataLayerIsDynamicallyLoadedInEditor ``

## `` DataLayerEditorSubsystem:ToggleDataLayerIsLoadedInEditor ``

Переключает флаг IsLoadedInEditor в слое данных

@param       DataLayer                                               Задействованный DataLayer
@param       bIsFromUserChange                               Это изменение инициировано пользователем или нет.

Результат — `` bool ``.

Категория — DataLayers.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` DataLayer `` | `` UDataLayerInstance* `` | — | — |
| `` bIsFromUserChange `` | `` bool `` | const | — |

`` /Script/DataLayerEditor.DataLayerEditorSubsystem:ToggleDataLayerIsLoadedInEditor ``

## `` DataLayerEditorSubsystem:ToggleDataLayerVisibility ``

Переключает видимость DataLayers

@param       DataLayer       Затрагиваемый DataLayer

Результат — `` void ``.

Категория — DataLayers.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` DataLayer `` | `` UDataLayerInstance* `` | — | — |

`` /Script/DataLayerEditor.DataLayerEditorSubsystem:ToggleDataLayerVisibility ``

## `` DataLayerEditorSubsystem:ToggleDataLayersIsDynamicallyLoadedInEditor ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — DataLayers.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` DataLayers `` | `` TArray<UDEPRECATED_DataLayer*> `` | out, reference, const | — |
| `` bIsFromUserChange `` | `` bool `` | const | — |

`` /Script/DataLayerEditor.DataLayerEditorSubsystem:ToggleDataLayersIsDynamicallyLoadedInEditor ``

## `` DataLayerEditorSubsystem:ToggleDataLayersIsLoadedInEditor ``

Переключает флаг IsLoadedInEditor во всех слоях DataLayer

@param       DataLayers                                              Задействованные слои DataLayer
@param       bIsFromUserChange                               Это изменение инициировано пользователем или нет.

Результат — `` bool ``.

Категория — DataLayers.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` DataLayers `` | `` TArray<UDataLayerInstance*> `` | out, reference, const | — |
| `` bIsFromUserChange `` | `` bool `` | const | — |

`` /Script/DataLayerEditor.DataLayerEditorSubsystem:ToggleDataLayersIsLoadedInEditor ``

## `` DataLayerEditorSubsystem:ToggleDataLayersVisibility ``

Переключает видимость всех DataLayers

@param       DataLayers      Затрагиваемые DataLayers

Результат — `` void ``.

Категория — DataLayers.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` DataLayers `` | `` TArray<UDataLayerInstance*> `` | out, reference, const | — |

`` /Script/DataLayerEditor.DataLayerEditorSubsystem:ToggleDataLayersVisibility ``

## `` DataLayerEditorSubsystem:UpdateActorAllViewsVisibility ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — DataLayers.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Actor `` | `` AActor* `` | — | — |

`` /Script/DataLayerEditor.DataLayerEditorSubsystem:UpdateActorAllViewsVisibility ``

## `` DataLayerEditorSubsystem:UpdateActorVisibility ``

Изменяет видимость соответствующих акторов в окне просмотра

@param       Actor                                           Актор, к которому применяется изменение
@param       bOutSelectionChanged [OUT]      Изменился ли выбор в редакторах
@param       bOutActorModified [OUT]         Был ли изменён актор
@param       bNotifySelectionChange          Если true, то редактор получает сигнал об изменении выбора, а если false, то редактор не получает такого сигнала
@param       bRedrawViewports                        Если true, то окна просмотра будут отрисованы заново, если false, то не будут

Результат — `` bool ``.

Категория — DataLayers.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Actor `` | `` AActor* `` | — | — |
| `` bOutSelectionChanged `` | `` bool `` | out | — |
| `` bOutActorModified `` | `` bool `` | out | — |
| `` bNotifySelectionChange `` | `` bool `` | const | — |
| `` bRedrawViewports `` | `` bool `` | const | — |

`` /Script/DataLayerEditor.DataLayerEditorSubsystem:UpdateActorVisibility ``

## `` DataLayerEditorSubsystem:UpdateAllActorsVisibility ``

Изменяет видимость всех акторов в окне просмотра

@param       bNotifySelectionChange          Если true, то редактор получает сигнал об изменении выбора, а если false, то редактор не получает такого сигнала
@param       bRedrawViewports                        Если true, то окна просмотра будут отрисованы заново, а если false, то не будут

Результат — `` bool ``.

Категория — DataLayers.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bNotifySelectionChange `` | `` bool `` | const | — |
| `` bRedrawViewports `` | `` bool `` | const | — |

`` /Script/DataLayerEditor.DataLayerEditorSubsystem:UpdateAllActorsVisibility ``

## `` DataLayerEditorSubsystem:UpdateAllViewVisibility ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — DataLayers.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` DataLayerThatChanged `` | `` UDEPRECATED_DataLayer* `` | — | — |

`` /Script/DataLayerEditor.DataLayerEditorSubsystem:UpdateAllViewVisibility ``

