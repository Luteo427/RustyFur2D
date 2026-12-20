# IKRigEditor

[Все модули](README.md)

## `` BatchRetargetSettings:GetOverrideSetOptions ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<FString> ``.

Флаги — Final, Native, Public, Const.

`` /Script/IKRigEditor.BatchRetargetSettings:GetOverrideSetOptions ``

## `` IKRetargetBatchOperation:DuplicateAndRetarget ``

@deprecated Эта функция устарела. Используйте RunBatchRetarget, которая принимает структуру FIKRetargetBatchOperationInputs.

Результат — `` TArray<FAssetData> ``.

Категория — IKBatchRetarget.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AssetsToRetarget `` | `` TArray<FAssetData> `` | out, reference, const | — |
| `` SourceMesh `` | `` USkeletalMesh* `` | — | — |
| `` TargetMesh `` | `` USkeletalMesh* `` | — | — |
| `` IKRetargetAsset `` | `` UIKRetargeter* `` | — | — |
| `` Search `` | `` FString `` | — | — |
| `` Replace `` | `` FString `` | — | — |
| `` Prefix `` | `` FString `` | — | — |
| `` Suffix `` | `` FString `` | — | — |
| `` TargetPath `` | `` FString `` | — | — |
| `` bUseSourcePath `` | `` bool `` | const | `` false `` |
| `` bIncludeReferencedAssets `` | `` bool `` | const | `` true `` |
| `` bOverwriteExistingFiles `` | `` bool `` | const | `` false `` |

`` /Script/IKRigEditor.IKRetargetBatchOperation:DuplicateAndRetarget ``

## `` IKRetargetBatchOperation:RunBatchRetarget ``

Удобная функция для запуска пакетного переноса анимации из схемы Blueprint / Python. Эта функция будет дублировать список
ресурсов для переноса анимации и использовать предоставленный инструмент переноса ИК для переноса анимации из источника в целевой объект с помощью
настроек в предоставленном ресурсе инструмента переноса ИК.
@param Вводит структуру со всеми входными данными, необходимыми для запуска пакетного процесса
@return Список новых созданных файлов анимации

Результат — `` TArray<FAssetData> ``.

Категория — IKBatchRetarget.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Inputs `` | `` FIKRetargetBatchOperationInputs `` | out, reference, const | — |

`` /Script/IKRigEditor.IKRetargetBatchOperation:RunBatchRetarget ``

## `` IKRetargeterController:AddDefaultOps ``

Автоматически добавлять базовые операции переноса анимации
Добавляет эти операции в следующем порядке: движение таза, цепочки с ПК, цепочки с ИК, вычисление ИК и корневое движение
Если какие-либо из этих операций уже присутствуют, они не будут добавлены повторно.
@param bRunInitialSetup: если имеет значение true, будет запущена подпрограмма начальной настройки для каждой операции после того, как все они будут добавлены в стек.

Результат — `` void ``.

Категория — IK Retarget.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, Const.

`` /Script/IKRigEditor.IKRetargeterController:AddDefaultOps ``

## `` IKRetargeterController:AddNewRetargetOverrideSet ``

Добавьте новый набор переопределений для хранения переопределений параметров ретаргета.
@param InOverrideSetName    Название нового набора.
@return Название нового набора переопределений значений переноса (гарантированно уникальное).

Результат — `` FName ``.

Категория — IK Retarget.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InOverrideSetName `` | `` FName `` | — | — |

`` /Script/IKRigEditor.IKRetargeterController:AddNewRetargetOverrideSet ``

## `` IKRetargeterController:AddRetargetOp ``

Добавить новую операцию переноса анимации заданного типа в нижнюю часть стека. Возвращает индекс в стеке.
@param InIKRetargetOpType: полный путь к пакету типа UStruct, а именно: /Script/IKRig.IKRetargetPinBoneOp

Результат — `` int32 ``.

Категория — IK Retarget.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InIKRetargetOpType `` | `` FString `` | const | — |

`` /Script/IKRigEditor.IKRetargeterController:AddRetargetOp ``

## `` IKRetargeterController:AssignIKRigToAllOps ``

Обеспечить использование операциями назначенной ИК каркаса и обновление сопоставлений их цепочек.
ПРИМЕЧАНИЕ: некоторые операции могут никак не ссылаться на ИК каркаса; поведение зависит от конкретной операции
@param InSourceOrTarget Назначить или нет предоставленную ИК каркаса в качестве исходной или целевой ИК каркаса
@param InIKRig Назначаемая ИК каркаса

Результат — `` void ``.

Категория — IK Retarget.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSourceOrTarget `` | `` ERetargetSourceOrTarget `` | const | — |
| `` InIKRig `` | `` UIKRigDefinition* `` | const | — |

`` /Script/IKRigEditor.IKRetargeterController:AssignIKRigToAllOps ``

## `` IKRetargeterController:AutoAlignAllBones ``

Автоматически выравнивать все кости в назначенных цепочках и сохранять их в текущей позе для переноса.
@param SourceOrTarget Определяет, выравнивать или нет кости в исходном или целевом скелете
@param Method Метод, используемый для автоматического выравнивания (по умолчанию — ChainToChain)

Результат — `` void ``.

Категория — IK Retarget.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SourceOrTarget `` | `` ERetargetSourceOrTarget `` | — | — |
| `` Method `` | `` ERetargetAutoAlignMethod `` | const | `` ChainToChain `` |

`` /Script/IKRigEditor.IKRetargeterController:AutoAlignAllBones ``

## `` IKRetargeterController:AutoAlignBones ``

Автоматически выравнивать массив костей и сохранять его в текущей позе для переноса.
@param BonesToAlign Массив названий костей для выравнивания; кости, не входящие в назначенные цепочки, игнорируются.
@param Method Метод, используемый для автоматического выравнивания
@param SourceOrTarget Определяет, выравнивать или нет кости в исходном или целевом скелете

Результат — `` void ``.

Категория — IK Retarget.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` BonesToAlign `` | `` TArray<FName> `` | out, reference, const | — |
| `` Method `` | `` ERetargetAutoAlignMethod `` | const | — |
| `` SourceOrTarget `` | `` ERetargetSourceOrTarget `` | — | — |

`` /Script/IKRigEditor.IKRetargeterController:AutoAlignBones ``

## `` IKRetargeterController:AutoMapChains ``

Использовать сравнение строк, чтобы найти "лучшую" исходную цепочку для сопоставления с каждой целевой цепочкой или удалить сопоставления
@param AutoMapType Значение enum, определяющее тип выполняемого сопоставления (например, Exact, Fuzzy или Clear)
@param bForceRemap Если установлено значение false, будут переназначены только те сопоставления, которые не установлены/отсутствуют
@param InOpName Если указано, автоматическое сопоставление будет выполнено только для цепочки в указанной операции; в противном случае это будет применено ко всем операциям

Результат — `` void ``.

Категория — IK Retarget.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AutoMapType `` | `` EAutoMapChainType `` | const | — |
| `` bForceRemap `` | `` bool `` | const | — |
| `` InOpName `` | `` FName `` | const | `` None `` |

`` /Script/IKRigEditor.IKRetargeterController:AutoMapChains ``

## `` IKRetargeterController:CreateRetargetPose ``

Добавить новую позу для переноса.
@param NewPoseName Название, которое будет присвоено новой позе для переноса
@param SourceOrTarget Указывает применимость позы к исходному или целевому скелету
@return Название новой созданной позы для переноса

Результат — `` FName ``.

Категория — IK Retarget.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NewPoseName `` | `` FName `` | out, reference, const | — |
| `` SourceOrTarget `` | `` ERetargetSourceOrTarget `` | const | — |

`` /Script/IKRigEditor.IKRetargeterController:CreateRetargetPose ``

## `` IKRetargeterController:DuplicateRetargetOverrideSet ``

Дублировать существующий набор переопределений, создав новый набор со всеми теми же переопределениями свойств.
@param InOverrideSetName    Название набора переопределений для дублирования.
@return Название нового дублированного набора переопределений (гарантированно уникальное).

Результат — `` FName ``.

Категория — IK Retarget.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InOverrideSetName `` | `` FName `` | — | — |

`` /Script/IKRigEditor.IKRetargeterController:DuplicateRetargetOverrideSet ``

## `` IKRetargeterController:DuplicateRetargetPose ``

Дублировать позу для переноса.
@param PoseToDuplicate Название дублируемой позы для переноса
@param NewName Название, назначаемое дублированной позе
@param SourceOrTarget Указывает принадлежность позы исходному или целевому скелету
@return Название новой дублированной позы или NAME_None, если PoseToDuplicate не найдена

Результат — `` FName ``.

Категория — IK Retarget.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PoseToDuplicate `` | `` FName `` | const | — |
| `` NewName `` | `` FName `` | const | — |
| `` SourceOrTarget `` | `` ERetargetSourceOrTarget `` | const | — |

`` /Script/IKRigEditor.IKRetargeterController:DuplicateRetargetPose ``

## `` IKRetargeterController:GetAllChainSettings ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<URetargetChainSettings*> ``.

Категория — IK Retarget.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/IKRigEditor.IKRetargeterController:GetAllChainSettings ``

## `` IKRetargeterController:GetAllTargetIKRigs ``

Получить все целевые ИК каркаса, на которые ссылаются все операции
@return Массив всех ресурсов целевой ИК каркаса, связанных со всеми операциями в стеке

Результат — `` TArray<UIKRigDefinition*> ``.

Категория — IK Retarget.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/IKRigEditor.IKRetargeterController:GetAllTargetIKRigs ``

## `` IKRetargeterController:GetController ``

Получить контроллер для указанного ресурса переноса
@param InRetargeterAsset ресурс переноса ИК
@return возвращает контроллер с API для изменения указанного ресурса переноса

Результат — `` UIKRetargeterController* ``.

Категория — IK Retarget.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InRetargeterAsset `` | `` UIKRetargeter* `` | const | — |

`` /Script/IKRigEditor.IKRetargeterController:GetController ``

## `` IKRetargeterController:GetCurrentRetargetPose ``

Получить текущую позу для переноса.
@param SourceOrTarget Указывает, откуда извлекается поза — из исходного или целевого скелета
@return Возвращает ссылку на данные текущей позы для переноса

Результат — `` FIKRetargetPose ``.

Категория — IK Retarget.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SourceOrTarget `` | `` ERetargetSourceOrTarget `` | const | — |

`` /Script/IKRigEditor.IKRetargeterController:GetCurrentRetargetPose ``

## `` IKRetargeterController:GetCurrentRetargetPoseName ``

Получить название текущей позы для переноса.
@param SourceOrTarget Указывает, откуда извлекается поза — из исходного или целевого скелета
@return Название текущей позы для переноса

Результат — `` FName ``.

Категория — IK Retarget.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SourceOrTarget `` | `` ERetargetSourceOrTarget `` | const | — |

`` /Script/IKRigEditor.IKRetargeterController:GetCurrentRetargetPoseName ``

## `` IKRetargeterController:GetGlobalSettings ``

В метаданных движка назначение этой функции не описано.

Результат — `` FRetargetGlobalSettings ``.

Категория — IK Retarget.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, Const.

`` /Script/IKRigEditor.IKRetargeterController:GetGlobalSettings ``

## `` IKRetargeterController:GetIKRig ``

Получить ИК каркаса, связанный с источником или целью переноса
@param SourceOrTarget перечисление, указывающее "Источник" или "Цель"
@return Возвращает ресурс ИК каркаса, связанный с исходными или целевым объектом переноса

Результат — `` UIKRigDefinition* ``.

Категория — IK Retarget.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SourceOrTarget `` | `` ERetargetSourceOrTarget `` | const | — |

`` /Script/IKRigEditor.IKRetargeterController:GetIKRig ``

## `` IKRetargeterController:GetIndexOfOpByName ``

Получить индекс операции.
@param InOpName название операции, индекс которой нужно получить
return возвращает целочисленный индекс операции в стеке или –1, если операция не найдена.

Результат — `` int32 ``.

Категория — IK Retarget.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InOpName `` | `` FName `` | const | — |

`` /Script/IKRigEditor.IKRetargeterController:GetIndexOfOpByName ``

## `` IKRetargeterController:GetNumRetargetOps ``

Получить количество операций в стеке.
@return Возвращает целое число, отражающее количество операций

Результат — `` int32 ``.

Категория — IK Retarget.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/IKRigEditor.IKRetargeterController:GetNumRetargetOps ``

## `` IKRetargeterController:GetOpController ``

Получить контроллер для получения и установки настроек указанной операции в стеке
ПРИМЕЧАНИЕ: возвращаемый UIKRetargetOpControllerBase* следует привести к типу, соответствующему вашей операции, чтобы получить доступ ко всем её функциям.
@param InOpIndex: индекс операции в стеке, для которой нужно получить контроллер
@return указатель на базовый UClass контроллера операции или null, если операция не найдена

Результат — `` UIKRetargetOpControllerBase* ``.

Категория — IK Rig.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InOpIndex `` | `` int32 `` | — | — |

`` /Script/IKRigEditor.IKRetargeterController:GetOpController ``

## `` IKRetargeterController:GetOpName ``

Получить название операции по указанному индексу в стеке.
@param InOpName название операции, индекс которой нужно получить
return возвращает название операции или "Нет", если индекс недействителен

Результат — `` FName ``.

Категория — IK Retarget.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InOpIndex `` | `` int32 `` | const | — |

`` /Script/IKRigEditor.IKRetargeterController:GetOpName ``

## `` IKRetargeterController:GetParentOpByName ``

Получить имя родительской операции для указанной операции.
@param InOpName название операции, индекс которой требуется получить
return возвращает название родительской операции или "Нет", если она не найдена или не имеет родителя

Результат — `` FName ``.

Категория — IK Retarget.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InOpName `` | `` FName `` | const | — |

`` /Script/IKRigEditor.IKRetargeterController:GetParentOpByName ``

## `` IKRetargeterController:GetParentOverrideSet ``

Получить имя родительского элемента для заданного набора переопределений.
@param InOverrideSetName    Имя набора переопределений.
@return Имя родительского набора переопределений или NAME_None.

Результат — `` FName ``.

Категория — IK Retarget.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InOverrideSetName `` | `` FName `` | — | — |

`` /Script/IKRigEditor.IKRetargeterController:GetParentOverrideSet ``

## `` IKRetargeterController:GetPreviewMesh ``

Получить скелетную сетку для предпросмотра
@param SourceOrTarget перечисление, указывающее "Источник" или "Цель"
@return Возвращает ресурс скелетной сетки, которая в данный момент используется для предпросмотра

Результат — `` USkeletalMesh* ``.

Категория — IK Retarget.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SourceOrTarget `` | `` ERetargetSourceOrTarget `` | const | — |

`` /Script/IKRigEditor.IKRetargeterController:GetPreviewMesh ``

## `` IKRetargeterController:GetRetargetChainSettings ``

В метаданных движка назначение этой функции не описано.

Результат — `` FTargetChainSettings ``.

Категория — IK Retarget.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetChainName `` | `` FName `` | out, reference, const | — |

`` /Script/IKRigEditor.IKRetargeterController:GetRetargetChainSettings ``

## `` IKRetargeterController:GetRetargetOpEnabled ``

Получить состояние включения указанной операции.
@param InRetargetOpIndex индекс операции, состояние включения которой нужно определить
@return возвращает true, если операция включена, false — если операция отключена или не найдена

Результат — `` bool ``.

Категория — IK Retarget.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InRetargetOpIndex `` | `` int32 `` | — | — |

`` /Script/IKRigEditor.IKRetargeterController:GetRetargetOpEnabled ``

## `` IKRetargeterController:GetRetargetPoses ``

Получить доступ к массиву поз для переноса.
@param SourceOrTarget Указывает, откуда извлекаются позы — из исходного или целевого скелета
@return Возвращает ссылку на карту соответствия названий поз для переноса их данным

Результат — `` TMap<FName,FIKRetargetPose> ``.

Категория — IK Retarget.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SourceOrTarget `` | `` ERetargetSourceOrTarget `` | const | — |

`` /Script/IKRigEditor.IKRetargeterController:GetRetargetPoses ``

## `` IKRetargeterController:GetRootOffsetInRetargetPose ``

Получить смещение переноса на кости таза для текущей позы переноса.
@param SourceOrTarget Указывает, относится таз к исходному или целевому скелету
@return Возвращает вектор, представляющий смещение переноса на кости таза

Результат — `` FVector ``.

Категория — IK Retarget.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SourceOrTarget `` | `` ERetargetSourceOrTarget `` | const | — |

`` /Script/IKRigEditor.IKRetargeterController:GetRootOffsetInRetargetPose ``

## `` IKRetargeterController:GetRootSettings ``

В метаданных движка назначение этой функции не описано.

Результат — `` FTargetRootSettings ``.

Категория — IK Retarget.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, Const.

`` /Script/IKRigEditor.IKRetargeterController:GetRootSettings ``

## `` IKRetargeterController:GetRotationOffsetForRetargetPoseBone ``

Получить значение дельты вращения для данной кости в текущей позе переноса.
@param BoneName Название кости, для которой требуется получить смещение вращения
@param SourceOrTarget Указывает, относится кость к исходному или целевому скелету
@return Возвращает кватернион, представляющий смещение вращения для указанной кости

Результат — `` FQuat ``.

Категория — IK Retarget.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` BoneName `` | `` FName `` | out, reference, const | — |
| `` SourceOrTarget `` | `` ERetargetSourceOrTarget `` | const | — |

`` /Script/IKRigEditor.IKRetargeterController:GetRotationOffsetForRetargetPoseBone ``

## `` IKRetargeterController:GetSourceChain ``

Получить название исходной цепочки, сопоставленной с указанной целевой цепочкой (ИЗ которой копируется анимация).
@param InTargetChainName Название целевой цепочки переноса для получения сопоставления для
@param InOpName Если указан, получит исходную цепочку для этой операции (в противном случае получает назначение первой цепочки в стеке операций)
@return Название исходной цепочки, сопоставленной с указанной целевой цепочкой (или None, если сопоставление отсутствует)

Результат — `` FName ``.

Категория — IK Retarget.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InTargetChainName `` | `` FName `` | out, reference, const | — |
| `` InOpName `` | `` FName `` | const | `` None `` |

`` /Script/IKRigEditor.IKRetargeterController:GetSourceChain ``

## `` IKRetargeterController:GetTargetIKRigForOp ``

Получить целевую ИК каркаса, связанную с заданной операцией. Может отличаться от ИК каркаса по умолчанию.
ПРИМЕЧАНИЕ: все операции используют ИК каркаса глобального ИСТОЧНИКА, но каждая операция может использовать собственную настраиваемую ЦЕЛЕВУЮ ИК каркаса.
ПРИМЕЧАНИЕ: не все операции поддерживают свои целевые ИК каркаса, и тогда эта функция возвращает значение nullptr
ПРИМЕЧАНИЕ: некоторые операции могут ссылаться на целевую ИК каркаса, используемую их родительской операцией. В таком случае эта функция возвращает ИК каркаса родительской операции.
@param InOpName Название операции перенацеливания
@return Ресурс ИК каркаса, связанный с этой операцией

Результат — `` UIKRigDefinition* ``.

Категория — IK Retarget.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InOpName `` | `` FName `` | const | — |

`` /Script/IKRigEditor.IKRetargeterController:GetTargetIKRigForOp ``

## `` IKRetargeterController:MoveRetargetOpInStack ``

Переместить операцию переноса анимации из первоначального указателя в конечный указатель.
ПРИМЕЧАНИЕ: в силу ограничений порядка выполнения фактический индекс может отличаться от запрошенного
@InOpToMoveIndex Индекс перемещаемой операции
@InTargetIndex Индекс целевого положения при перемещении операции

Результат — `` bool ``.

Категория — IK Retarget.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InOpToMoveIndex `` | `` int32 `` | — | — |
| `` InTargetIndex `` | `` int32 `` | — | — |

`` /Script/IKRigEditor.IKRetargeterController:MoveRetargetOpInStack ``

## `` IKRetargeterController:RemoveAllOps ``

Удалить все операции из стека.
@return получает значение true, если какие-либо операции были удалены, в противном случае — false

Результат — `` bool ``.

Категория — IK Retarget.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/IKRigEditor.IKRetargeterController:RemoveAllOps ``

## `` IKRetargeterController:RemoveRetargetOp ``

Удалить операцию переноса из индекса стека
ПРИМЕЧАНИЕ: если это родительская операция, все дочерние операции также будут удалены
@param InOpIndex: индекс удаляемой операции
@return Возвращает true, если операция была найдена и удалена, в противном случае — false

Результат — `` bool ``.

Категория — IK Retarget.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InOpIndex `` | `` int32 `` | const | — |

`` /Script/IKRigEditor.IKRetargeterController:RemoveRetargetOp ``

## `` IKRetargeterController:RemoveRetargetOverrideSet ``

Удалить набор переопределений по названию.
@param InOverrideSetName    Название набора переопределений для удаления.
@return True, если набор переопределений удалён, в противном случае — false.

Результат — `` bool ``.

Категория — IK Retarget.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InOverrideSetName `` | `` FName `` | — | — |

`` /Script/IKRigEditor.IKRetargeterController:RemoveRetargetOverrideSet ``

## `` IKRetargeterController:RemoveRetargetPose ``

Удалить позу для переноса.
@param PoseToRemove Название удаляемой позы для переноса
@param SourceOrTarget Указывает принадлежность позы исходному или целевому скелету
@return Возвращает true, если поза была найдена и удалена, в противном случае — false

Результат — `` bool ``.

Категория — IK Retarget.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PoseToRemove `` | `` FName `` | out, reference, const | — |
| `` SourceOrTarget `` | `` ERetargetSourceOrTarget `` | const | — |

`` /Script/IKRigEditor.IKRetargeterController:RemoveRetargetPose ``

## `` IKRetargeterController:RenameRetargetOverrideSet ``

Переименовать существующий набор переопределений.
@param InOverrideSetName    Название набора переопределений для переименования.
@param InNewName            Новое название.
@return True, если набор переопределений был переименован, в противном случае — false.

Результат — `` bool ``.

Категория — IK Retarget.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InOverrideSetName `` | `` FName `` | — | — |
| `` InNewName `` | `` FName `` | — | — |

`` /Script/IKRigEditor.IKRetargeterController:RenameRetargetOverrideSet ``

## `` IKRetargeterController:RenameRetargetPose ``

Переименовать текущую позу для переноса.
@param OldPoseName Текущее название позы для переноса, которое необходимо изменить
@param NewPoseName Новое название позы для переноса
@param SourceOrTarget Указывает принадлежность позы исходному или целевому скелету
@return Возвращает true, если поза поза была найдена и переименована, в противном случае — false

Результат — `` bool ``.

Категория — IK Retarget.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OldPoseName `` | `` FName `` | const | — |
| `` NewPoseName `` | `` FName `` | const | — |
| `` SourceOrTarget `` | `` ERetargetSourceOrTarget `` | const | — |

`` /Script/IKRigEditor.IKRetargeterController:RenameRetargetPose ``

## `` IKRetargeterController:ResetChainSettingsInAllOps ``

Дать каждой операции сигнал сброса каких-либо настроек, связанных с этой цепочкой

Результат — `` void ``.

Категория — IK Retarget.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InTargetChainName `` | `` FName `` | const | — |

`` /Script/IKRigEditor.IKRetargeterController:ResetChainSettingsInAllOps ``

## `` IKRetargeterController:ResetChainSettingsToDefault ``

Сбросить настройки заданной цепочки в заданной операции до значений по умолчанию.
@param InTargetChainName Название цепочки
@param InOpName Название операции, содержащей настройки цепочки

Результат — `` void ``.

Категория — IK Retarget.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InTargetChainName `` | `` FName `` | const | — |
| `` InOpName `` | `` FName `` | const | — |

`` /Script/IKRigEditor.IKRetargeterController:ResetChainSettingsToDefault ``

## `` IKRetargeterController:ResetRetargetPose ``

Сбросить позу для переноса в указанных костях.
@param PoseToReset Название сбрасываемой позы для переноса
@param BonesToReset Массив названий костей для сброса; если пусто, все кости сбрасываются до исходной позы
@param SourceOrTarget Указывает принадлежность позы исходному или целевому скелету

Результат — `` void ``.

Категория — IK Retarget.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PoseToReset `` | `` FName `` | out, reference, const | — |
| `` BonesToReset `` | `` TArray<FName> `` | out, reference, const | — |
| `` SourceOrTarget `` | `` ERetargetSourceOrTarget `` | const | — |

`` /Script/IKRigEditor.IKRetargeterController:ResetRetargetPose ``

## `` IKRetargeterController:RunOpInitialSetup ``

Запуск операцией начальной настройки. Обычно выполняется, когда операция добавляется через интерфейс редактора.
ПРИМЕЧАНИЕ: операции могут не иметь пользовательских подпрограмм начальной настройки; фактическое поведение зависит от операции
@param InOpIndex Индекс операции, для которой запускается настройка

Результат — `` void ``.

Категория — IK Retarget.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InOpIndex `` | `` int32 `` | const | — |

`` /Script/IKRigEditor.IKRetargeterController:RunOpInitialSetup ``

## `` IKRetargeterController:SetCurrentRetargetPose ``

Изменить позу для переноса, используемую средством переноса в среде выполнения.
@param CurrentPose Название позы для переноса, установленной как текущая
@param SourceOrTarget Указывает применение позы к исходному или целевому скелету
@return Возвращает true, если текущая поза была установлена, в противном случае — false

Результат — `` bool ``.

Категория — IK Retarget.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` CurrentPose `` | `` FName `` | — | — |
| `` SourceOrTarget `` | `` ERetargetSourceOrTarget `` | const | — |

`` /Script/IKRigEditor.IKRetargeterController:SetCurrentRetargetPose ``

## `` IKRetargeterController:SetGlobalSettings ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — IK Retarget.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` GlobalSettings `` | `` FRetargetGlobalSettings `` | out, reference, const | — |

`` /Script/IKRigEditor.IKRetargeterController:SetGlobalSettings ``

## `` IKRetargeterController:SetIKRig ``

Установить ИК каркаса для использования в качестве источника или цели (чтобы копировать анимацию В НЕГО / ИЗ НЕГО)
@param SourceOrTarget Перечисление, указывающее "Источник" или "Цель"
@param Ресурс ИК каркаса, применяемый как "Источник" (для копирования ИЗ НЕГО) или как "Цель" (для копирования В НЕГО)

Результат — `` void ``.

Категория — IK Retarget.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SourceOrTarget `` | `` ERetargetSourceOrTarget `` | const | — |
| `` IKRig `` | `` UIKRigDefinition* `` | — | — |

`` /Script/IKRigEditor.IKRetargeterController:SetIKRig ``

## `` IKRetargeterController:SetOpName ``

Задать название операции по указанному индексу в стеке.
@param InName Новое название
@param InOpIndex Индекс переименовываемой операции
@return Новое название операции (после того, как стало уникальным)

Результат — `` FName ``.

Категория — IK Retarget.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InName `` | `` FName `` | const | — |
| `` InOpIndex `` | `` int32 `` | const | — |

`` /Script/IKRigEditor.IKRetargeterController:SetOpName ``

## `` IKRetargeterController:SetParentOpByName ``

Задать название родительской операции для этой операции
Дочерние операции будут выполняться до своей родительской операции
@param InChildOpName Название дочерней операции
@param InParentOpName Название родительской операции
@return Возвращает true, если найдены обе операции (родительская и дочерняя) и если связь между ними разрешена

Результат — `` bool ``.

Категория — IK Retarget.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InChildOpName `` | `` FName `` | const | — |
| `` InParentOpName `` | `` FName `` | const | — |

`` /Script/IKRigEditor.IKRetargeterController:SetParentOpByName ``

## `` IKRetargeterController:SetParentOverrideSet ``

Назначить родительский элемент указанному набору переопределений.
ПРИМЕЧАНИЕ: наборы переопределений можно применять иерархически для упрощения композиции переопределений свойств.
@param InOverrideSetName    Имя набора переопределений для смены родительского элемента.
@param InParentName         Новое имя родительского элемента или NAME_None.
@return True, если набор переопределений был перепривязан, в противном случае — false.

Результат — `` bool ``.

Категория — IK Retarget.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InOverrideSetName `` | `` FName `` | — | — |
| `` InParentName `` | `` FName `` | — | — |

`` /Script/IKRigEditor.IKRetargeterController:SetParentOverrideSet ``

## `` IKRetargeterController:SetPreviewMesh ``

Установить скелетную сетку предпросмотра для источника или цели
@param SourceOrTarget Перечисление, указывающее "Источник" или "Цель"
@param InPreviewMesh Ресурс скелетной сетки, используемый в качестве сетки предпросмотра в редакторе переноса (может использоваться с другими сетками в среде выполнения)

Результат — `` void ``.

Категория — IK Retarget.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SourceOrTarget `` | `` ERetargetSourceOrTarget `` | const | — |
| `` InPreviewMesh `` | `` USkeletalMesh* `` | — | — |

`` /Script/IKRigEditor.IKRetargeterController:SetPreviewMesh ``

## `` IKRetargeterController:SetRetargetChainSettings ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — IK Retarget.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetChainName `` | `` FName `` | out, reference, const | — |
| `` Settings `` | `` FTargetChainSettings `` | out, reference, const | — |

`` /Script/IKRigEditor.IKRetargeterController:SetRetargetChainSettings ``

## `` IKRetargeterController:SetRetargetOpEnabled ``

Включение/выключение операции.
@param InRetargetOpIndex Индекс модифицируемой операции
@param bIsEnabled Если True, операция включается, в противном случае выключается
@return Возвращает true, если операция найдена по указанному индексу

Результат — `` bool ``.

Категория — IK Retarget.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InRetargetOpIndex `` | `` int32 `` | — | — |
| `` bIsEnabled `` | `` bool `` | — | — |

`` /Script/IKRigEditor.IKRetargeterController:SetRetargetOpEnabled ``

## `` IKRetargeterController:SetRootOffsetInRetargetPose ``

Задать смещение переноса на кости таза для текущей позы переноса.
@param TranslationOffset Вектор, представляющий смещение переноса, применяемое к кости таза
@param SourceOrTarget Указывает, относится кость таза к исходному или целевому скелету

Результат — `` void ``.

Категория — IK Retarget.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TranslationOffset `` | `` FVector `` | out, reference, const | — |
| `` SourceOrTarget `` | `` ERetargetSourceOrTarget `` | const | — |

`` /Script/IKRigEditor.IKRetargeterController:SetRootOffsetInRetargetPose ``

## `` IKRetargeterController:SetRootSettings ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — IK Retarget.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` RootSettings `` | `` FTargetRootSettings `` | out, reference, const | — |

`` /Script/IKRigEditor.IKRetargeterController:SetRootSettings ``

## `` IKRetargeterController:SetRotationOffsetForRetargetPoseBone ``

Задать значение дельты вращения для данной кости в текущей позе переноса.
@param BoneName Название кости, к которой применяется смещение вращения
@param RotationOffset Кватернион, представляющий применяемое смещение вращения
@param SkeletonMode Указывает, относится ли кость к исходному или целевому скелету

Результат — `` void ``.

Категория — IK Retarget.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` BoneName `` | `` FName `` | out, reference, const | — |
| `` RotationOffset `` | `` FQuat `` | out, reference, const | — |
| `` SkeletonMode `` | `` ERetargetSourceOrTarget `` | const | — |

`` /Script/IKRigEditor.IKRetargeterController:SetRotationOffsetForRetargetPoseBone ``

## `` IKRetargeterController:SetSourceChain ``

Назначить исходную цепочку для заданной целевой цепочки. Анимация будет скопирована из исходной в целевую цепочку.
@param InSourceChainName Название исходной цепочки переноса для назначения
@param InTargetChainName Название целевой цепочки для назначения
@param InOpName Если задано, определяет исходную цепочку только для этой операции (иначе применяется ко всем операциям в цепочке назначения)

Результат — `` bool ``.

Категория — IK Retarget.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSourceChainName `` | `` FName `` | — | — |
| `` InTargetChainName `` | `` FName `` | — | — |
| `` InOpName `` | `` FName `` | const | `` None `` |

`` /Script/IKRigEditor.IKRetargeterController:SetSourceChain ``

## `` IKRetargeterController:SnapBoneToGround ``

Перемещает весь скелет вертикально, пока указанная кость не станет на то же расстояние выше от земли, что и в исходной позе.
@param ReferenceBone Название кости, которая используется в качестве эталона для привязки к земле
@param SourceOrTarget Указывает, относится ли скелет к источнику или цели

Результат — `` void ``.

Категория — IK Retarget.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ReferenceBone `` | `` FName `` | — | — |
| `` SourceOrTarget `` | `` ERetargetSourceOrTarget `` | — | — |

`` /Script/IKRigEditor.IKRetargeterController:SnapBoneToGround ``

## `` IKRigController:AddBoneSetting ``

Добавить настройки к заданной кости/вычислителю. Ничего не делает, если в данном вычислителе у этой кости уже есть настройки.

Результат — `` bool ``.

Категория — IK Rig.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` BoneName `` | `` FName `` | const | — |
| `` SolverIndex `` | `` int32 `` | — | — |

`` /Script/IKRigEditor.IKRigController:AddBoneSetting ``

## `` IKRigController:AddNewGoal ``

Добавить новую цель, связанную с заданной костью. Название GoalName должно быть уникальным. Кости могут иметь несколько целей (редко).

Результат — `` FName ``.

Категория — IK Rig.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` GoalName `` | `` FName `` | const | — |
| `` BoneName `` | `` FName `` | const | — |

`` /Script/IKRigEditor.IKRigController:AddNewGoal ``

## `` IKRigController:AddRetargetChain ``

Добавить новую цепочку с заданными названиями цепочек и костей. Возвращает название вновь созданной цепочки (уникальное).
Примечание: здесь требуется только ChainName, всё остальное можно установить позже.

Результат — `` FName ``.

Категория — IK Rig.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ChainName `` | `` FName `` | const | — |
| `` StartBoneName `` | `` FName `` | const | — |
| `` EndBoneName `` | `` FName `` | const | — |
| `` GoalName `` | `` FName `` | const | — |

`` /Script/IKRigEditor.IKRigController:AddRetargetChain ``

## `` IKRigController:AddSolver ``

Добавить новый вычислитель заданного типа в нижнюю часть стека. Возвращает индекс в стеке.
Здесь тип — это полный путь к пакету типа UStruct. Например: /Script/IKRig.FullBodyIKSolver

Результат — `` int32 ``.

Категория — IK Rig.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InIKRigSolverType `` | `` FString `` | const | — |

`` /Script/IKRigEditor.IKRigController:AddSolver ``

## `` IKRigController:ApplyAutoFBIK ``

Анализирует скелет на предмет соответствия известному шаблону и автоматически генерирует настройку ИК всего тела
Возвращает true, если соответствующий шаблон скелета был найден и для него была применена настройка ИК всего тела.

Результат — `` bool ``.

Категория — IK Rig.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/IKRigEditor.IKRigController:ApplyAutoFBIK ``

## `` IKRigController:ApplyAutoGeneratedRetargetDefinition ``

Анализирует скелет на предмет соответствия известному шаблону, автоматически генерирует все цепочки переноса и устанавливает таз
Возвращает true, если соответствующий шаблон скелета был найден и для него было применено определение переноса.

Результат — `` bool ``.

Категория — IK Rig.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/IKRigEditor.IKRigController:ApplyAutoGeneratedRetargetDefinition ``

## `` IKRigController:ConnectGoalToSolver ``

Соединить данную цель с заданным решением. При этом создаётся "Эффектор" с настройками, характерными для этого решения.

Результат — `` bool ``.

Категория — IK Rig.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` GoalName `` | `` FName `` | const | — |
| `` SolverIndex `` | `` int32 `` | — | — |

`` /Script/IKRigEditor.IKRigController:ConnectGoalToSolver ``

## `` IKRigController:DisconnectGoalFromSolver ``

Отменить соединение данной цели с заданным решением. При этом удаляется эффектор, который связывает цель с решением.

Результат — `` bool ``.

Категория — IK Rig.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` GoalToRemove `` | `` FName `` | const | — |
| `` SolverIndex `` | `` int32 `` | — | — |

`` /Script/IKRigEditor.IKRigController:DisconnectGoalFromSolver ``

## `` IKRigController:DoesSolverHaveCustomGoalSettings ``

возвращает значение true, если для цели заданы пользовательские настройки данного вычислителя

Результат — `` bool ``.

Категория — IK Rig.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` GoalName `` | `` FName `` | const | — |
| `` SolverIndex `` | `` int32 `` | — | — |

`` /Script/IKRigEditor.IKRigController:DoesSolverHaveCustomGoalSettings ``

## `` IKRigController:GetAllGoals ``

Получить доступ к списку целей.

Результат — `` TArray<UIKRigEffectorGoal*> ``.

Категория — IK Rig.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/IKRigEditor.IKRigController:GetAllGoals ``

## `` IKRigController:GetBoneExcluded ``

Возвращает значение "true", если заданная кость исключается, в противном случае — "false".

Результат — `` bool ``.

Категория — IK Rig.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` BoneName `` | `` FName `` | const | — |

`` /Script/IKRigEditor.IKRigController:GetBoneExcluded ``

## `` IKRigController:GetBoneForGoal ``

Кость, связанная с заданной целью.

Результат — `` FName ``.

Категория — IK Rig.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` GoalName `` | `` FName `` | const | — |

`` /Script/IKRigEditor.IKRigController:GetBoneForGoal ``

## `` IKRigController:GetBoneSettings ``

В метаданных движка назначение этой функции не описано.

Результат — `` UObject* ``.

Категория — IK Rig.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` BoneName `` | `` FName `` | const | — |
| `` SolverIndex `` | `` int32 `` | — | — |

`` /Script/IKRigEditor.IKRigController:GetBoneSettings ``

## `` IKRigController:GetController ``

Используется для получения контроллера для данного IKRig

Результат — `` UIKRigController* ``.

Категория — IK Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InIKRigDefinition `` | `` UIKRigDefinition* `` | const | — |

`` /Script/IKRigEditor.IKRigController:GetController ``

## `` IKRigController:GetEndBone ``

Получить название текущей конечной кости в данном вычислителе. (не все вычислители требуют дополнительные конечные кости, сначала нужно проверить CanSetEndBone())

Результат — `` FName ``.

Категория — IK Rig.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SolverIndex `` | `` int32 `` | — | — |

`` /Script/IKRigEditor.IKRigController:GetEndBone ``

## `` IKRigController:GetGoal ``

Получить доступ на чтение и запись к цели с заданным названием.

Результат — `` UIKRigEffectorGoal* ``.

Категория — IK Rig.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` GoalName `` | `` FName `` | const | — |

`` /Script/IKRigEditor.IKRigController:GetGoal ``

## `` IKRigController:GetGoalNameForBone ``

Получить цель, связанную с заданной костью (может быть NAME_None)

Результат — `` FName ``.

Категория — IK Rig.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` BoneName `` | `` FName `` | const | — |

`` /Script/IKRigEditor.IKRigController:GetGoalNameForBone ``

## `` IKRigController:GetGoalSettingsForSolver ``

В метаданных движка назначение этой функции не описано.

Результат — `` UObject* ``.

Категория — IK Rig.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` GoalName `` | `` FName `` | const | — |
| `` SolverIndex `` | `` int32 `` | — | — |

`` /Script/IKRigEditor.IKRigController:GetGoalSettingsForSolver ``

## `` IKRigController:GetIndexOfSolver ``

Получить индекс указанного вычислителя в стеке
Входными данными здесь является контроллер вычислителя (возвращается функцией GetSolverController()).

Результат — `` int32 ``.

Категория — IK Rig.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InController `` | `` UIKRigSolverControllerBase* `` | — | — |

`` /Script/IKRigEditor.IKRigController:GetIndexOfSolver ``

## `` IKRigController:GetNumSolvers ``

Получить количество вычислителей в хранилище.

Результат — `` int32 ``.

Категория — IK Rig.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/IKRigEditor.IKRigController:GetNumSolvers ``

## `` IKRigController:GetRefPoseTransformOfBone ``

Получить глобальное преобразование позы смены цели для данной кости.

Результат — `` FTransform ``.

Категория — IK Rig.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` BoneName `` | `` FName `` | const | — |

`` /Script/IKRigEditor.IKRigController:GetRefPoseTransformOfBone ``

## `` IKRigController:GetRetargetChainEndBone ``

Получить имя начальной кости данной цепочки.

Результат — `` FName ``.

Категория — IK Rig.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ChainName `` | `` FName `` | const | — |

`` /Script/IKRigEditor.IKRigController:GetRetargetChainEndBone ``

## `` IKRigController:GetRetargetChainGoal ``

Получить имя цели данной цепочки.

Результат — `` FName ``.

Категория — IK Rig.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ChainName `` | `` FName `` | const | — |

`` /Script/IKRigEditor.IKRigController:GetRetargetChainGoal ``

## `` IKRigController:GetRetargetChainStartBone ``

Получить имя конечной кости данной цепочки.

Результат — `` FName ``.

Категория — IK Rig.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ChainName `` | `` FName `` | const | — |

`` /Script/IKRigEditor.IKRigController:GetRetargetChainStartBone ``

## `` IKRigController:GetRetargetChains ``

Получить доступ только для чтения к списку цепочек.

Результат — `` TArray<FBoneChain> ``.

Категория — IK Rig.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/IKRigEditor.IKRigController:GetRetargetChains ``

## `` IKRigController:GetRetargetRoot ``

Получить название кости таза для переноса (может быть только одно).

Результат — `` FName ``.

Категория — IK Rig.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/IKRigEditor.IKRigController:GetRetargetRoot ``

## `` IKRigController:GetRootMotionBone ``

Получить кость, используемую для хранения корневого движения скелета (может отличаться от корня иерархии).

Результат — `` FName ``.

Категория — IK Rig.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/IKRigEditor.IKRigController:GetRootMotionBone ``

## `` IKRigController:GetSkeletalMesh ``

Получить скелетную сетку, с которой инициализируется этот ресурс

Результат — `` USkeletalMesh* ``.

Категория — IK Rig.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/IKRigEditor.IKRigController:GetSkeletalMesh ``

## `` IKRigController:GetSolverController ``

Получить контроллер для настройки параметров указанного вычислителя в стеке

Результат — `` UIKRigSolverControllerBase* ``.

Категория — IK Rig.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SolverIndex `` | `` int32 `` | — | — |

`` /Script/IKRigEditor.IKRigController:GetSolverController ``

## `` IKRigController:GetSolverEnabled ``

Получить статус "активно" данного вычислителя.

Результат — `` bool ``.

Категория — IK Rig.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SolverIndex `` | `` int32 `` | — | — |

`` /Script/IKRigEditor.IKRigController:GetSolverEnabled ``

## `` IKRigController:GetStartBone ``

Получить название корневой кости в указанном вычислителе. (не все вычислители поддерживают начальные, сначала выполняется проверка CanSetStartBone())

Результат — `` FName ``.

Категория — IK Rig.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SolverIndex `` | `` int32 `` | — | — |

`` /Script/IKRigEditor.IKRigController:GetStartBone ``

## `` IKRigController:IsGoalConnectedToAnySolver ``

Возвращает значение true, если заданная цель связана с ЛЮБЫМ решением. В противном случае false.

Результат — `` bool ``.

Категория — IK Rig.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` GoalName `` | `` FName `` | const | — |

`` /Script/IKRigEditor.IKRigController:IsGoalConnectedToAnySolver ``

## `` IKRigController:IsGoalConnectedToSolver ``

Возвращает значение true, если заданная цель связана с заданным решением. В противном случае false.

Результат — `` bool ``.

Категория — IK Rig.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` GoalName `` | `` FName `` | const | — |
| `` SolverIndex `` | `` int32 `` | — | — |

`` /Script/IKRigEditor.IKRigController:IsGoalConnectedToSolver ``

## `` IKRigController:IsSkeletalMeshCompatible ``

Возвращает значение true, если предоставленную скелетную сетку можно использовать с этой скелетной анимацией с ИК.

Результат — `` bool ``.

Категория — IK Rig.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SkeletalMeshToCheck `` | `` USkeletalMesh* `` | — | — |

`` /Script/IKRigEditor.IKRigController:IsSkeletalMeshCompatible ``

## `` IKRigController:MoveSolverInStack ``

Переместить вычислитель из первоначального указателя в конечный указатель.

Результат — `` bool ``.

Категория — IK Rig.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SolverToMoveIndex `` | `` int32 `` | — | — |
| `` TargetSolverIndex `` | `` int32 `` | — | — |

`` /Script/IKRigEditor.IKRigController:MoveSolverInStack ``

## `` IKRigController:RemoveBoneSetting ``

Удалить настройки данной кости / вычислителя. Ничего не делает, если в данном вычислителе у этой кости нет настроек.

Результат — `` bool ``.

Категория — IK Rig.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` BoneName `` | `` FName `` | const | — |
| `` SolverIndex `` | `` int32 `` | — | — |

`` /Script/IKRigEditor.IKRigController:RemoveBoneSetting ``

## `` IKRigController:RemoveGoal ``

Удалить цель по имени.

Результат — `` bool ``.

Категория — IK Rig.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` GoalName `` | `` FName `` | const | — |

`` /Script/IKRigEditor.IKRigController:RemoveGoal ``

## `` IKRigController:RemoveRetargetChain ``

Удалить цепочку с заданным названием. Возвращает значение true, если цепочка удалена.

Результат — `` bool ``.

Категория — IK Rig.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ChainName `` | `` FName `` | const | — |

`` /Script/IKRigEditor.IKRigController:RemoveRetargetChain ``

## `` IKRigController:RemoveSolver ``

Удалить вычислитель из указателя хранилища.

Результат — `` bool ``.

Категория — IK Rig.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SolverIndex `` | `` int32 `` | const | — |

`` /Script/IKRigEditor.IKRigController:RemoveSolver ``

## `` IKRigController:RenameGoal ``

Переименовать цель. Возвращает новое название, которое может измениться после очистки. Возвращает NAME_None в случае сбоя.

Результат — `` FName ``.

Категория — IK Rig.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OldName `` | `` FName `` | const | — |
| `` PotentialNewName `` | `` FName `` | const | — |

`` /Script/IKRigEditor.IKRigController:RenameGoal ``

## `` IKRigController:RenameRetargetChain ``

Переименовать заданную цепочку. Возвращает новое название (в случае неудачи то же самое, что и старое).

Результат — `` FName ``.

Категория — IK Rig.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ChainName `` | `` FName `` | const | — |
| `` NewChainName `` | `` FName `` | const | — |

`` /Script/IKRigEditor.IKRigController:RenameRetargetChain ``

## `` IKRigController:SetBoneExcluded ``

Включить/исключить кость из всех вычислителей. Все кости включены по умолчанию.

Результат — `` bool ``.

Категория — IK Rig.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` BoneName `` | `` FName `` | const | — |
| `` bExclude `` | `` bool `` | const | — |

`` /Script/IKRigEditor.IKRigController:SetBoneExcluded ``

## `` IKRigController:SetEndBone ``

Задать текущую конечную кость в данном вычислителе. (не все вычислители требуют дополнительные конечные кости, сначала нужно проверить CanSetEndBone())

Результат — `` bool ``.

Категория — IK Rig.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` EndBoneName `` | `` FName `` | const | — |
| `` SolverIndex `` | `` int32 `` | — | — |

`` /Script/IKRigEditor.IKRigController:SetEndBone ``

## `` IKRigController:SetGoalBone ``

Кость, с которой должна быть связана заданная цель.

Результат — `` bool ``.

Категория — IK Rig.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` GoalName `` | `` FName `` | const | — |
| `` NewBoneName `` | `` FName `` | const | — |

`` /Script/IKRigEditor.IKRigController:SetGoalBone ``

## `` IKRigController:SetRetargetChainEndBone ``

Установить конечную кость для заданной цепочки. Возвращает значение true, если операция была успешной.

Результат — `` bool ``.

Категория — IK Rig.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ChainName `` | `` FName `` | const | — |
| `` EndBoneName `` | `` FName `` | const | — |

`` /Script/IKRigEditor.IKRigController:SetRetargetChainEndBone ``

## `` IKRigController:SetRetargetChainGoal ``

Установить цель для заданной цепочки. Возвращает значение true, если операция была успешной.

Результат — `` bool ``.

Категория — IK Rig.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ChainName `` | `` FName `` | const | — |
| `` GoalName `` | `` FName `` | const | — |

`` /Script/IKRigEditor.IKRigController:SetRetargetChainGoal ``

## `` IKRigController:SetRetargetChainStartBone ``

Установить начальную кость для заданной цепочки. Возвращает значение true, если операция была успешной.

Результат — `` bool ``.

Категория — IK Rig.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ChainName `` | `` FName `` | const | — |
| `` StartBoneName `` | `` FName `` | const | — |

`` /Script/IKRigEditor.IKRigController:SetRetargetChainStartBone ``

## `` IKRigController:SetRetargetRoot ``

Установить кость таза для переноса (может быть только одна).

Результат — `` bool ``.

Категория — IK Rig.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` RootBoneName `` | `` FName `` | const | — |

`` /Script/IKRigEditor.IKRigController:SetRetargetRoot ``

## `` IKRigController:SetRootMotionBone ``

Задать кость, используемую для хранения корневого движения скелета (может отличаться от корня иерархии).

Результат — `` bool ``.

Категория — IK Rig.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` RootBoneName `` | `` FName `` | const | — |

`` /Script/IKRigEditor.IKRigController:SetRootMotionBone ``

## `` IKRigController:SetSkeletalMesh ``

Устанавливает используемую сетку предпросмотра. Загружает иерархию в IKRigSkeleton ресурса.
Возвращает значение true, если сетку удалось установить. False, если она была несовместима по какой-либо причине.

Результат — `` bool ``.

Категория — IK Rig.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SkeletalMesh `` | `` USkeletalMesh* `` | — | — |

`` /Script/IKRigEditor.IKRigController:SetSkeletalMesh ``

## `` IKRigController:SetSolverEnabled ``

Установить статус "включено/выключено" для данного вычислителя.

Результат — `` bool ``.

Категория — IK Rig.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SolverIndex `` | `` int32 `` | — | — |
| `` bIsEnabled `` | `` bool `` | — | — |

`` /Script/IKRigEditor.IKRigController:SetSolverEnabled ``

## `` IKRigController:SetStartBone ``

Задать текущую корневую кость в данном анализаторе вариантов. (не все вычислители поддерживают корневые кости, сначала выполняется проверка CanSetStartBone())

Результат — `` bool ``.

Категория — IK Rig.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` RootBoneName `` | `` FName `` | const | — |
| `` SolverIndex `` | `` int32 `` | — | — |

`` /Script/IKRigEditor.IKRigController:SetStartBone ``

## `` IKRigDefinitionFactory:CreateNewIKRigAsset ``

Создать новый ресурс ИК каркаса в указанном местоположении в папке контента проекта.
@param InDesiredPackagePath Путь к пакету, в котором будет размещён новый ресурс ИК каркаса (например, "/Game/MyIKRigs/")
@param InAssetName Название нового ресурса (например, "IK_MyNewRig")

Результат — `` UIKRigDefinition* ``.

Категория — IK Rig.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InPackagePath `` | `` FString `` | — | — |
| `` InAssetName `` | `` FString `` | — | — |

`` /Script/IKRigEditor.IKRigDefinitionFactory:CreateNewIKRigAsset ``

