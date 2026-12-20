# Composure

[Все модули](README.md)

## `` CompositingCaptureBase:UpdateDistortion ``

Обновляет состояние обработчика данных искажения объектива, а также обновляет или удаляет MID искажения из материалов постобработки SceneCaptureComponent в зависимости от необходимости применения искажения

`` /Script/Composure.CompositingCaptureBase:UpdateDistortion ``

## `` CompositingElement:CreateNewInputPass ``

Создать новую передачу входных данных в открытый список, который сразу отображается в редакторе.
@param  PassName                       Название новой передачи.
@param  InputType                      Тип класса созданной передачи.
@return CompositingElementInput        Новый созданный объект передачи входных данных.

`` /Script/Composure.CompositingElement:CreateNewInputPass ``

## `` CompositingElement:CreateNewOutputPass ``

Создать новую передачу выходных данных в открытый список, который сразу отображается в редакторе.
@param  PassName                       Название новой передачи.
@param  OutputType                      Тип класса созданной передачи.
@return CompositingElementOutput        Новый созданный объект передачи выходных данных.

`` /Script/Composure.CompositingElement:CreateNewOutputPass ``

## `` CompositingElement:CreateNewTransformPass ``

Создать новую передачу преобразования в открытый список, который сразу отображается в редакторе.
@param  PassName                       Название новой передачи.
@param  TransformType                      Тип класса созданной передачи.
@return CompositingElementTransform    Новый созданный объект передачи преобразования.

`` /Script/Composure.CompositingElement:CreateNewTransformPass ``

## `` CompositingElement:DeletePass ``

Удалить конкретную передачу. Эта функция работает с открытым списком, в котором удаление напрямую отражается в редакторе.
@param  PassToDelete                   Удаляемая передача.
@return bool                   Выполнена операция удаления или нет

`` /Script/Composure.CompositingElement:DeletePass ``

## `` CompositingElement:FindInputPass ``

*****************************// Управление прохождением

`` /Script/Composure.CompositingElement:FindInputPass ``

## `` CompositingElement:GetChildElements ``

Получить первый уровень дочерних элементов Composure текущего элемента.
@return TArray<ACompositingElement*>   Массив, содержащий все дочерние элементы первого уровня без внучатых элементов.

`` /Script/Composure.CompositingElement:GetChildElements ``

## `` CompositingElement:GetCompElementName ``

Вернуть FName объекта элемента Composure

`` /Script/Composure.CompositingElement:GetCompElementName ``

## `` CompositingElement:GetElementParent ``

Получить родительский элемент Composure текущего элемента.
@return bool                Находит или нет функция родительский элемент.

`` /Script/Composure.CompositingElement:GetElementParent ``

## `` CompositingElement:GetLatestRenderResult ``

const;

`` /Script/Composure.CompositingElement:GetLatestRenderResult ``

## `` CompositingElement:GetOpacity ``

Вернуть непрозрачность отрисовки текущего актора Composure
@return float                Непрозрачность отрисовки текущего элемента Composure.

`` /Script/Composure.CompositingElement:GetOpacity ``

## `` CompositingElement:IsSubElement ``

Определяет, является или нет текущий элемент Composure дочерним для другого элемента Composure.
@return bool                Является или нет текущий актор Composure дочерним.

`` /Script/Composure.CompositingElement:IsSubElement ``

## `` CompositingElement:SetEditorColorPickerDisplayImage ``

ТОЛЬКО ДЛЯ РЕДАКТОРА — задаёт промежуточное изображение для отображения при выборе (если не установлено, по умолчанию используется окончательное выходное изображение)

`` /Script/Composure.CompositingElement:SetEditorColorPickerDisplayImage ``

## `` CompositingElement:SetEditorColorPickingTarget ``

ТОЛЬКО ДЛЯ РЕДАКТОРА — задаёт, из какой промежуточной цели выбираются цвета (если не установлено, по умолчанию используется изображение на экране)

`` /Script/Composure.CompositingElement:SetEditorColorPickingTarget ``

## `` CompositingElement:SetElementName ``

Переименовать название актора Composure
@param NewName             Новое название текущего элемента Composure.

`` /Script/Composure.CompositingElement:SetElementName ``

## `` CompositingElement:SetOpacity ``

Задать непрозрачность отрисовки текущего актора Composure.
@param NewOpacity            Новое значение непрозрачности, заданное для элемента Composure.

`` /Script/Composure.CompositingElement:SetOpacity ``

## `` CompositingElementMaterialPass:SetMaterialInterface ``

Задать интерфейс материала, используемый в текущей передаче материала.
@param NewMaterial            Интерфейс нового материала, который намерены задать пользователи.

`` /Script/Composure.CompositingElementMaterialPass:SetMaterialInterface ``

## `` CompositingElementMaterialPass:SetParameterMapping ``

Задать сопоставление параметров текстуры и слоёв Composure. Пользователи не могут делать записи на карте, поскольку ключи доступны только для чтения.
Использование недопустимых названий параметров приведёт к сбою операции сопоставления.
@param TextureParamName       Название параметра текстуры внутри интерфейса материала. Используется как ключ.
@param ComposureLayerName     Название слоя Composure, с которым сопоставляется параметр текстуры. Используется как значение.
@return bool                  Возвращает логическое значение "true" при успешном выполнении операции сопоставления.

`` /Script/Composure.CompositingElementMaterialPass:SetParameterMapping ``

## `` CompositingElementPass:ReleaseRenderTarget ``

, метаданные = (BlueprintProtected = "true")

`` /Script/Composure.CompositingElementPass:ReleaseRenderTarget ``

## `` CompositingElementPass:RequestNativelyFormattedTarget ``

, метаданные = (BlueprintProtected = "true")

`` /Script/Composure.CompositingElementPass:RequestNativelyFormattedTarget ``

## `` CompositingElementPass:RequestRenderTarget ``

, метаданные = (BlueprintProtected = "true")

`` /Script/Composure.CompositingElementPass:RequestRenderTarget ``

## `` ComposureBlueprintLibrary:AttachComposureElement ``

Прикрепить один элемент Composure как дочерний к другому элементу Composure в сцене.
@param ParentName                Название родительского элемента Composure.
@param ChildName                 Название дочернего элемента Composure.
@return bool                     Прикрепление выполнено успешно.

`` /Script/Composure.ComposureBlueprintLibrary:AttachComposureElement ``

## `` ComposureBlueprintLibrary:CreateComposureElement ``

Создать элемент Composure на уровне без родительских отношений.
@param ElementName              Название вновь созданного элемента Composure
@param ClassType                Тип нового элемента Composure
@param LevelContext             Уровневый контекст текущего уровня. Значение по умолчанию: nullptr.
@return CompositingElement      Возвращает созданный элемент Composure.

`` /Script/Composure.ComposureBlueprintLibrary:CreateComposureElement ``

## `` ComposureBlueprintLibrary:CreatePlayerCompositingTarget ``

Создаёт т. н. цель комбинирования игрока, которую можно изменять в игровом процессе.

`` /Script/Composure.ComposureBlueprintLibrary:CreatePlayerCompositingTarget ``

## `` ComposureBlueprintLibrary:DeleteComposureElementAndChildren ``

Удалить заданный элемент Composure без открытия диалогового окна. При этом также будут удалены все дочерние элементы.
@param ElementToDelete           Название удаляемого элемента Composure.

`` /Script/Composure.ComposureBlueprintLibrary:DeleteComposureElementAndChildren ``

## `` ComposureBlueprintLibrary:GetComposureElement ``

Получить конкретный элемент Composure
@param ElementName              Название элемента Composure, который нам нужно получить.
@return CompositingElement      Найденный элемент Composure. Это может быть nullptr, если входному названию не соответствует какой-либо элемент Composure.

`` /Script/Composure.ComposureBlueprintLibrary:GetComposureElement ``

## `` ComposureBlueprintLibrary:GetCroppingUVTransformationMatrixFromPostMoveSettings ``

Возвращает матрицу преобразований развёрток и соответствующую обратную матрицу для обрезки.
@param AspectRatio Желаемое соотношение сторон.

`` /Script/Composure.ComposureBlueprintLibrary:GetCroppingUVTransformationMatrixFromPostMoveSettings ``

## `` ComposureBlueprintLibrary:GetPlayerDisplayGamma ``

Возвращает гамму дисплея диспетчера камеры данного игрока или 0, если не прикреплено окно просмотра сцены.

`` /Script/Composure.ComposureBlueprintLibrary:GetPlayerDisplayGamma ``

## `` ComposureBlueprintLibrary:GetProjectionMatrixFromPostMoveSettings ``

Возвращает не выровненную по центру матрицу проекций.
@param HorizontalFOVAngle Желаемое поле зрения в градусах по горизонтали.
@param AspectRatio Желаемое соотношение сторон.

`` /Script/Composure.ComposureBlueprintLibrary:GetProjectionMatrixFromPostMoveSettings ``

## `` ComposureBlueprintLibrary:GetRedGreenUVFactorsFromChromaticAberration ``

Возвращает коэффициенты красного и зелёного каналов на основе процентного соотношения хроматической аберрации.

`` /Script/Composure.ComposureBlueprintLibrary:GetRedGreenUVFactorsFromChromaticAberration ``

## `` ComposureBlueprintLibrary:InvertUVDisplacementMapEncodingParameters ``

Преобразует параметры кодирования смещения в параметры декодирования.
Также может использоваться для преобразования параметров декодирования смещения в параметры кодирования.

`` /Script/Composure.ComposureBlueprintLibrary:InvertUVDisplacementMapEncodingParameters ``

## `` ComposureBlueprintLibrary:IsComposureElementDrawing ``

Определяет отрисовку указанного элемента скрытым окном просмотра комбинированной графики.
@param  CompElement  Актор опрашиваемого элемента
@return True, если игровой поток находится в процессе постановки указанного элемента в очередь.

`` /Script/Composure.ComposureBlueprintLibrary:IsComposureElementDrawing ``

## `` ComposureBlueprintLibrary:RefreshComposureElementList ``

Перезапрашивает сцену на наличие акторов элементов и перестраивает авторитетный список, используемый редактором.

`` /Script/Composure.ComposureBlueprintLibrary:RefreshComposureElementList ``

## `` ComposureBlueprintLibrary:RenameComposureElement ``

Переименовать конкретный элемент Composure
@param OriginalElementName       Название элемента Composure, который нам нужно переименовать.
@param NewElementName            Новое название элемента Composure.
@return bool                     Выполнена операция переименования или нет.

`` /Script/Composure.ComposureBlueprintLibrary:RenameComposureElement ``

## `` ComposureBlueprintLibrary:RequestRedrawComposureViewport ``

Запросить перерисовку окна просмотра редактора комбинированной графики, если это допустимо.
Если недопустимо, эта функция создаст новый клиент окна просмотра.

`` /Script/Composure.ComposureBlueprintLibrary:RequestRedrawComposureViewport ``

## `` ComposureBlueprintLibrary:SetUVMapSettingsToMaterialParameters ``

Задаёт параметры материала, использующего функцию материала Composure MF_UVMap_SampleLocation.

`` /Script/Composure.ComposureBlueprintLibrary:SetUVMapSettingsToMaterialParameters ``

## `` ComposureLensBloomPass:BloomToRenderTarget ``

Преобразует входные данные в выходные с эффектом размытия.

`` /Script/Composure.ComposureLensBloomPass:BloomToRenderTarget ``

## `` ComposureLensBloomPass:SetTonemapperReplacingMaterial ``

Задаёт настраиваемый преобразователь тона, заменяющий экземпляр материала.

`` /Script/Composure.ComposureLensBloomPass:SetTonemapperReplacingMaterial ``

## `` ComposurePipelineBaseActor:EnqueueRendering ``

Точка входа для схемы Composure, откуда осуществляется постановка в очередь отрисовки.

`` /Script/Composure.ComposurePipelineBaseActor:EnqueueRendering ``

## `` ComposurePlayerCompositingTarget:GetPlayerCameraManager ``

Текущий диспетчер камеры игрока, к которому привязана цель.

`` /Script/Composure.ComposurePlayerCompositingTarget:GetPlayerCameraManager ``

## `` ComposurePlayerCompositingTarget:SetPlayerCameraManager ``

Задать диспетчер камеры игрока, к которому будет привязана динамическая текстура.

`` /Script/Composure.ComposurePlayerCompositingTarget:SetPlayerCameraManager ``

## `` ComposurePlayerCompositingTarget:SetRenderTarget ``

Задать динамическую текстуру плеера.

`` /Script/Composure.ComposurePlayerCompositingTarget:SetRenderTarget ``

## `` ComposurePostProcessPass:GetOutputRenderTarget ``

Получает текущую динамическую текстуру выхода.

`` /Script/Composure.ComposurePostProcessPass:GetOutputRenderTarget ``

## `` ComposurePostProcessPass:GetSetupMaterial ``

Получает настроенный сейчас материал.

`` /Script/Composure.ComposurePostProcessPass:GetSetupMaterial ``

## `` ComposurePostProcessPass:SetOutputRenderTarget ``

Задаёт текущую динамическую текстуру выхода.

`` /Script/Composure.ComposurePostProcessPass:SetOutputRenderTarget ``

## `` ComposurePostProcessPass:SetSetupMaterial ``

Задаёт пользовательский материал для постобработки. Местоположение материала необходимо задать в BeforeTranslucency.

`` /Script/Composure.ComposurePostProcessPass:SetSetupMaterial ``

## `` ComposureTonemapperPass:TonemapToRenderTarget ``

Проекция тона на входе, переносимая на выход.

`` /Script/Composure.ComposureTonemapperPass:TonemapToRenderTarget ``

## `` MovieSceneComposureExportClient:InitializeForExport ``

Инициализировать этот объект для экспорта, задав необходимые расширения просмотра сцены с помощью указанного инициализатора.

`` /Script/Composure.MovieSceneComposureExportClient:InitializeForExport ``

## `` MovieSceneComposureExportInitializer:ExportSceneCaptureBuffers ``

Инициализация экспорта для захвата указанных именованных целей визуализации буфера из захвата сцены

`` /Script/Composure.MovieSceneComposureExportInitializer:ExportSceneCaptureBuffers ``

