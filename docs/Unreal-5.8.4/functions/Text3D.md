# Text3D

[Все модули](README.md)

## `` Text3DBuildSystem:BlockBuildTexts ``

Выполняет все оставшиеся сборки текста без ограничения по времени.
Предупреждение. Это может вызвать задержку и должно использоваться только тогда, когда результат требуется немедленно, независимо от задержки.

`` /Script/Text3D.Text3DBuildSystem:BlockBuildTexts ``

## `` Text3DBuildSystem:IsBuildingText ``

Возвращает значение true, если создаются компоненты Text3D

`` /Script/Text3D.Text3DBuildSystem:IsBuildingText ``

## `` Text3DCharacterTransform:SetLocationEnabled ``

Расположение

`` /Script/Text3D.Text3DCharacterTransform:SetLocationEnabled ``

## `` Text3DCharacterTransform:SetRotateEnabled ``

Вращение

`` /Script/Text3D.Text3DCharacterTransform:SetRotateEnabled ``

## `` Text3DCharacterTransform:SetScaleEnabled ``

Масштаб

`` /Script/Text3D.Text3DCharacterTransform:SetScaleEnabled ``

## `` Text3DComponent:ForceUpdateText ``

Обновить текст для обновления состояния отрисовки

`` /Script/Text3D.Text3DComponent:ForceUpdateText ``

## `` Text3DComponent:GetBounds ``

Получить границы всего отрисованного текста

`` /Script/Text3D.Text3DComponent:GetBounds ``

## `` Text3DComponent:GetFont ``

Получить шрифт текста

`` /Script/Text3D.Text3DComponent:GetFont ``

## `` Text3DComponent:GetFormattedText ``

Возвращает свойство текста после форматирования виртуальной функцией FormatText.
Если FormatText не переопределён, возвращаемый FText будет таким же, как и свойство текста.

`` /Script/Text3D.Text3DComponent:GetFormattedText ``

## `` Text3DComponent:GetText ``

Получить текстовое значение

`` /Script/Text3D.Text3DComponent:GetText ``

## `` Text3DComponent:GetTypeface ``

Получить гарнитуру

`` /Script/Text3D.Text3DComponent:GetTypeface ``

## `` Text3DComponent:GetTypefaceNames ``

Получить поддерживаемые гарнитуры для текущего шрифта

`` /Script/Text3D.Text3DComponent:GetTypefaceNames ``

## `` Text3DComponent:GetUseBlockingBuild ``

Определяет, используются ли для text3d блокирующие сборки.
Если true, сборки будут выполняться с блокировкой (неинкрементально). В противном случае сборки выполняются инкрементально.
Если true, не будет означать, что сборка будет выполнена сразу: это будет означать, что при выполнении она будет выполнена неинкрементально (т. е. с завершением в том же кадре).

`` /Script/Text3D.Text3DComponent:GetUseBlockingBuild ``

## `` Text3DComponent:OpenProjectSettings ``

Открыть окно редактора настроек текстового проекта

`` /Script/Text3D.Text3DComponent:OpenProjectSettings ``

## `` Text3DComponent:SetBackMaterial ``

Установить фоновый материал текста

`` /Script/Text3D.Text3DComponent:SetBackMaterial ``

## `` Text3DComponent:SetBevel ``

Установить значение 3D-фаски

`` /Script/Text3D.Text3DComponent:SetBevel ``

## `` Text3DComponent:SetBevelMaterial ``

Установить материал фаски текста

`` /Script/Text3D.Text3DComponent:SetBevelMaterial ``

## `` Text3DComponent:SetBevelSegments ``

Установить количество сегментов, которые будут использоваться для тесселяции фаски

`` /Script/Text3D.Text3DComponent:SetBevelSegments ``

## `` Text3DComponent:SetBevelType ``

Установить тип 3D-фаски

`` /Script/Text3D.Text3DComponent:SetBevelType ``

## `` Text3DComponent:SetCastShadow ``

Устанавливает значение CastShadow.

`` /Script/Text3D.Text3DComponent:SetCastShadow ``

## `` Text3DComponent:SetExtrude ``

Установить размер экструзии текста и отправить сигнал на перестройку примитивов

`` /Script/Text3D.Text3DComponent:SetExtrude ``

## `` Text3DComponent:SetExtrudeMaterial ``

Установить материал экструзии текста

`` /Script/Text3D.Text3DComponent:SetExtrudeMaterial ``

## `` Text3DComponent:SetFont ``

Установить шрифт текста и отправить сигнал на перестройку примитивов

`` /Script/Text3D.Text3DComponent:SetFont ``

## `` Text3DComponent:SetFontSize ``

Задать размер шрифта текста

`` /Script/Text3D.Text3DComponent:SetFontSize ``

## `` Text3DComponent:SetFrontMaterial ``

Установить материал передней поверхности текста

`` /Script/Text3D.Text3DComponent:SetFrontMaterial ``

## `` Text3DComponent:SetHasMaxHeight ``

Включить / Отключить максимальную высоту

`` /Script/Text3D.Text3DComponent:SetHasMaxHeight ``

## `` Text3DComponent:SetHasMaxWidth ``

Включить / Отключить максимальную ширину

`` /Script/Text3D.Text3DComponent:SetHasMaxWidth ``

## `` Text3DComponent:SetHasOutline ``

Устанавливает, применяется ли контур.

`` /Script/Text3D.Text3DComponent:SetHasOutline ``

## `` Text3DComponent:SetHorizontalAlignment ``

Установить значение выравнивания по горизонтали и отправить сигнал на перестройку примитивов

`` /Script/Text3D.Text3DComponent:SetHorizontalAlignment ``

## `` Text3DComponent:SetKerning ``

Установить значение кернинга и отправить сигнал на перестройку примитивов

`` /Script/Text3D.Text3DComponent:SetKerning ``

## `` Text3DComponent:SetLineSpacing ``

Установить значение межстрочного интервала и отправить сигнал на перестройку примитивов

`` /Script/Text3D.Text3DComponent:SetLineSpacing ``

## `` Text3DComponent:SetMaxHeight ``

Установить максимальную высоту. Если высота больше, сетка будет уменьшена для соответствия значению MaxHeight

`` /Script/Text3D.Text3DComponent:SetMaxHeight ``

## `` Text3DComponent:SetMaxWidth ``

Установить максимальную ширину. Если ширина больше, сетка будет уменьшена для соответствия значению MaxWidth

`` /Script/Text3D.Text3DComponent:SetMaxWidth ``

## `` Text3DComponent:SetMaxWidthHandling ``

Задать обработку максимальной ширины: переносить или нет текст перед масштабированием, когда размер текста достигает максимальной ширины.

`` /Script/Text3D.Text3DComponent:SetMaxWidthHandling ``

## `` Text3DComponent:SetOutlineExpand ``

Установить ширину контура.

`` /Script/Text3D.Text3DComponent:SetOutlineExpand ``

## `` Text3DComponent:SetScaleProportionally ``

Устанавливает, следует ли пропорционально масштабировать сетку, когда установлено максимальное значение ширины/высоты

`` /Script/Text3D.Text3DComponent:SetScaleProportionally ``

## `` Text3DComponent:SetText ``

Установить текстовое значение и отправить сигнал на перестройку примитивов

`` /Script/Text3D.Text3DComponent:SetText ``

## `` Text3DComponent:SetTypeface ``

Задать гарнитуру

`` /Script/Text3D.Text3DComponent:SetTypeface ``

## `` Text3DComponent:SetUseBlockingBuild ``

Задать, следует ли использовать блокирующие сборки.
Если true, сборки будут выполняться с блокировкой (неинкрементально). В противном случае сборки выполняются инкрементально.
Если true, не будет означать, что сборка будет выполнена сразу: это будет означать, что при выполнении она будет выполнена неинкрементально (т. е. с завершением в том же кадре).

`` /Script/Text3D.Text3DComponent:SetUseBlockingBuild ``

## `` Text3DComponent:SetVerticalAlignment ``

Установить выравнивание по вертикали и отправить сигнал на перестройку примитивов

`` /Script/Text3D.Text3DComponent:SetVerticalAlignment ``

## `` Text3DComponent:SetWordSpacing ``

Установить значение интервала между словами и отправить сигнал на перестройку примитивов

`` /Script/Text3D.Text3DComponent:SetWordSpacing ``

## `` Text3DDefaultGeometryExtension:GetBevel ``

Получить значение 3D-фаски

`` /Script/Text3D.Text3DDefaultGeometryExtension:GetBevel ``

## `` Text3DDefaultGeometryExtension:GetBevelSegments ``

Получить количество сегментов, которые будут использоваться для тесселяции фаски

`` /Script/Text3D.Text3DDefaultGeometryExtension:GetBevelSegments ``

## `` Text3DDefaultGeometryExtension:GetBevelType ``

Получить тип 3D-фаски

`` /Script/Text3D.Text3DDefaultGeometryExtension:GetBevelType ``

## `` Text3DDefaultGeometryExtension:GetExtrude ``

Получить размер экструзии текста и отправить сигнал на повторную сборку примитивов

`` /Script/Text3D.Text3DDefaultGeometryExtension:GetExtrude ``

## `` Text3DDefaultGeometryExtension:GetOutline ``

Получить ширину контура.

`` /Script/Text3D.Text3DDefaultGeometryExtension:GetOutline ``

## `` Text3DDefaultGeometryExtension:GetUseOutline ``

Узнать, применяется контур или нет.

`` /Script/Text3D.Text3DDefaultGeometryExtension:GetUseOutline ``

## `` Text3DDefaultGeometryExtension:SetBevel ``

Установить значение 3D-фаски

`` /Script/Text3D.Text3DDefaultGeometryExtension:SetBevel ``

## `` Text3DDefaultGeometryExtension:SetBevelSegments ``

Установить количество сегментов, которые будут использоваться для тесселяции фаски

`` /Script/Text3D.Text3DDefaultGeometryExtension:SetBevelSegments ``

## `` Text3DDefaultGeometryExtension:SetBevelType ``

Установить тип 3D-фаски

`` /Script/Text3D.Text3DDefaultGeometryExtension:SetBevelType ``

## `` Text3DDefaultGeometryExtension:SetExtrude ``

Установить размер экструзии текста и отправить сигнал на повторную сборку примитивов

`` /Script/Text3D.Text3DDefaultGeometryExtension:SetExtrude ``

## `` Text3DDefaultGeometryExtension:SetOutline ``

Установить ширину контура.

`` /Script/Text3D.Text3DDefaultGeometryExtension:SetOutline ``

## `` Text3DDefaultGeometryExtension:SetUseOutline ``

Определяет, применяется контур или нет.

`` /Script/Text3D.Text3DDefaultGeometryExtension:SetUseOutline ``

## `` Text3DDefaultLayoutExtension:GetHorizontalAlignment ``

Получить значение выравнивания по горизонтали и отправить сигнал на повторную сборку примитивов

`` /Script/Text3D.Text3DDefaultLayoutExtension:GetHorizontalAlignment ``

## `` Text3DDefaultLayoutExtension:GetLineSpacing ``

Получить значение межстрочного интервала и отправить сигнал на повторную сборку примитивов

`` /Script/Text3D.Text3DDefaultLayoutExtension:GetLineSpacing ``

## `` Text3DDefaultLayoutExtension:GetMaxHeight ``

Получить максимальную высоту; если высота больше, сетка будет уменьшена, чтобы соответствовать значению MaxHeight

`` /Script/Text3D.Text3DDefaultLayoutExtension:GetMaxHeight ``

## `` Text3DDefaultLayoutExtension:GetMaxWidth ``

Получить максимальную ширину; если ширина больше, сетка будет уменьшена, чтобы соответствовать значению MaxWidth

`` /Script/Text3D.Text3DDefaultLayoutExtension:GetMaxWidth ``

## `` Text3DDefaultLayoutExtension:GetMaxWidthBehavior ``

Получить обработку максимальной ширины: переносить или нет текст перед масштабированием, когда размер текста достигает максимальной ширины

`` /Script/Text3D.Text3DDefaultLayoutExtension:GetMaxWidthBehavior ``

## `` Text3DDefaultLayoutExtension:GetScalesProportionally ``

Узнать, должна или нет пропорционально масштабироваться сетка, когда установлено максимальное значение ширины/высоты

`` /Script/Text3D.Text3DDefaultLayoutExtension:GetScalesProportionally ``

## `` Text3DDefaultLayoutExtension:GetTextShapingMethod ``

Получить текущий метод формирования текста

`` /Script/Text3D.Text3DDefaultLayoutExtension:GetTextShapingMethod ``

## `` Text3DDefaultLayoutExtension:GetTracking ``

Получить значение отслеживания и сигнал на перестройку примитивов

`` /Script/Text3D.Text3DDefaultLayoutExtension:GetTracking ``

## `` Text3DDefaultLayoutExtension:GetUseMaxHeight ``

Нужно или нет указывать максимальную высоту

`` /Script/Text3D.Text3DDefaultLayoutExtension:GetUseMaxHeight ``

## `` Text3DDefaultLayoutExtension:GetUseMaxWidth ``

Нужно или нет указывать максимальную ширину

`` /Script/Text3D.Text3DDefaultLayoutExtension:GetUseMaxWidth ``

## `` Text3DDefaultLayoutExtension:GetVerticalAlignment ``

Получить выравнивание по вертикали и отправить сигнал на повторную сборку примитивов

`` /Script/Text3D.Text3DDefaultLayoutExtension:GetVerticalAlignment ``

## `` Text3DDefaultLayoutExtension:GetWordSpacing ``

Получить значение интервала между словами и отправить сигнал на повторную сборку примитивов

`` /Script/Text3D.Text3DDefaultLayoutExtension:GetWordSpacing ``

## `` Text3DDefaultLayoutExtension:SetHorizontalAlignment ``

Установить значение выравнивания по горизонтали и отправить сигнал на повторную сборку примитивов

`` /Script/Text3D.Text3DDefaultLayoutExtension:SetHorizontalAlignment ``

## `` Text3DDefaultLayoutExtension:SetLineSpacing ``

Установить значение межстрочного интервала и отправить сигнал на повторную сборку примитивов

`` /Script/Text3D.Text3DDefaultLayoutExtension:SetLineSpacing ``

## `` Text3DDefaultLayoutExtension:SetMaxHeight ``

Установить максимальную высоту. Если высота больше, сетка будет уменьшена, чтобы соответствовать значению MaxHeight

`` /Script/Text3D.Text3DDefaultLayoutExtension:SetMaxHeight ``

## `` Text3DDefaultLayoutExtension:SetMaxWidth ``

Установить максимальную ширину. Если ширина больше, сетка будет уменьшена, чтобы соответствовать значению MaxWidth

`` /Script/Text3D.Text3DDefaultLayoutExtension:SetMaxWidth ``

## `` Text3DDefaultLayoutExtension:SetMaxWidthBehavior ``

Задать обработку максимальной ширины: переносить или нет текст перед масштабированием, когда размер текста достигает максимальной ширины.

`` /Script/Text3D.Text3DDefaultLayoutExtension:SetMaxWidthBehavior ``

## `` Text3DDefaultLayoutExtension:SetScaleProportionally ``

Определяет, масштабировать или нет сетку пропорционально, когда установлено максимальное значение ширины/высоты

`` /Script/Text3D.Text3DDefaultLayoutExtension:SetScaleProportionally ``

## `` Text3DDefaultLayoutExtension:SetTextShapingMethod ``

Задать метод для формирования текста

`` /Script/Text3D.Text3DDefaultLayoutExtension:SetTextShapingMethod ``

## `` Text3DDefaultLayoutExtension:SetTracking ``

Установить значение отслеживания и сигнал на перестройку примитивов

`` /Script/Text3D.Text3DDefaultLayoutExtension:SetTracking ``

## `` Text3DDefaultLayoutExtension:SetUseMaxHeight ``

Включить/отключить максимальную высоту

`` /Script/Text3D.Text3DDefaultLayoutExtension:SetUseMaxHeight ``

## `` Text3DDefaultLayoutExtension:SetUseMaxWidth ``

Включить/отключить максимальную ширину

`` /Script/Text3D.Text3DDefaultLayoutExtension:SetUseMaxWidth ``

## `` Text3DDefaultLayoutExtension:SetVerticalAlignment ``

Установить выравнивание по вертикали и отправить сигнал на повторную сборку примитивов

`` /Script/Text3D.Text3DDefaultLayoutExtension:SetVerticalAlignment ``

## `` Text3DDefaultLayoutExtension:SetWordSpacing ``

Установить значение интервала между словами и отправить сигнал на повторную сборку примитивов

`` /Script/Text3D.Text3DDefaultLayoutExtension:SetWordSpacing ``

## `` Text3DDefaultRenderingExtension:GetAffectDynamicIndirectLighting ``

Получить значение AffectDynamicIndirectLighting.

`` /Script/Text3D.Text3DDefaultRenderingExtension:GetAffectDynamicIndirectLighting ``

## `` Text3DDefaultRenderingExtension:GetAffectIndirectLightingWhileHidden ``

Получить значение AffectIndirectLightingWhileHidden.

`` /Script/Text3D.Text3DDefaultRenderingExtension:GetAffectIndirectLightingWhileHidden ``

## `` Text3DDefaultRenderingExtension:GetCastHiddenShadow ``

Получить значение CastHiddenShadow.

`` /Script/Text3D.Text3DDefaultRenderingExtension:GetCastHiddenShadow ``

## `` Text3DDefaultRenderingExtension:GetCastShadow ``

Получить значение CastShadow.

`` /Script/Text3D.Text3DDefaultRenderingExtension:GetCastShadow ``

## `` Text3DDefaultRenderingExtension:GetHoldout ``

Получить значение выборочного применения.

`` /Script/Text3D.Text3DDefaultRenderingExtension:GetHoldout ``

## `` Text3DDefaultRenderingExtension:SetAffectDynamicIndirectLighting ``

Установить значение AffectDynamicIndirectLighting.

`` /Script/Text3D.Text3DDefaultRenderingExtension:SetAffectDynamicIndirectLighting ``

## `` Text3DDefaultRenderingExtension:SetAffectIndirectLightingWhileHidden ``

Установить значение AffectIndirectLightingWhileHidden.

`` /Script/Text3D.Text3DDefaultRenderingExtension:SetAffectIndirectLightingWhileHidden ``

## `` Text3DDefaultRenderingExtension:SetCastHiddenShadow ``

Установить значение CastHiddenShadow.

`` /Script/Text3D.Text3DDefaultRenderingExtension:SetCastHiddenShadow ``

## `` Text3DDefaultRenderingExtension:SetCastShadow ``

Устанавливает значение CastShadow.

`` /Script/Text3D.Text3DDefaultRenderingExtension:SetCastShadow ``

## `` Text3DDefaultRenderingExtension:SetHoldout ``

Задать значение выборочного наложения.

`` /Script/Text3D.Text3DDefaultRenderingExtension:SetHoldout ``

## `` Text3DStaticMeshesRenderer:ConvertToStaticMesh ``

Преобразует текст в одиночную статичную сетку; это ресурсоёмкая операция

`` /Script/Text3D.Text3DStaticMeshesRenderer:ConvertToStaticMesh ``

## `` Text3DStaticMeshesRenderer:GetGlyphCount ``

Получает количество глифов шрифта, которые используются в данный момент

`` /Script/Text3D.Text3DStaticMeshesRenderer:GetGlyphCount ``

## `` Text3DStaticMeshesRenderer:GetGlyphMeshComponent ``

Получает StaticMeshComponent глифа

`` /Script/Text3D.Text3DStaticMeshesRenderer:GetGlyphMeshComponent ``

## `` Text3DStaticMeshesRenderer:GetGlyphMeshComponents ``

Получает все сетки глифов

`` /Script/Text3D.Text3DStaticMeshesRenderer:GetGlyphMeshComponents ``

