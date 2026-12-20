# MetaHumanIdentity

[Все модули](README.md)

## `` MetaHumanIdentity:CanAddPartOfClass ``

Возвращает true, если данный класс части может быть добавлен к редактируемой персоне MetaHuman

`` /Script/MetaHumanIdentity.MetaHumanIdentity:CanAddPartOfClass ``

## `` MetaHumanIdentity:CanAddPoseOfClass ``

Возвращает true, если данный класс позы может быть добавлен к редактируемой персоне MetaHuman

`` /Script/MetaHumanIdentity.MetaHumanIdentity:CanAddPoseOfClass ``

## `` MetaHumanIdentity:ExportDNADataToFiles ``

Экспортировать данные DNA и бровей в файлы по выбранному пути

`` /Script/MetaHumanIdentity.MetaHumanIdentity:ExportDNADataToFiles ``

## `` MetaHumanIdentity:FindPartOfClass ``

Ищет часть заданного класса в массиве частей. Возвращает nullptr, если часть не найдена

`` /Script/MetaHumanIdentity.MetaHumanIdentity:FindPartOfClass ``

## `` MetaHumanIdentity:GetOrCreatePartOfClass ``

Ищет часть заданного класса в массиве частей. Если не находит, создаёт и возвращает новую

`` /Script/MetaHumanIdentity.MetaHumanIdentity:GetOrCreatePartOfClass ``

## `` MetaHumanIdentity:HandleError ``

Обрабатывает ошибки, возникающие в процессе создания персоны MetaHuman — записывает сообщение в журнал и при необходимости показывает диалоговое окно; возвращает значение false в случае ошибки, true — при отсутствии ошибок, либо просто предупреждение

`` /Script/MetaHumanIdentity.MetaHumanIdentity:HandleError ``

## `` MetaHumanIdentity:ImportDNAFile ``

Инициализация персоны MetaHuman из файла DNA. Для успешной инициализации у персоны MetaHuman уже должно быть добавлено лицо

`` /Script/MetaHumanIdentity.MetaHumanIdentity:ImportDNAFile ``

## `` MetaHumanIdentity:IsLoggedInToService ``

Эта функция проверяет, сохранён ли сеанс. Запрос на проверку действительности токена НЕ отправляется

`` /Script/MetaHumanIdentity.MetaHumanIdentity:IsLoggedInToService ``

## `` MetaHumanIdentityFace:AddPoseOfType ``

Добавляет указанную позу к этому лицу. Ничего не делает, если поза такого типа уже существует

`` /Script/MetaHumanIdentity.MetaHumanIdentityFace:AddPoseOfType ``

## `` MetaHumanIdentityFace:Conform ``

Расчёт персоны MetaHuman

`` /Script/MetaHumanIdentity.MetaHumanIdentityFace:Conform ``

## `` MetaHumanIdentityFace:FindPoseByType ``

Находит позу заданного типа. Возвращает nullptr, если поза не найдена.

`` /Script/MetaHumanIdentity.MetaHumanIdentityFace:FindPoseByType ``

## `` MetaHumanIdentityFace:IsConformalRigValid ``

Возвращает значение true, если компонент конформного каркаса допустим и указывает на действительную скелетную сетку

`` /Script/MetaHumanIdentity.MetaHumanIdentityFace:IsConformalRigValid ``

## `` MetaHumanIdentityFace:RunPredictiveSolverTraining ``

Запускает внешнее обучение прогнозирующих вычислителей (с использованием сценария Python или редактора UE).
Возвращает true в случае успешной обработки, в противном случае false

`` /Script/MetaHumanIdentity.MetaHumanIdentityFace:RunPredictiveSolverTraining ``

## `` MetaHumanIdentityPart:DiagnosticsIndicatesProcessingIssue ``

Возвращает значение true, если в процессе диагностики была обнаружена проблема при обработке этой части, и при этом возвращает предупреждающее сообщение

`` /Script/MetaHumanIdentity.MetaHumanIdentityPart:DiagnosticsIndicatesProcessingIssue ``

## `` MetaHumanIdentityPart:Initialize ``

Выполнить все действия инициализации, необходимые после создания части

`` /Script/MetaHumanIdentity.MetaHumanIdentityPart:Initialize ``

## `` MetaHumanIdentityPose:AddNewPromotedFrame ``

@brief Создаёт новый зафиксированный кадр, подходящий для этой позы.
     Тип зафиксированного кадра будет основан на PromotedFrameClass.
     Также устанавливает для кадра трекер по умолчанию, который будет таким же, как DefaultTracker.

@param OutPromotedFrameIndex Индекс создаваемого зафиксированного кадра во внутреннем массиве
@return Новый кадр UMetaHumanIdentityPromotedFrame на основе PromotedFrameClass

`` /Script/MetaHumanIdentity.MetaHumanIdentityPose:AddNewPromotedFrame ``

## `` MetaHumanIdentityPose:IsCaptureDataValid ``

Возвращает true, если захват инициализирован

`` /Script/MetaHumanIdentity.MetaHumanIdentityPose:IsCaptureDataValid ``

## `` MetaHumanIdentityPose:LoadDefaultTracker ``

Устанавливает трекер по умолчанию на основе PoseType. Изменяется только если DefaultTracker ещё не задан

`` /Script/MetaHumanIdentity.MetaHumanIdentityPose:LoadDefaultTracker ``

## `` MetaHumanIdentityPose:RemovePromotedFrame ``

Удаляет указанный зафиксированный кадр из этой позы

`` /Script/MetaHumanIdentity.MetaHumanIdentityPose:RemovePromotedFrame ``

## `` MetaHumanIdentityPromotedFrame:CanTrack ``

Возвращает true, если этот зафиксированный кадр содержит всю необходимую информацию для отслеживания

`` /Script/MetaHumanIdentity.MetaHumanIdentityPromotedFrame:CanTrack ``

## `` MetaHumanIdentityPromotedFrame:DiagnosticsIndicatesProcessingIssue ``

Возвращает значение true, если диагностика зафиксированного кадра указывает на возможную проблему, и при этом возвращает предупреждающее сообщение. Обратите внимание, что пороговые значения,
      предоставляемые для проверки наличия проблемы, определяются в UMetaHumanIdentityFace и могут быть получены оттуда

`` /Script/MetaHumanIdentity.MetaHumanIdentityPromotedFrame:DiagnosticsIndicatesProcessingIssue ``

## `` MetaHumanIdentityPromotedFrame:FrameContoursContainActiveData ``

Возвращает значение true, если ContourData в ShapeAnnotation содержит активные кривые

`` /Script/MetaHumanIdentity.MetaHumanIdentityPromotedFrame:FrameContoursContainActiveData ``

## `` PromotedFrameUtils:GetImagePathForFrame ``

Вспомогательная функция для определения полного пути к кадру с учётом выравнивания по временному коду

`` /Script/MetaHumanIdentity.PromotedFrameUtils:GetImagePathForFrame ``

## `` PromotedFrameUtils:GetPromotedFrameAsPixelArrayFromDisk ``

Назначает загруженную текстуру по указанному пути массиву цветов BGRA Возвращает true, если данные успешно считаны и назначены

`` /Script/MetaHumanIdentity.PromotedFrameUtils:GetPromotedFrameAsPixelArrayFromDisk ``

## `` PromotedFrameUtils:InitializeContourDataForFootageFrame ``

Функция инициализации, доступная в сценариях — анализирует конфигурацию данных контура и обновляет кадр видеозаписи

`` /Script/MetaHumanIdentity.PromotedFrameUtils:InitializeContourDataForFootageFrame ``

