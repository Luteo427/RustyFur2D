# MetaHumanPerformance

[Все модули](README.md)

## `` MetaHumanPerformance:ContainsAnimationData ``

Возвращает true, если есть хотя бы один кадр анимации с допустимыми данными, в противном случае — false

`` /Script/MetaHumanPerformance.MetaHumanPerformance:ContainsAnimationData ``

## `` MetaHumanPerformance:ExportAnimation ``

(УСТАРЕЛО: вместо этого используйте UMetaHumanPerformanceExportUtils::ExportAnimation)
Экспорт последовательности анимации на скелет лица. Пользователю будет предложено указать место для сохранения новой последовательности анимации.

`` /Script/MetaHumanPerformance.MetaHumanPerformance:ExportAnimation ``

## `` MetaHumanPerformance:GetAnimationData ``

Вызывающая сторона проверяет, чтобы данные помещались в 32-битный массив TArray

`` /Script/MetaHumanPerformance.MetaHumanPerformance:GetAnimationData ``

## `` MetaHumanPerformance:SetAudio ``

Задаёт источник аудио. Значение всегда хранится, но состояние обработки обновляется только в случае, если тип ввода = аудио.

`` /Script/MetaHumanPerformance.MetaHumanPerformance:SetAudio ``

## `` MetaHumanPerformance:SetControlRigAssetReference ``

Непосредственно задаёт ссылку на ресурс регулятора каркаса. При передаче недопустимой ссылки загружается регулятор каркаса по умолчанию.

`` /Script/MetaHumanPerformance.MetaHumanPerformance:SetControlRigAssetReference ``

## `` MetaHumanPerformance:SetDepthDistanceRange ``

Отрицательные значения ограничены нулём; значение минимального расстояния ограничено значением максимального расстояния.

`` /Script/MetaHumanPerformance.MetaHumanPerformance:SetDepthDistanceRange ``

## `` MetaHumanPerformance:SetFootageCaptureData ``

Задаёт данные захвата видеоматериала. Если видеоматериал имеет недопустимую частоту кадров, назначение отклоняется, а для FootageCaptureData устанавливается значение nullptr.

`` /Script/MetaHumanPerformance.MetaHumanPerformance:SetFootageCaptureData ``

## `` MetaHumanPerformance:SetIdentity ``

Задаёт персону MetaHuman для этой мимики. Сбрасывает любой существующий обработанный выход.

`` /Script/MetaHumanPerformance.MetaHumanPerformance:SetIdentity ``

## `` MetaHumanPerformance:SetInputType ``

Задаёт тип ввода данных для обработки. Очищает устаревшее состояние обработки из предыдущего режима. Если для нового типа требуется видеозапись и текущая видеозапись имеет недопустимую частоту кадров, для FootageCaptureData устанавливается значение nullptr.

`` /Script/MetaHumanPerformance.MetaHumanPerformance:SetInputType ``

## `` MetaHumanPerformance:SetProcessingRange ``

Задаёт диапазон обработки. Ограничивается пределами кадров активного режима или
сохраняется и применяется позже, если исходные данные ещё не загружены. Если запрос
не пересекается с пределами, он привязывается ко всей области. Отрицательные
значения считаются нулём.

`` /Script/MetaHumanPerformance.MetaHumanPerformance:SetProcessingRange ``

## `` MetaHumanPerformance:ShouldFilterControlRigAsset ``

Возвращает true, если заданный ресурс должен быть отфильтрован из инструмента выбора ресурсов регулятора каркаса.

`` /Script/MetaHumanPerformance.MetaHumanPerformance:ShouldFilterControlRigAsset ``

## `` MetaHumanPerformance:StartPipeline ``

Параметры экспорта

`` /Script/MetaHumanPerformance.MetaHumanPerformance:StartPipeline ``

## `` MetaHumanPerformanceExportAnimationSettings:GetTargetSkeleton ``

Возвращает целевой скелет, полученный из TargetSkeletonOrSkeletalMesh

`` /Script/MetaHumanPerformance.MetaHumanPerformanceExportAnimationSettings:GetTargetSkeleton ``

## `` MetaHumanPerformanceExportAnimationSettings:IsTargetSkeletonCompatible ``

Проверяет наличие проблем совместимости у целевого скелета, заданного в TargetSkeletonOrSkeletalMesh.
Проверка совместимости определит, содержит ли скелет все запрашиваемые кривые, и вернёт недостающие кривые в OutMissingCurvesInSkeleton.

`` /Script/MetaHumanPerformance.MetaHumanPerformanceExportAnimationSettings:IsTargetSkeletonCompatible ``

## `` MetaHumanPerformanceExportAnimationSettings:ShouldFilterTargetAsset ``

Фильтр инструмента выбора ресурсов для TargetSkeletonOrSkeletalMesh. При экспорте тела допустимыми целями являются только скелетные сетки.

`` /Script/MetaHumanPerformance.MetaHumanPerformanceExportAnimationSettings:ShouldFilterTargetAsset ``

## `` MetaHumanPerformanceExportUtils:ExportAnimationSequence ``

Экспортирует последовательность анимации из записи мимики с использованием заданных настроек

`` /Script/MetaHumanPerformance.MetaHumanPerformanceExportUtils:ExportAnimationSequence ``

## `` MetaHumanPerformanceExportUtils:ExportLevelSequence ``

Экспортирует видеоряд из записи мимики с использованием заданного объекта настроек

`` /Script/MetaHumanPerformance.MetaHumanPerformanceExportUtils:ExportLevelSequence ``

## `` MetaHumanPerformanceExportUtils:GetExportAnimationSequenceSettings ``

Возвращает UMetaHumanPerformanceExportAnimationSettings, настроенные на основе заданной мимики

`` /Script/MetaHumanPerformance.MetaHumanPerformanceExportUtils:GetExportAnimationSequenceSettings ``

## `` MetaHumanPerformanceExportUtils:GetExportLevelSequenceSettings ``

Возвращает UMetaHumanPerformanceExportLevelSequenceSettings, настроенные на основе заданной мимики

`` /Script/MetaHumanPerformance.MetaHumanPerformanceExportUtils:GetExportLevelSequenceSettings ``

