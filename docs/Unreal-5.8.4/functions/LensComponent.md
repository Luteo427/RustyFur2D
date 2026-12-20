# LensComponent

[Все модули](README.md)

## `` LensComponent:ApplyNodalOffset ``

Вручную применить смещение блока к указанному компоненту.
Если bUseManualInputs имеет значение true, входные значения фокусировки и масштаба будут использоваться для расчёта файла объектива.
Если bUseManualInputs имеет значение false, файл объектива будет рассчитываться в соответствии с режимом расчёта компонента объектива.

`` /Script/LensComponent.LensComponent:ApplyNodalOffset ``

## `` LensComponent:ClearDistortionState ``

Сбросить состояние искажения до значений по умолчанию, чтобы оно означало "отсутствие искажения"

`` /Script/LensComponent.LensComponent:ClearDistortionState ``

## `` LensComponent:GetCroppedFilmback ``

Получить обрезанную плёнку (актуально только если для настройки переопределения плёнки установлено CroppedFilmback)

`` /Script/LensComponent.LensComponent:GetCroppedFilmback ``

## `` LensComponent:GetDistortionSource ``

Получить настройку источника искажения

`` /Script/LensComponent.LensComponent:GetDistortionSource ``

## `` LensComponent:GetDistortionState ``

Получить текущее состояние искажения

`` /Script/LensComponent.LensComponent:GetDistortionState ``

## `` LensComponent:GetFIZEvaluationMode ``

Получить метод расчёта LensFile

`` /Script/LensComponent.LensComponent:GetFIZEvaluationMode ``

## `` LensComponent:GetFilmbackOverrideSetting ``

Получить настройку переопределения плёночной основы

`` /Script/LensComponent.LensComponent:GetFilmbackOverrideSetting ``

## `` LensComponent:GetLensDistortionHandler ``

Возвращает LensDistortionHandler, используемый для текущей LensModel

`` /Script/LensComponent.LensComponent:GetLensDistortionHandler ``

## `` LensComponent:GetLensFile ``

Получить LensFile, используемый этим компонентом

`` /Script/LensComponent.LensComponent:GetLensFile ``

## `` LensComponent:GetLensFileEvaluationInputs ``

Получить данные, используемые этим компонентом для расчёта LensFile

`` /Script/LensComponent.LensComponent:GetLensFileEvaluationInputs ``

## `` LensComponent:GetLensFilePicker ``

Получить инструмент выбора LensFile, используемый этим компонентом

`` /Script/LensComponent.LensComponent:GetLensFilePicker ``

## `` LensComponent:GetLensModel ``

Получить текущую модель объектива

`` /Script/LensComponent.LensComponent:GetLensModel ``

## `` LensComponent:GetOriginalFocalLength ``

Получить исходное (не скорректированное для нерабочей области) фокусное расстояние камеры

`` /Script/LensComponent.LensComponent:GetOriginalFocalLength ``

## `` LensComponent:GetOverrideCameraOverscan ``

Получить, переопределяется или нет переполнения камеры.

`` /Script/LensComponent.LensComponent:GetOverrideCameraOverscan ``

## `` LensComponent:GetOverscanMultiplier ``

Получить метод расчёта LensFile

`` /Script/LensComponent.LensComponent:GetOverscanMultiplier ``

## `` LensComponent:SetApplyDistortion ``

Установить значение, указывающее, применять ли искажение к целевой камере

`` /Script/LensComponent.LensComponent:SetApplyDistortion ``

## `` LensComponent:SetApplyNodalOffsetOnTick ``

Устанавливает, должно ли смещение узла автоматически применяться на такте этого компонента

`` /Script/LensComponent.LensComponent:SetApplyNodalOffsetOnTick ``

## `` LensComponent:SetCroppedFilmback ``

Установить обрезанную плёнку (актуально только если для настройки переопределения плёнки установлено CroppedFilmback)

`` /Script/LensComponent.LensComponent:SetCroppedFilmback ``

## `` LensComponent:SetDistortionSource ``

Задать настройку источника искажения

`` /Script/LensComponent.LensComponent:SetDistortionSource ``

## `` LensComponent:SetDistortionState ``

Задать текущее состояние искажения

`` /Script/LensComponent.LensComponent:SetDistortionState ``

## `` LensComponent:SetFIZEvaluationMode ``

Задаёт метод расчёта LensFile

`` /Script/LensComponent.LensComponent:SetFIZEvaluationMode ``

## `` LensComponent:SetFilmbackOverrideSetting ``

Установить настройку переопределения плёночной основы

`` /Script/LensComponent.LensComponent:SetFilmbackOverrideSetting ``

## `` LensComponent:SetLensFile ``

Установить LensFile, используемый этим компонентом

`` /Script/LensComponent.LensComponent:SetLensFile ``

## `` LensComponent:SetLensFileEvaluationInputs ``

Задать данные, используемые этим компонентом для расчёта LensFile

`` /Script/LensComponent.LensComponent:SetLensFileEvaluationInputs ``

## `` LensComponent:SetLensFilePicker ``

Установить инструмент выбора LensFile, используемый этим компонентом

`` /Script/LensComponent.LensComponent:SetLensFilePicker ``

## `` LensComponent:SetLensModel ``

Задать текущую модель объектива

`` /Script/LensComponent.LensComponent:SetLensModel ``

## `` LensComponent:SetOverrideCameraOverscan ``

Установить, следует ли переопределять переполнение камеры.

`` /Script/LensComponent.LensComponent:SetOverrideCameraOverscan ``

## `` LensComponent:SetOverscanMultiplier ``

Установить LensFile, используемый этим компонентом

`` /Script/LensComponent.LensComponent:SetOverscanMultiplier ``

## `` LensComponent:ShouldApplyDistortion ``

Применять ли искажение к целевой камере

`` /Script/LensComponent.LensComponent:ShouldApplyDistortion ``

## `` LensComponent:ShouldApplyNodalOffsetOnTick ``

Возвращает true, если смещение узла будет автоматически применяться на такте этого компонента, в противном случае возвращает false

`` /Script/LensComponent.LensComponent:ShouldApplyNodalOffsetOnTick ``

## `` LensComponent:WasDistortionEvaluated ``

Возвращает значение true, если искажение оценивалось на этом такте

`` /Script/LensComponent.LensComponent:WasDistortionEvaluated ``

## `` LensComponent:WasNodalOffsetAppliedThisTick ``

Возвращает true, если смещение узла было применено на такте этого компонента, в противном случае возвращает false

`` /Script/LensComponent.LensComponent:WasNodalOffsetAppliedThisTick ``

