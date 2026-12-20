# PoseSearch

[Все модули](README.md)

## `` MotionMatchingAnimNodeLibrary:AnyNewBlendToThisFrame ``

возвращает значение true, если в текущем фрейме уже был вызван какой-либо новый API BlendTo. BlendTo — это API BlendStack, используемый узлом сопоставления движений для смешивания с недавно выбранной анимацией
@param MotionMatchingNode — Узел сопоставления движений для работы.

`` /Script/PoseSearch.MotionMatchingAnimNodeLibrary:AnyNewBlendToThisFrame ``

## `` MotionMatchingAnimNodeLibrary:ConvertToMotionMatchingNode ``

Получить контекст узла сопоставления движения из контекста узла анимации

`` /Script/PoseSearch.MotionMatchingAnimNodeLibrary:ConvertToMotionMatchingNode ``

## `` MotionMatchingAnimNodeLibrary:ConvertToMotionMatchingNodePure ``

Получить контекст узла сопоставления движения из контекста узла анимации (чистый)

`` /Script/PoseSearch.MotionMatchingAnimNodeLibrary:ConvertToMotionMatchingNodePure ``

## `` MotionMatchingAnimNodeLibrary:GetMotionMatchingBlendSettings ``

Получить текущие настройки смешивания, используемые при смешивании в новый ресурс

`` /Script/PoseSearch.MotionMatchingAnimNodeLibrary:GetMotionMatchingBlendSettings ``

## `` MotionMatchingAnimNodeLibrary:OverrideMotionMatchingBlendSettings ``

Переопределить текущие настройки смешивания для назначения движения. Любые закреплённые параметры аннулируют это переопределение при следующем обновлении.

`` /Script/PoseSearch.MotionMatchingAnimNodeLibrary:OverrideMotionMatchingBlendSettings ``

## `` MotionMatchingAnimNodeLibrary:ResetDatabasesToSearch ``

Очистить эффекты SetDatabaseToSearch/SetDatabasesToSearch и возобновить поиск свойства базы данных в узле сопоставления движений.
@param MotionMatchingNode — Узел сопоставления движений для работы.
@param InterruptMode — Режим управления поиском непрерывной позы (текущая воспроизводимая анимация)

`` /Script/PoseSearch.MotionMatchingAnimNodeLibrary:ResetDatabasesToSearch ``

## `` MotionMatchingAnimNodeLibrary:SetDatabaseToSearch ``

Задать базу данных для поиска в узле сопоставления движений. Переопределяет свойство базы данных на узле сопоставления движений.
@param MotionMatchingNode — Узел сопоставления движений для работы.
@param Database — База данных для поиска в узле сопоставления движений.
@param InterruptMode — Режим управления поиском непрерывной позы (текущая воспроизводимая анимация)

`` /Script/PoseSearch.MotionMatchingAnimNodeLibrary:SetDatabaseToSearch ``

## `` MotionMatchingAnimNodeLibrary:SetDatabasesToSearch ``

Задать базу данных для поиска в узле сопоставления движений. Переопределяет свойство базы данных на узле сопоставления движений.
@param MotionMatchingNode — Узел сопоставления движений для работы.
@param Databases — Массив баз данных для поиска в узле сопоставления движений.
@param InterruptMode — Режим управления поиском непрерывной позы (текущая воспроизводимая анимация)

`` /Script/PoseSearch.MotionMatchingAnimNodeLibrary:SetDatabasesToSearch ``

## `` MotionMatchingAnimNodeLibrary:SetInterruptMode ``

Игнорировать непрерывную позу (текущий воспроизводимый клип) и выполнить новый поиск.
@param MotionMatchingNode — Узел сопоставления движений для работы.
@param InterruptMode — Режим управления поиском непрерывной позы (текущая воспроизводимая анимация)

`` /Script/PoseSearch.MotionMatchingAnimNodeLibrary:SetInterruptMode ``

## `` PoseSearchAssetSamplerLibrary:Draw ``

@todo: неплохо бы обеспечить здесь потокобезопасность…

`` /Script/PoseSearch.PoseSearchAssetSamplerLibrary:Draw ``

## `` PoseSearchHistoryCollectorAnimNodeLibrary:ConvertToPoseHistoryNode ``

Получить контекст узла истории позы из контекста узла анимации

`` /Script/PoseSearch.PoseSearchHistoryCollectorAnimNodeLibrary:ConvertToPoseHistoryNode ``

## `` PoseSearchHistoryCollectorAnimNodeLibrary:ConvertToPoseHistoryNodePure ``

Получить контекст узла истории позы из контекста узла анимации (чистый)

`` /Script/PoseSearch.PoseSearchHistoryCollectorAnimNodeLibrary:ConvertToPoseHistoryNodePure ``

## `` PoseSearchInteractionLibrary:CalculateFullAlignedTransform ``

эта функция рассчитывает преобразование пространства сетки для контекста анимации, которому назначена роль CurrentResult.Role в качестве CalculateFullAlignedTransforms (для всех контекстов анимации)

`` /Script/PoseSearch.PoseSearchInteractionLibrary:CalculateFullAlignedTransform ``

## `` PoseSearchInteractionLibrary:CalculateFullAlignedTransforms ``

Эта функция вычисляет преобразования в пространстве сетки (OutFullAlignedTransforms), которых должен достичь AnimContext за время TimeOffset
чтобы последовательно совпадать с выбранным UMultiAnimAsset (CurrentResult.SelectedAnim) в выбранное время (CurrentResult.SelectedTime),
учитывая взаимодействующие преобразования AnimContext (CurrentResult.ActorRootBoneTransforms, CurrentResult.ActorRootTransforms).
Если bWarpUsingRootBone имеет значение true, функция будет использовать преобразования корневой кости AnimContext, если false — преобразования в пространстве сетки

`` /Script/PoseSearch.PoseSearchInteractionLibrary:CalculateFullAlignedTransforms ``

## `` PoseSearchInteractionLibrary:CalculateNoAlignedTransform ``

Эта функция вычисляет преобразование в пространстве сетки (OutNoAlignedTransform) или преобразование корневой кости, если bWarpUsingRootBone имеет значение true,
которого AnimContext достигнет за время TimeOffset, если продолжит воспроизведение CurrentResult.SelectedAnim со времени CurrentResult.SelectedTime

`` /Script/PoseSearch.PoseSearchInteractionLibrary:CalculateNoAlignedTransform ``

## `` PoseSearchInteractionLibrary:MotionMatchInteraction ``

Версия BlueprintCallable MotionMatchInteraction_Pure

`` /Script/PoseSearch.PoseSearchInteractionLibrary:MotionMatchInteraction ``

## `` PoseSearchInteractionLibrary:MotionMatchInteraction_Pure ``

функция, публикующая FPoseSearchInteractionAvailability этого персонажа (через его AnimInstance) в UPoseSearchInteractionSubsystem,
FPoseSearchInteractionAvailability представляет доступность персонажа для взаимодействия с другими персонажами в следующем кадре.
это означает, что между публикацией возможностей и получением результата от MotionMatchInteraction_Pure всегда будет задержка в один кадр!

Если FPoseSearchBlueprintResult имеет корректную SelectedAnimation, эта анимация будет назначена этому персонажу для участия в этом взаимодействии.
Дополнительные свойства взаимодействия, такие как назначенная роль, время SelectedAnimation, SearchCost, и т. д., можно найти в результате
ContinuingProperties используются для определения позы продолжения и её соответствующего смещения. ContinuingProperties могут напрямую ссылаться на UMultiAnimAsset
любого ресурса UMultiAnimAsset::GetAnimationAsset с ролью, и UPoseSearchInteractionSubsystem определит связанный ресурс UMultiAnimAsset
PoseHistoryName — это название узла истории позы, используемого для связанного поиска назначения движения
Если bValidateResultAgainstAvailabilities имеет значение true, результат будет недействительным, если он не будет соответствовать новым данным о доступности

`` /Script/PoseSearch.PoseSearchInteractionLibrary:MotionMatchInteraction_Pure ``

## `` PoseSearchInteractionLibrary:MotionMatchMulti ``

функция, выполняющая все возможные поиски MotionMatching между объектами AnimContext (например, AnimInstance), определёнными в MotionMatchMultiQueries и
скомпилированными из допустимой комбинации разрешённых ролей AnimContext.
Результаты будут содержать наилучшие варианты сопоставления для всех тех объектов AnimContext, которые готовы участвовать во взаимодействиях.
Пользователи могут выполнять итерацию по результатам и назначать воспроизведение Results[i].SelectedAnim соответствующему вызову GetActor(Results[i])

`` /Script/PoseSearch.PoseSearchInteractionLibrary:MotionMatchMulti ``

## `` PoseSearchLibrary:MotionMatch ``

Реализация основного алгоритма сопоставления движений

@param AnimInstance                                   Входной экземпляр анимации
@param AssetsToSearch                                 Входные ресурсы для поиска (UPoseSearchDatabase или любой анимационный ресурс, содержащий UAnimNotifyState_PoseSearchBranchIn)
@param PoseHistoryName                                Входной тег связанного узла PoseSearchHistoryCollector в графе анимации
@param ContinuingProperties                   Структура ввода, указывающая воспроизводимую в данный момент анимацию для возможности смещения поиска при выборе текущей позы
@param Future                                                 Входные будущие свойства для сопоставления (анимация / время начала / смещение времени)
@param SelectedAnimation                              Вывод выбранной анимации из ресурса базы данных
@param Result                                                 Вывод FPoseSearchBlueprintResult с результатом поиска

`` /Script/PoseSearch.PoseSearchLibrary:MotionMatch ``

## `` PoseSearchTrajectoryLibrary:PoseSearchGeneratePredictorTransformTrajectory ``

Генерирует прогнозируемую траекторию, основываясь на текущем намерении перемещения. Для использования с предикторами. InPredictor должен реализовывать IPoseSearchTrajectoryPredictorInterface

`` /Script/PoseSearch.PoseSearchTrajectoryLibrary:PoseSearchGeneratePredictorTransformTrajectory ``

## `` PoseSearchTrajectoryLibrary:PoseSearchGenerateTransformTrajectory ``

Генерирует прогнозируемую траекторию, основываясь на текущем намерении персонажа. Для использования с акторами персонажа.

`` /Script/PoseSearch.PoseSearchTrajectoryLibrary:PoseSearchGenerateTransformTrajectory ``

## `` PoseSearchTrajectoryLibrary:PoseSearchGenerateTransformTrajectoryWithPredictor ``

Генерирует прогнозируемую траекторию, основываясь на текущем намерении перемещения. Для использования с предикторами. InPredictor должен реализовывать IPoseSearchTrajectoryPredictorInterface

`` /Script/PoseSearch.PoseSearchTrajectoryLibrary:PoseSearchGenerateTransformTrajectoryWithPredictor ``

