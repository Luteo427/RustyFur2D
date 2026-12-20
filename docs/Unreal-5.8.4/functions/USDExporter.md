# USDExporter

[Все модули](README.md)

## `` UsdConversionBlueprintContext:AuthorUnrealMaterialBinding ``

Записывает UnrealMaterialPathName как привязку материала для MeshLikePrimPath, либо повторно используя существующую привязку UsdShadeMaterial,
если она уже имеет выходной контекст отрисовки Unreal и ожидаемую структуру, либо создавая новый примитив материала,
который соответствует этим требованиям, и привязываясь к нему (необязательно с силой strongerThanDescendants в этом случае).

`` /Script/USDExporter.UsdConversionBlueprintContext:AuthorUnrealMaterialBinding ``

## `` UsdConversionBlueprintContext:Cleanup ``

Отменяет текущую открытую сцену. Важный параметр при использовании этого класса с помощью сценариев: деструктор C++ не
будет вызываться, когда объект Python запускается за пределами области видимости; в противном случае нужно было бы сохранять сильную ссылку на эту сцену

`` /Script/USDExporter.UsdConversionBlueprintContext:Cleanup ``

## `` UsdConversionBlueprintContext:ConvertLightComponent ``

Примечание: в этих функциях используется FLT_MAX, поскольку Usd.TimeCode.Default().GetValue() представляет собой NaN, а аргументы NaN автоматически
очищаются до значения 0.0f. Значение FLT_MAX вручную преобразовывается в Usd.TimeCode.Default().GetValue() внутри функций, поэтому, если вы хотите использовать временной код по умолчанию, просто опустите аргумент
Значение FLT_MAX (3.402823466e+38F) также необходимо копировать и вставлять, поскольку аргументы по умолчанию
анализируются перед тем, как препроцессор заменит определения

`` /Script/USDExporter.UsdConversionBlueprintContext:ConvertLightComponent ``

## `` UsdConversionBlueprintContext:ConvertMaterialOverrides ``

Устанавливает переопределения материалов в виде весов на MeshPrim, стараясь выяснить, нужно ли создавать уровни детализации или примитивы подсекций, и
какие из них соответствуют выбранному диапазону экспорта уровня детализации.
Meshasset должен представлять собой UStaticMesh, USkeletalMesh или UGeometryCache.

Если bCheckAssetUserData включено, эта функция проверяет пользовательские данные ресурса USD, чтобы определить сопоставление между
ячейкой материала и путём примитива, что полезно при экспорте нескольких ячеек в геометрические подмножества или примитивы уровней детализации. Если это false, переопределения
будут созданы по стандартным путям, используемым плагином USImporter (т. е. примитивы LOD<N> при необходимости, USDGeomSubsets с названием "Section<N>")

`` /Script/USDExporter.UsdConversionBlueprintContext:ConvertMaterialOverrides ``

## `` UsdConversionBlueprintContext:GetEditTarget ``

Получает путь к файлу текущего целевого слоя редактирования внутреннего этапа

`` /Script/USDExporter.UsdConversionBlueprintContext:GetEditTarget ``

## `` UsdConversionBlueprintContext:GetPrimAssetInfo ``

Извлекает из примитива значения метаданных assetInfo, используемые в качестве метаданных экспорта при экспорте ресурсов Unreal

`` /Script/USDExporter.UsdConversionBlueprintContext:GetPrimAssetInfo ``

## `` UsdConversionBlueprintContext:GetPrimMetadata ``

Извлекает метаданные из примитива по пути PrimPath, используя предоставленные фильтры, и возвращает их

`` /Script/USDExporter.UsdConversionBlueprintContext:GetPrimMetadata ``

## `` UsdConversionBlueprintContext:GetStageRootLayer ``

Получает путь к файлу корневого слоя на текущем этапе

`` /Script/USDExporter.UsdConversionBlueprintContext:GetStageRootLayer ``

## `` UsdConversionBlueprintContext:GetUsdStageNumFrames ``

Возвращает количество кадров анимации, которое будет сгенерировано сценой в случае импортирования

`` /Script/USDExporter.UsdConversionBlueprintContext:GetUsdStageNumFrames ``

## `` UsdConversionBlueprintContext:ReplaceUnrealMaterialsWithBaked ``

Проходит через этапы контекста и создаёт атрибуты привязки материалов для всех unrealMaterials, запечённых в ресурсы материалов USD.
@param LayerToAuthorIn — Путь к файлу слоя, где создаются привязки материалов
@param BakedMaterials — Сопоставляет названия путей к материалам с путями к файлам, в которых они были запечены
                        Пример: { "/Game/MyMaterials/Red.Red": "C:/MyFolder/Red.usda" }
@param bIsAssetLayer — Принимает значение true при экспорте одной сетки или ресурса анимации. Принимает значение false при экспорте уровня. Определяет незначительные аспекты поведения
                       при создании привязок материалов, например, при определении необходимости их создания внутри вариантов
@param bUsePayload — Должно иметь значение true, если этап экспортировался с использованием файлов с полезными данными для хранения фактических примитивов сетки. Также определяет незначительные
                     аспекты поведения при создании связей материалов.
@param bRemoveUnrealMaterials — Больше не используется.

`` /Script/USDExporter.UsdConversionBlueprintContext:ReplaceUnrealMaterialsWithBaked ``

## `` UsdConversionBlueprintContext:SetEditTarget ``

Задаёт текущую цель редактирования внутреннего этапа. При вызове функций преобразования примитивы и атрибуты
будут создаваться только для этой цели редактирования

`` /Script/USDExporter.UsdConversionBlueprintContext:SetEditTarget ``

## `` UsdConversionBlueprintContext:SetPrimAssetInfo ``

Добавляет в базовый элемент значения метаданных информации ресурса, описанные в информации

`` /Script/USDExporter.UsdConversionBlueprintContext:SetPrimAssetInfo ``

## `` UsdConversionBlueprintContext:SetPrimMetadata ``

Применяет метаданные к примитиву, указанному в PrimPath, с использованием указанных фильтров

`` /Script/USDExporter.UsdConversionBlueprintContext:SetPrimMetadata ``

## `` UsdConversionBlueprintContext:SetPrimMetadataFromUserData ``

Применяет все метаданные в UserData к примитиву, указанному в PrimPath, с использованием указанных фильтров

`` /Script/USDExporter.UsdConversionBlueprintContext:SetPrimMetadataFromUserData ``

## `` UsdConversionBlueprintContext:SetStageRootLayer ``

Открывает или создаёт сцену USD, используя `StageRootLayerPath` в качестве корневого слоя и при необходимости создавая корневой слой.
Все будущие преобразования будут приводить к извлечению примитивов и получению и установке данных USD из этой сцены или в этой сцене.
Примечание: по завершении не забудьте вызвать Cleanup(), иначе этот объект будет постоянно содержать ссылку на открытую сцену!

`` /Script/USDExporter.UsdConversionBlueprintContext:SetStageRootLayer ``

## `` UsdConversionBlueprintLibrary:AddPayload ``

Добавляет полезные данные к слою в AbsoluteFilePath; при необходимости можно указать целевой примитив внутри этого слоя.
@param ReferencingStagePath — идентификатор сцены, содержащей примитив для получения полезных данных
@param ReferencingPrimPath — путь к примитиву внутри ссылающейся сцены, который получит полезные данные
@param TargetStagePath — путь к слою для добавления в качестве полезных данных (может быть пустым для внутренних полезных данных). Например, "C:\MyFolder\Cube.usda"
@param TargetPrimPath — путь к определённому целевому примитиву в целевом слое. Например, "/SomeOtherPrim"
@param TimeCodeOffset — смещение во временных кодах для автора в полезных данных
@param TimeCodeScale — масштаб временного кода для автора в полезных данных
@param bUseProjectDefaultTypeHandling — если true, будет использоваться обработка ReferencerTypeHandling, установленная в настройках проекта USD.
                                        Если false, будет использоваться предоставленная обработка ReferencerSchemaHandling
@param ReferencerSchemaHandling — поведение в случае, если примитив имеет тип, отличный от типа целевого примитива.
                                  При передаче неустановленного TOptional вместо этого будет использоваться значение из настроек проекта.
                                  Для обратной совместимости по умолчанию используется значение MatchReferencedType.
                                  Примечание: если для этого параметра установлено значение ShowDialog, при вызове может создаваться транзакция редактора.

`` /Script/USDExporter.UsdConversionBlueprintLibrary:AddPayload ``

## `` UsdConversionBlueprintLibrary:AddReference ``

Добавляет ссылку на слой в AbsoluteFilePath; при необходимости можно указать целевой примитив внутри этого слоя.
@param ReferencingStagePath — идентификатор сцены, содержащий ссылающийся примитив
@param ReferencingPrimPath — путь к ссылающемуся примитиву внутри ссылающейся сцены
@param TargetStagePath — путь к слою, на который нужно сослаться (может быть пустым для внутренних ссылок). Например, "C:\MyFolder\Cube.usda"
@param TargetPrimPath — путь к определённому примитиву, на который нужно сослаться, в целевом слое. Например, "/SomeOtherPrim"
@param TimeCodeOffset — смещение во временных кодах для автора по ссылке
@param TimeCodeScale — масштаб временного кода для автора по ссылке
@param bUseProjectDefaultTypeHandling — если true, будет использоваться обработка ReferencerTypeHandling, установленная в настройках проекта USD.
                                        Если false, будет использоваться предоставленная обработка ReferencerSchemaHandling
@param ReferencerSchemaHandling — поведение в случае, если примитив имеет тип, отличный от типа примитива по ссылке.
                                  При передаче неустановленного TOptional вместо этого будет использоваться значение из настроек проекта.
                                  Для обратной совместимости по умолчанию используется значение MatchReferencedType.
                                  Примечание: если для этого параметра установлено значение ShowDialog, при вызове может создаваться транзакция редактора.

`` /Script/USDExporter.UsdConversionBlueprintLibrary:AddReference ``

## `` UsdConversionBlueprintLibrary:BeginUniquePathScope ``

Начинает область видимости UniquePathScope, увеличивая внутренний счётчик области.

Во время действия UniquePathScope все пути, возвращаемые GetUniqueFilePathForExport, будут глобально уникальными (т. е. один
и тот же путь никогда не будет возвращаться дважды).

Открытие области видимости, когда открыта другая область видимости, не даст никакого эффекта, кроме дальнейшего инкрементирования счётчика области видимости.

`` /Script/USDExporter.UsdConversionBlueprintLibrary:BeginUniquePathScope ``

## `` UsdConversionBlueprintLibrary:CanExportToLayer ``

Проверяет возможность создать слой USD с "TargetFilePath" в качестве идентификатора и выполнить экспорт в него

`` /Script/USDExporter.UsdConversionBlueprintLibrary:CanExportToLayer ``

## `` UsdConversionBlueprintLibrary:CanPastePrims ``

Возвращает true, если есть примитивы, которые можно вставить в этот уровень буфера обмена

`` /Script/USDExporter.UsdConversionBlueprintLibrary:CanPastePrims ``

## `` UsdConversionBlueprintLibrary:ClearPrimClipboard ``

Очищает все примитивы с нашего этапа буфера обмена

`` /Script/USDExporter.UsdConversionBlueprintLibrary:ClearPrimClipboard ``

## `` UsdConversionBlueprintLibrary:CopyPrims ``

Копирует сглаженные версии вводных примитивов на сцену буфера обмена.
Эти копированные примитивы можно впоследствии вставить при помощи PastePrims.

@param StageRootLayer — Путь к корневому слою сцены, откуда доставляются примитивы
@param PrimPaths — Примитивы для копирования
@return Возвращает значение true, если удалось выполнить копирование

`` /Script/USDExporter.UsdConversionBlueprintLibrary:CopyPrims ``

## `` UsdConversionBlueprintLibrary:CutPrims ``

Копирует сглаженные версии вводных примитивов на сцену буфера обмена и удаляет все спецификации примитивов из их сцен.
Эти вырезанные примитивы можно впоследствии вставить при помощи PastePrims.

@param StageRootLayer — Путь к корневому слою сцены, откуда доставляются примитивы
@param PrimPaths — Примитивы для вырезания
@return Возвращает значение true, если удалось выполнить вырезание

`` /Script/USDExporter.UsdConversionBlueprintLibrary:CutPrims ``

## `` UsdConversionBlueprintLibrary:DuplicatePrims ``

По очереди дублирует все указанные базовые элементы, выполняя запрошенную операцию DuplicateType.
Различные типы операций см. в документации по EUsdDuplicateType.

Дублированные базовые элементы могут быть переименованы, чтобы их имена были допустимы для целевого местоположения. Вот почему эта функция
возвращает вставленные пути базовых элементов.
Эта функция возвращает только пути вместо фактических базовых элементов, поскольку USD нужно ответить на уведомления о
созданных спецификациях базовых элементов до того, как они будут полностью созданы, то есть не получится вернуть
созданные базовые элементы в случае, если эта функция была вызвана из SdfChangeBlock.

@param StageRootLayer — путь к корневому слою сцены, из которого нужно извлечь базовые элементы
@param PrimPaths — базовые элементы для дублирования
@param DuplicateType — тип выполняемого дублирования базовых элементов
@param TargetLayer — целевой слой для использования при дублировании, если это уместно для данного типа дублирования
@return Возвращает пути к спецификациям дублированных базовых элементов после того, как они были добавлены в качестве дочерних элементов ParentPrim.

`` /Script/USDExporter.UsdConversionBlueprintLibrary:DuplicatePrims ``

## `` UsdConversionBlueprintLibrary:EndUniquePathScope ``

Завершает область действия UniquePathScope, уменьшая внутренний счётчик области.

Когда внутренний счётчик областей достигает нуля (т. е. все ранее открытые области завершены), также очищается
кэш уникальных путей.

`` /Script/USDExporter.UsdConversionBlueprintLibrary:EndUniquePathScope ``

## `` UsdConversionBlueprintLibrary:GenerateObjectVersionString ``

Генерирует уникальную строку идентификатора, включающую постоянный ГУИД пакета ObjectToExport,

дату и время сохранения файла, а также количество раз, когда пакет был изменён с момента последнего сохранения.
При желании данная функция также может объединить этот хеш с хешем параметров экспорта, используемых для экспорта,
если они доступны.
Это можно использовать для отслеживания версии экспортируемых ресурсов и уровней, чтобы предотвратить повторный экспорт акторов и
компонентов.

`` /Script/USDExporter.UsdConversionBlueprintLibrary:GenerateObjectVersionString ``

## `` UsdConversionBlueprintLibrary:GetAnalyticsAttributes ``

Получает атрибуты аналитики, отправляемые предоставленному объекту параметров

`` /Script/USDExporter.UsdConversionBlueprintLibrary:GetAnalyticsAttributes ``

## `` UsdConversionBlueprintLibrary:GetInstanceTransforms ``

Возвращает преобразования всех экземпляров определённого UFoliageType заданного уровня. Если уровень не задан, возвращаются все экземпляры.
Использовать GetUsedFoliageTypes() для получения всех типов растительности, которыми управляет определённый актор.

`` /Script/USDExporter.UsdConversionBlueprintLibrary:GetInstanceTransforms ``

## `` UsdConversionBlueprintLibrary:GetInstancedFoliageActorForLevel ``

Адаптирует AInstancedFoliageActor::GetInstancedFoliageActorForLevel и позволяет извлечь текущий AInstancedFoliageActor
для уровня. По умолчанию будет установлен текущий уровень редактора, если оставить значение уровня равным nullptr.
Эта функция полезна, потому что трудно получить этот актор другим способом, поскольку он будет отфильтрован из
результатов таких функций, как EditorLevelLibrary.get_all_level_actors()

`` /Script/USDExporter.UsdConversionBlueprintLibrary:GetInstancedFoliageActorForLevel ``

## `` UsdConversionBlueprintLibrary:GetLoadedLevelNames ``

Возвращает имя пути (например, "/Game/Maps/MyLevel") для уровней, загруженных в `Мир`.
Используются для возврата `Мира` в исходное состояние после использования уровней потока для экспорта

`` /Script/USDExporter.UsdConversionBlueprintLibrary:GetLoadedLevelNames ``

## `` UsdConversionBlueprintLibrary:GetNumLevelsToExport ``

Возвращает, сколько всего уровней Unreal (постоянных + все подуровни) будет экспортировано, если учитывать LevelsToIgnore

`` /Script/USDExporter.UsdConversionBlueprintLibrary:GetNumLevelsToExport ``

## `` UsdConversionBlueprintLibrary:GetSource ``

Возвращает исходный ресурс для UFoliageType.
Может быть UStaticMesh, если имеем дело с UFoliageType_InstancedStaticMesh, но могут быть и другие типы объектов.

`` /Script/USDExporter.UsdConversionBlueprintLibrary:GetSource ``

## `` UsdConversionBlueprintLibrary:GetUniqueFilePathForExport ``

Если используется область UniquePathScope, возвращает очищенный путь (возможно, с суффиксом), который точно
не будет конфликтовать с другими путями, возвращаемыми этой функцией в рамках той же области UniquePathScope.

Вне области UniquePathScope возвращается очищенная версия DesiredPathWithExtension.

`` /Script/USDExporter.UsdConversionBlueprintLibrary:GetUniqueFilePathForExport ``

## `` UsdConversionBlueprintLibrary:GetUsdAssetUserData ``

Получать первый экземпляр UUsdAssetUserData, содержащийся в объекте, если таковой имеется

`` /Script/USDExporter.UsdConversionBlueprintLibrary:GetUsdAssetUserData ``

## `` UsdConversionBlueprintLibrary:GetUsedFoliageTypes ``

Возвращает все типы ресурсов UFoliageType, которые использует определённый AInstancedFoliageActor.
Эта функция нужна, чтобы получить все экземпляры всех типов листвы на акторе, но поскольку из UFUNCTION нельзя
возвращать вложенные контейнеры, пользователи API должны сначала вызвать эту функцию, а затем GetInstanceTransforms.

`` /Script/USDExporter.UsdConversionBlueprintLibrary:GetUsedFoliageTypes ``

## `` UsdConversionBlueprintLibrary:GetVisibleInEditorLevelNames ``

Возвращает имя пути (например, "/Game/Maps/MyLevel") для уровней, которые определены как видимые в редакторе в пределах `Мира`.
Используются для возврата `Мира` в исходное состояние после использования уровней потока для экспорта

`` /Script/USDExporter.UsdConversionBlueprintLibrary:GetVisibleInEditorLevelNames ``

## `` UsdConversionBlueprintLibrary:PastePrims ``

Передаёт базовые элементы из сцены буфера обмена в качестве дочерних элементов ParentPrim.

Вставленные базовые элементы могут быть переименованы для допустимости их имён для целевого местоположения. Вот почему эта функция
возвращает пути базовых элементов.
Эта функция возвращает только пути вместо фактических базовых элементов, поскольку USD нужно ответить на уведомления о
созданных спецификациях базовых элементов до того, как они будут полностью созданы, то есть не получится вернуть
созданные базовые элементы в случае, если эта функция была вызвана из SdfChangeBlock.

@param StageRootLayer — Путь к корневому слою сцены, из которого нужно извлечь базовые элементы
@param ParentPrimPath — Базовый элемент, который станет родительским для вставленных базовых элементов
@return Возвращает пути к спецификациям вставленных базовых элементов, после того как они были добавлены в качестве дочерних элементов ParentPrim

`` /Script/USDExporter.UsdConversionBlueprintLibrary:PastePrims ``

## `` UsdConversionBlueprintLibrary:ReapplySequencerAnimations ``

При использовании ReverseSequencerAnimations для отмены эффектов открытого Sequencer перед экспортом эту функцию
можно использовать для повторного применения состояния Sequencer к уровню после завершения экспорта

`` /Script/USDExporter.UsdConversionBlueprintLibrary:ReapplySequencerAnimations ``

## `` UsdConversionBlueprintLibrary:RemoveAllPrimSpecs ``

Удаляет все спецификации базового элемента на заданном слое.

Эта функция пригодится, если базовый элемент находится внутри набора вариантов: в этом случае простой вызов FUsdStage::RemovePrim()
попытается удалить "/Root/Example/Child", но это не приведёт к удалению спецификации "/Root{Varset=Var}Example/Child",
т. е. базовый элемент может быть оставлен на сцене. Обе эти спецификации можно использовать одновременно:
например, когда базовый элемент находится внутри набора вариантов, а за его пределами существуют переопределения для одного и того же базового элемента. Эта функция
удалит обе спецификации.

@param StageRootLayer — Путь к корневому слою сцены, откуда нужно извлечь базовые элементы
@param PrimPath — Удаляемые базовые элементы
@param Layer — Слой, из которого будут удаляться спецификации базовых элементов. Можно оставить с недопустимым слоем (по умолчанию), чтобы удалить все
                               спецификации из всего стека локальных слоёв сцены.

`` /Script/USDExporter.UsdConversionBlueprintLibrary:RemoveAllPrimSpecs ``

## `` UsdConversionBlueprintLibrary:RevertSequencerAnimations ``

Если открыт Sequencer с видеорядом, анимирующим уровень перед экспортом, то эта функция может вернуть
любой актор или компонент в неанимированное состояние

`` /Script/USDExporter.UsdConversionBlueprintLibrary:RevertSequencerAnimations ``

## `` UsdConversionBlueprintLibrary:SendAnalytics ``

Отложить до модуля USDClasses для фактической отправки информации аналитики

`` /Script/USDExporter.UsdConversionBlueprintLibrary:SendAnalytics ``

## `` UsdConversionBlueprintLibrary:SetMetadataField ``

Утилиты, упрощающие задание/получение значений полей метаданных без необходимости манипуляций с экземплярами вложенных структур напрямую.
При необходимости автоматически создаёт записи структур и перезаписывает существующие с тем же ключом.

Если AssetUserData содержит ровно одну запись для StageIdentifier и одну запись для PrimPath, то вы можете не указывать эти аргументы.
При этом будет использоваться одна запись. Однако если имеется больше или меньше одной записи для StageIdentifier или PrimPath,
то необходимо указать, какую из них использовать; в противном случае функции будут возвращать false и выдавать предупреждение.

Есть возможность сделать так, чтобы функции автоматически запускали события перед изменением свойства или после него: для этого нужно установить значение true для
bTriggerPropertyChangeEvents. В определённых случаях это может пригодиться, так как обычно они не запускаются через Python/Blueprint (с учётом того, как метаданные
хранятся внутри вложенных структур и карт). Если эти AssetUserData относятся к сгенерированным переходным ресурсам при открытии
сцен, то генерация событий изменения свойств приводит к тому, что эти изменения немедленно фиксируются без открытия сцены USD.

Возвращает true, если попытка задания новой пары "ключ-значение" удалась.

`` /Script/USDExporter.UsdConversionBlueprintLibrary:SetMetadataField ``

## `` UsdConversionBlueprintLibrary:SetUsdAssetUserData ``

Задаёт AssetUserData как единичный элемент UUsdAssetUserData для объекта, заменяя собой возможный существующий.
Возвращает true, если удалось добавить AssetUserData к объекту.

`` /Script/USDExporter.UsdConversionBlueprintLibrary:SetUsdAssetUserData ``

## `` UsdConversionBlueprintLibrary:StreamInRequiredLevels ``

Обеспечивает полноценную трансляцию и отображение всех уровней, чьи названия не входя в список игнорируемых уровней

`` /Script/USDExporter.UsdConversionBlueprintLibrary:StreamInRequiredLevels ``

## `` UsdConversionBlueprintLibrary:StreamOutLevels ``

Подгружает/скрывает подуровни, которые были подгружены перед экспортом

`` /Script/USDExporter.UsdConversionBlueprintLibrary:StreamOutLevels ``

## `` UsdConversionBlueprintLibrary:StringifyAsBool ``

Функции перевода в формат строки

`` /Script/USDExporter.UsdConversionBlueprintLibrary:StringifyAsBool ``

## `` UsdConversionBlueprintLibrary:StringifyAsBoolArray ``

Функции перевода в формат строки в массиве

`` /Script/USDExporter.UsdConversionBlueprintLibrary:StringifyAsBoolArray ``

## `` UsdConversionBlueprintLibrary:UnstringifyAsBool ``

Функции перевода из формата строки в другие форматы

`` /Script/USDExporter.UsdConversionBlueprintLibrary:UnstringifyAsBool ``

## `` UsdConversionBlueprintLibrary:UnstringifyAsBoolArray ``

Функции перевода массива из формата строки в другие форматы

`` /Script/USDExporter.UsdConversionBlueprintLibrary:UnstringifyAsBoolArray ``

