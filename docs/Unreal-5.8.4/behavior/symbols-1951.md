# Записи 1950001–1951000

[По модулям](README.md) · [Предыдущий том](symbols-1950.md) · [Следующий том](symbols-1952.md)

<a id="sym-1950001"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 6678 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PipelineVertexInputStateCreateInfo const & pipelineVertexInputStateCreateInfo) const
```

AST · строки 6678–6689

```
6680 Объявляет — std::size_t seed = 0;
6681 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineVertexInputStateCreateInfo.sType )
6682 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineVertexInputStateCreateInfo.pNext )
6683 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineVertexInputStateCreateInfo.flags )
6684 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineVertexInputStateCreateInfo.vertexBindingDescriptionCount )
6685 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineVertexInputStateCreateInfo.pVertexBindingDescriptions )
6686 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineVertexInputStateCreateInfo.vertexAttributeDescriptionCount )
6687 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineVertexInputStateCreateInfo.pVertexAttributeDescriptions )
6688 Возвращает seed
```

<a id="sym-1950002"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 6695 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PipelineInputAssemblyStateCreateInfo const & pipelineInputAssemblyStateCreateInfo) const
```

AST · строки 6695–6704

```
6697 Объявляет — std::size_t seed = 0;
6698 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineInputAssemblyStateCreateInfo.sType )
6699 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineInputAssemblyStateCreateInfo.pNext )
6700 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineInputAssemblyStateCreateInfo.flags )
6701 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineInputAssemblyStateCreateInfo.topology )
6702 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineInputAssemblyStateCreateInfo.primitiveRestartEnable )
6703 Возвращает seed
```

<a id="sym-1950003"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 6710 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PipelineTessellationStateCreateInfo const & pipelineTessellationStateCreateInfo) const
```

AST · строки 6710–6718

```
6712 Объявляет — std::size_t seed = 0;
6713 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineTessellationStateCreateInfo.sType )
6714 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineTessellationStateCreateInfo.pNext )
6715 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineTessellationStateCreateInfo.flags )
6716 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineTessellationStateCreateInfo.patchControlPoints )
6717 Возвращает seed
```

<a id="sym-1950004"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 6724 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PipelineViewportStateCreateInfo const & pipelineViewportStateCreateInfo) const
```

AST · строки 6724–6735

```
6726 Объявляет — std::size_t seed = 0;
6727 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineViewportStateCreateInfo.sType )
6728 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineViewportStateCreateInfo.pNext )
6729 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineViewportStateCreateInfo.flags )
6730 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineViewportStateCreateInfo.viewportCount )
6731 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineViewportStateCreateInfo.pViewports )
6732 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineViewportStateCreateInfo.scissorCount )
6733 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineViewportStateCreateInfo.pScissors )
6734 Возвращает seed
```

<a id="sym-1950005"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 6741 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PipelineRasterizationStateCreateInfo const & pipelineRasterizationStateCreateInfo) const
```

AST · строки 6741–6758

```
6743 Объявляет — std::size_t seed = 0;
6744 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineRasterizationStateCreateInfo.sType )
6745 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineRasterizationStateCreateInfo.pNext )
6746 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineRasterizationStateCreateInfo.flags )
6747 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineRasterizationStateCreateInfo.depthClampEnable )
6748 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineRasterizationStateCreateInfo.rasterizerDiscardEnable )
6749 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineRasterizationStateCreateInfo.polygonMode )
6750 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineRasterizationStateCreateInfo.cullMode )
6751 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineRasterizationStateCreateInfo.frontFace )
6752 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineRasterizationStateCreateInfo.depthBiasEnable )
6753 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineRasterizationStateCreateInfo.depthBiasConstantFactor )
6754 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineRasterizationStateCreateInfo.depthBiasClamp )
6755 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineRasterizationStateCreateInfo.depthBiasSlopeFactor )
6756 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineRasterizationStateCreateInfo.lineWidth )
6757 Возвращает seed
```

<a id="sym-1950006"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 6764 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PipelineMultisampleStateCreateInfo const & pipelineMultisampleStateCreateInfo) const
```

AST · строки 6764–6777

```
6766 Объявляет — std::size_t seed = 0;
6767 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineMultisampleStateCreateInfo.sType )
6768 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineMultisampleStateCreateInfo.pNext )
6769 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineMultisampleStateCreateInfo.flags )
6770 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineMultisampleStateCreateInfo.rasterizationSamples )
6771 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineMultisampleStateCreateInfo.sampleShadingEnable )
6772 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineMultisampleStateCreateInfo.minSampleShading )
6773 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineMultisampleStateCreateInfo.pSampleMask )
6774 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineMultisampleStateCreateInfo.alphaToCoverageEnable )
6775 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineMultisampleStateCreateInfo.alphaToOneEnable )
6776 Возвращает seed
```

<a id="sym-1950007"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 6783 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::StencilOpState const & stencilOpState) const
```

AST · строки 6783–6794

```
6785 Объявляет — std::size_t seed = 0;
6786 Вызывает VULKAN_HPP_HASH_COMBINE( seed, stencilOpState.failOp )
6787 Вызывает VULKAN_HPP_HASH_COMBINE( seed, stencilOpState.passOp )
6788 Вызывает VULKAN_HPP_HASH_COMBINE( seed, stencilOpState.depthFailOp )
6789 Вызывает VULKAN_HPP_HASH_COMBINE( seed, stencilOpState.compareOp )
6790 Вызывает VULKAN_HPP_HASH_COMBINE( seed, stencilOpState.compareMask )
6791 Вызывает VULKAN_HPP_HASH_COMBINE( seed, stencilOpState.writeMask )
6792 Вызывает VULKAN_HPP_HASH_COMBINE( seed, stencilOpState.reference )
6793 Возвращает seed
```

<a id="sym-1950008"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 6800 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PipelineDepthStencilStateCreateInfo const & pipelineDepthStencilStateCreateInfo) const
```

AST · строки 6800–6816

```
6802 Объявляет — std::size_t seed = 0;
6803 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineDepthStencilStateCreateInfo.sType )
6804 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineDepthStencilStateCreateInfo.pNext )
6805 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineDepthStencilStateCreateInfo.flags )
6806 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineDepthStencilStateCreateInfo.depthTestEnable )
6807 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineDepthStencilStateCreateInfo.depthWriteEnable )
6808 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineDepthStencilStateCreateInfo.depthCompareOp )
6809 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineDepthStencilStateCreateInfo.depthBoundsTestEnable )
6810 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineDepthStencilStateCreateInfo.stencilTestEnable )
6811 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineDepthStencilStateCreateInfo.front )
6812 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineDepthStencilStateCreateInfo.back )
6813 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineDepthStencilStateCreateInfo.minDepthBounds )
6814 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineDepthStencilStateCreateInfo.maxDepthBounds )
6815 Возвращает seed
```

<a id="sym-1950009"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 6822 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PipelineColorBlendAttachmentState const & pipelineColorBlendAttachmentState) const
```

AST · строки 6822–6834

```
6824 Объявляет — std::size_t seed = 0;
6825 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineColorBlendAttachmentState.blendEnable )
6826 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineColorBlendAttachmentState.srcColorBlendFactor )
6827 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineColorBlendAttachmentState.dstColorBlendFactor )
6828 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineColorBlendAttachmentState.colorBlendOp )
6829 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineColorBlendAttachmentState.srcAlphaBlendFactor )
6830 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineColorBlendAttachmentState.dstAlphaBlendFactor )
6831 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineColorBlendAttachmentState.alphaBlendOp )
6832 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineColorBlendAttachmentState.colorWriteMask )
6833 Возвращает seed
```

<a id="sym-1950010"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 6840 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PipelineColorBlendStateCreateInfo const & pipelineColorBlendStateCreateInfo) const
```

AST · строки 6840–6855

```
6842 Объявляет — std::size_t seed = 0;
6843 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineColorBlendStateCreateInfo.sType )
6844 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineColorBlendStateCreateInfo.pNext )
6845 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineColorBlendStateCreateInfo.flags )
6846 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineColorBlendStateCreateInfo.logicOpEnable )
6847 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineColorBlendStateCreateInfo.logicOp )
6848 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineColorBlendStateCreateInfo.attachmentCount )
6849 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineColorBlendStateCreateInfo.pAttachments )
6850 Цикл — for ( size_t i = 0; i < 4; ++i )
6852   Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineColorBlendStateCreateInfo.blendConstants[i] )
6854 Возвращает seed
```

<a id="sym-1950011"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 6861 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PipelineDynamicStateCreateInfo const & pipelineDynamicStateCreateInfo) const
```

AST · строки 6861–6870

```
6863 Объявляет — std::size_t seed = 0;
6864 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineDynamicStateCreateInfo.sType )
6865 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineDynamicStateCreateInfo.pNext )
6866 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineDynamicStateCreateInfo.flags )
6867 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineDynamicStateCreateInfo.dynamicStateCount )
6868 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineDynamicStateCreateInfo.pDynamicStates )
6869 Возвращает seed
```

<a id="sym-1950012"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 6876 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::GraphicsPipelineCreateInfo const & graphicsPipelineCreateInfo) const
```

AST · строки 6876–6899

```
6878 Объявляет — std::size_t seed = 0;
6879 Вызывает VULKAN_HPP_HASH_COMBINE( seed, graphicsPipelineCreateInfo.sType )
6880 Вызывает VULKAN_HPP_HASH_COMBINE( seed, graphicsPipelineCreateInfo.pNext )
6881 Вызывает VULKAN_HPP_HASH_COMBINE( seed, graphicsPipelineCreateInfo.flags )
6882 Вызывает VULKAN_HPP_HASH_COMBINE( seed, graphicsPipelineCreateInfo.stageCount )
6883 Вызывает VULKAN_HPP_HASH_COMBINE( seed, graphicsPipelineCreateInfo.pStages )
6884 Вызывает VULKAN_HPP_HASH_COMBINE( seed, graphicsPipelineCreateInfo.pVertexInputState )
6885 Вызывает VULKAN_HPP_HASH_COMBINE( seed, graphicsPipelineCreateInfo.pInputAssemblyState )
6886 Вызывает VULKAN_HPP_HASH_COMBINE( seed, graphicsPipelineCreateInfo.pTessellationState )
6887 Вызывает VULKAN_HPP_HASH_COMBINE( seed, graphicsPipelineCreateInfo.pViewportState )
6888 Вызывает VULKAN_HPP_HASH_COMBINE( seed, graphicsPipelineCreateInfo.pRasterizationState )
6889 Вызывает VULKAN_HPP_HASH_COMBINE( seed, graphicsPipelineCreateInfo.pMultisampleState )
6890 Вызывает VULKAN_HPP_HASH_COMBINE( seed, graphicsPipelineCreateInfo.pDepthStencilState )
6891 Вызывает VULKAN_HPP_HASH_COMBINE( seed, graphicsPipelineCreateInfo.pColorBlendState )
6892 Вызывает VULKAN_HPP_HASH_COMBINE( seed, graphicsPipelineCreateInfo.pDynamicState )
6893 Вызывает VULKAN_HPP_HASH_COMBINE( seed, graphicsPipelineCreateInfo.layout )
6894 Вызывает VULKAN_HPP_HASH_COMBINE( seed, graphicsPipelineCreateInfo.renderPass )
6895 Вызывает VULKAN_HPP_HASH_COMBINE( seed, graphicsPipelineCreateInfo.subpass )
6896 Вызывает VULKAN_HPP_HASH_COMBINE( seed, graphicsPipelineCreateInfo.basePipelineHandle )
6897 Вызывает VULKAN_HPP_HASH_COMBINE( seed, graphicsPipelineCreateInfo.basePipelineIndex )
6898 Возвращает seed
```

<a id="sym-1950013"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 6905 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::GraphicsPipelineLibraryCreateInfoEXT const & graphicsPipelineLibraryCreateInfoEXT) const
```

AST · строки 6905–6912

```
6907 Объявляет — std::size_t seed = 0;
6908 Вызывает VULKAN_HPP_HASH_COMBINE( seed, graphicsPipelineLibraryCreateInfoEXT.sType )
6909 Вызывает VULKAN_HPP_HASH_COMBINE( seed, graphicsPipelineLibraryCreateInfoEXT.pNext )
6910 Вызывает VULKAN_HPP_HASH_COMBINE( seed, graphicsPipelineLibraryCreateInfoEXT.flags )
6911 Возвращает seed
```

<a id="sym-1950014"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 6918 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::GraphicsShaderGroupCreateInfoNV const & graphicsShaderGroupCreateInfoNV) const
```

AST · строки 6918–6928

```
6920 Объявляет — std::size_t seed = 0;
6921 Вызывает VULKAN_HPP_HASH_COMBINE( seed, graphicsShaderGroupCreateInfoNV.sType )
6922 Вызывает VULKAN_HPP_HASH_COMBINE( seed, graphicsShaderGroupCreateInfoNV.pNext )
6923 Вызывает VULKAN_HPP_HASH_COMBINE( seed, graphicsShaderGroupCreateInfoNV.stageCount )
6924 Вызывает VULKAN_HPP_HASH_COMBINE( seed, graphicsShaderGroupCreateInfoNV.pStages )
6925 Вызывает VULKAN_HPP_HASH_COMBINE( seed, graphicsShaderGroupCreateInfoNV.pVertexInputState )
6926 Вызывает VULKAN_HPP_HASH_COMBINE( seed, graphicsShaderGroupCreateInfoNV.pTessellationState )
6927 Возвращает seed
```

<a id="sym-1950015"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 6935 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::GraphicsPipelineShaderGroupsCreateInfoNV const & graphicsPipelineShaderGroupsCreateInfoNV) const
```

AST · строки 6935–6945

```
6937 Объявляет — std::size_t seed = 0;
6938 Вызывает VULKAN_HPP_HASH_COMBINE( seed, graphicsPipelineShaderGroupsCreateInfoNV.sType )
6939 Вызывает VULKAN_HPP_HASH_COMBINE( seed, graphicsPipelineShaderGroupsCreateInfoNV.pNext )
6940 Вызывает VULKAN_HPP_HASH_COMBINE( seed, graphicsPipelineShaderGroupsCreateInfoNV.groupCount )
6941 Вызывает VULKAN_HPP_HASH_COMBINE( seed, graphicsPipelineShaderGroupsCreateInfoNV.pGroups )
6942 Вызывает VULKAN_HPP_HASH_COMBINE( seed, graphicsPipelineShaderGroupsCreateInfoNV.pipelineCount )
6943 Вызывает VULKAN_HPP_HASH_COMBINE( seed, graphicsPipelineShaderGroupsCreateInfoNV.pPipelines )
6944 Возвращает seed
```

<a id="sym-1950016"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 6951 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::XYColorEXT const & xYColorEXT) const
```

AST · строки 6951–6957

```
6953 Объявляет — std::size_t seed = 0;
6954 Вызывает VULKAN_HPP_HASH_COMBINE( seed, xYColorEXT.x )
6955 Вызывает VULKAN_HPP_HASH_COMBINE( seed, xYColorEXT.y )
6956 Возвращает seed
```

<a id="sym-1950017"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 6963 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::HdrMetadataEXT const & hdrMetadataEXT) const
```

AST · строки 6963–6977

```
6965 Объявляет — std::size_t seed = 0;
6966 Вызывает VULKAN_HPP_HASH_COMBINE( seed, hdrMetadataEXT.sType )
6967 Вызывает VULKAN_HPP_HASH_COMBINE( seed, hdrMetadataEXT.pNext )
6968 Вызывает VULKAN_HPP_HASH_COMBINE( seed, hdrMetadataEXT.displayPrimaryRed )
6969 Вызывает VULKAN_HPP_HASH_COMBINE( seed, hdrMetadataEXT.displayPrimaryGreen )
6970 Вызывает VULKAN_HPP_HASH_COMBINE( seed, hdrMetadataEXT.displayPrimaryBlue )
6971 Вызывает VULKAN_HPP_HASH_COMBINE( seed, hdrMetadataEXT.whitePoint )
6972 Вызывает VULKAN_HPP_HASH_COMBINE( seed, hdrMetadataEXT.maxLuminance )
6973 Вызывает VULKAN_HPP_HASH_COMBINE( seed, hdrMetadataEXT.minLuminance )
6974 Вызывает VULKAN_HPP_HASH_COMBINE( seed, hdrMetadataEXT.maxContentLightLevel )
6975 Вызывает VULKAN_HPP_HASH_COMBINE( seed, hdrMetadataEXT.maxFrameAverageLightLevel )
6976 Возвращает seed
```

<a id="sym-1950018"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 6983 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::HdrVividDynamicMetadataHUAWEI const & hdrVividDynamicMetadataHUAWEI) const
```

AST · строки 6983–6991

```
6985 Объявляет — std::size_t seed = 0;
6986 Вызывает VULKAN_HPP_HASH_COMBINE( seed, hdrVividDynamicMetadataHUAWEI.sType )
6987 Вызывает VULKAN_HPP_HASH_COMBINE( seed, hdrVividDynamicMetadataHUAWEI.pNext )
6988 Вызывает VULKAN_HPP_HASH_COMBINE( seed, hdrVividDynamicMetadataHUAWEI.dynamicMetadataSize )
6989 Вызывает VULKAN_HPP_HASH_COMBINE( seed, hdrVividDynamicMetadataHUAWEI.pDynamicMetadata )
6990 Возвращает seed
```

<a id="sym-1950019"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 6997 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::HeadlessSurfaceCreateInfoEXT const & headlessSurfaceCreateInfoEXT) const
```

AST · строки 6997–7004

```
6999 Объявляет — std::size_t seed = 0;
7000 Вызывает VULKAN_HPP_HASH_COMBINE( seed, headlessSurfaceCreateInfoEXT.sType )
7001 Вызывает VULKAN_HPP_HASH_COMBINE( seed, headlessSurfaceCreateInfoEXT.pNext )
7002 Вызывает VULKAN_HPP_HASH_COMBINE( seed, headlessSurfaceCreateInfoEXT.flags )
7003 Возвращает seed
```

<a id="sym-1950020"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 7010 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::HostAddressRangeConstEXT const & hostAddressRangeConstEXT) const
```

AST · строки 7010–7016

```
7012 Объявляет — std::size_t seed = 0;
7013 Вызывает VULKAN_HPP_HASH_COMBINE( seed, hostAddressRangeConstEXT.address )
7014 Вызывает VULKAN_HPP_HASH_COMBINE( seed, hostAddressRangeConstEXT.size )
7015 Возвращает seed
```

<a id="sym-1950021"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 7022 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::HostAddressRangeEXT const & hostAddressRangeEXT) const
```

AST · строки 7022–7028

```
7024 Объявляет — std::size_t seed = 0;
7025 Вызывает VULKAN_HPP_HASH_COMBINE( seed, hostAddressRangeEXT.address )
7026 Вызывает VULKAN_HPP_HASH_COMBINE( seed, hostAddressRangeEXT.size )
7027 Возвращает seed
```

<a id="sym-1950022"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 7034 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::HostImageCopyDevicePerformanceQuery const & hostImageCopyDevicePerformanceQuery) const
```

AST · строки 7034–7042

```
7036 Объявляет — std::size_t seed = 0;
7037 Вызывает VULKAN_HPP_HASH_COMBINE( seed, hostImageCopyDevicePerformanceQuery.sType )
7038 Вызывает VULKAN_HPP_HASH_COMBINE( seed, hostImageCopyDevicePerformanceQuery.pNext )
7039 Вызывает VULKAN_HPP_HASH_COMBINE( seed, hostImageCopyDevicePerformanceQuery.optimalDeviceAccess )
7040 Вызывает VULKAN_HPP_HASH_COMBINE( seed, hostImageCopyDevicePerformanceQuery.identicalMemoryLayout )
7041 Возвращает seed
```

<a id="sym-1950023"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 7048 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::HostImageLayoutTransitionInfo const & hostImageLayoutTransitionInfo) const
```

AST · строки 7048–7058

```
7050 Объявляет — std::size_t seed = 0;
7051 Вызывает VULKAN_HPP_HASH_COMBINE( seed, hostImageLayoutTransitionInfo.sType )
7052 Вызывает VULKAN_HPP_HASH_COMBINE( seed, hostImageLayoutTransitionInfo.pNext )
7053 Вызывает VULKAN_HPP_HASH_COMBINE( seed, hostImageLayoutTransitionInfo.image )
7054 Вызывает VULKAN_HPP_HASH_COMBINE( seed, hostImageLayoutTransitionInfo.oldLayout )
7055 Вызывает VULKAN_HPP_HASH_COMBINE( seed, hostImageLayoutTransitionInfo.newLayout )
7056 Вызывает VULKAN_HPP_HASH_COMBINE( seed, hostImageLayoutTransitionInfo.subresourceRange )
7057 Возвращает seed
```

<a id="sym-1950024"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 7065 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::IOSSurfaceCreateInfoMVK const & iOSSurfaceCreateInfoMVK) const
```

AST · строки 7065–7073

```
7067 Объявляет — std::size_t seed = 0;
7068 Вызывает VULKAN_HPP_HASH_COMBINE( seed, iOSSurfaceCreateInfoMVK.sType )
7069 Вызывает VULKAN_HPP_HASH_COMBINE( seed, iOSSurfaceCreateInfoMVK.pNext )
7070 Вызывает VULKAN_HPP_HASH_COMBINE( seed, iOSSurfaceCreateInfoMVK.flags )
7071 Вызывает VULKAN_HPP_HASH_COMBINE( seed, iOSSurfaceCreateInfoMVK.pView )
7072 Возвращает seed
```

<a id="sym-1950025"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 7080 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::ImageAlignmentControlCreateInfoMESA const & imageAlignmentControlCreateInfoMESA) const
```

AST · строки 7080–7087

```
7082 Объявляет — std::size_t seed = 0;
7083 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageAlignmentControlCreateInfoMESA.sType )
7084 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageAlignmentControlCreateInfoMESA.pNext )
7085 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageAlignmentControlCreateInfoMESA.maximumRequestedAlignment )
7086 Возвращает seed
```

<a id="sym-1950026"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 7093 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::ImageBlit const & imageBlit) const
```

AST · строки 7093–7107

```
7095 Объявляет — std::size_t seed = 0;
7096 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageBlit.srcSubresource )
7097 Цикл — for ( size_t i = 0; i < 2; ++i )
7099   Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageBlit.srcOffsets[i] )
7101 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageBlit.dstSubresource )
7102 Цикл — for ( size_t i = 0; i < 2; ++i )
7104   Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageBlit.dstOffsets[i] )
7106 Возвращает seed
```

<a id="sym-1950027"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 7113 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::ImageCaptureDescriptorDataInfoEXT const & imageCaptureDescriptorDataInfoEXT) const
```

AST · строки 7113–7120

```
7115 Объявляет — std::size_t seed = 0;
7116 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageCaptureDescriptorDataInfoEXT.sType )
7117 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageCaptureDescriptorDataInfoEXT.pNext )
7118 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageCaptureDescriptorDataInfoEXT.image )
7119 Возвращает seed
```

<a id="sym-1950028"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 7126 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::ImageCompressionControlEXT const & imageCompressionControlEXT) const
```

AST · строки 7126–7135

```
7128 Объявляет — std::size_t seed = 0;
7129 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageCompressionControlEXT.sType )
7130 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageCompressionControlEXT.pNext )
7131 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageCompressionControlEXT.flags )
7132 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageCompressionControlEXT.compressionControlPlaneCount )
7133 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageCompressionControlEXT.pFixedRateFlags )
7134 Возвращает seed
```

<a id="sym-1950029"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 7141 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::ImageCompressionPropertiesEXT const & imageCompressionPropertiesEXT) const
```

AST · строки 7141–7149

```
7143 Объявляет — std::size_t seed = 0;
7144 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageCompressionPropertiesEXT.sType )
7145 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageCompressionPropertiesEXT.pNext )
7146 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageCompressionPropertiesEXT.imageCompressionFlags )
7147 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageCompressionPropertiesEXT.imageCompressionFixedRateFlags )
7148 Возвращает seed
```

<a id="sym-1950030"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 7156 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::ImageFormatConstraintsInfoFUCHSIA const & imageFormatConstraintsInfoFUCHSIA) const
```

AST · строки 7156–7168

```
7158 Объявляет — std::size_t seed = 0;
7159 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageFormatConstraintsInfoFUCHSIA.sType )
7160 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageFormatConstraintsInfoFUCHSIA.pNext )
7161 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageFormatConstraintsInfoFUCHSIA.imageCreateInfo )
7162 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageFormatConstraintsInfoFUCHSIA.requiredFormatFeatures )
7163 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageFormatConstraintsInfoFUCHSIA.flags )
7164 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageFormatConstraintsInfoFUCHSIA.sysmemPixelFormat )
7165 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageFormatConstraintsInfoFUCHSIA.colorSpaceCount )
7166 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageFormatConstraintsInfoFUCHSIA.pColorSpaces )
7167 Возвращает seed
```

<a id="sym-1950031"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 7176 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::ImageConstraintsInfoFUCHSIA const & imageConstraintsInfoFUCHSIA) const
```

AST · строки 7176–7186

```
7178 Объявляет — std::size_t seed = 0;
7179 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageConstraintsInfoFUCHSIA.sType )
7180 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageConstraintsInfoFUCHSIA.pNext )
7181 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageConstraintsInfoFUCHSIA.formatConstraintsCount )
7182 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageConstraintsInfoFUCHSIA.pFormatConstraints )
7183 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageConstraintsInfoFUCHSIA.bufferCollectionConstraints )
7184 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageConstraintsInfoFUCHSIA.flags )
7185 Возвращает seed
```

<a id="sym-1950032"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 7193 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::ImageCopy const & imageCopy) const
```

AST · строки 7193–7202

```
7195 Объявляет — std::size_t seed = 0;
7196 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageCopy.srcSubresource )
7197 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageCopy.srcOffset )
7198 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageCopy.dstSubresource )
7199 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageCopy.dstOffset )
7200 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageCopy.extent )
7201 Возвращает seed
```

<a id="sym-1950033"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 7208 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::ImageViewCreateInfo const & imageViewCreateInfo) const
```

AST · строки 7208–7220

```
7210 Объявляет — std::size_t seed = 0;
7211 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageViewCreateInfo.sType )
7212 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageViewCreateInfo.pNext )
7213 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageViewCreateInfo.flags )
7214 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageViewCreateInfo.image )
7215 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageViewCreateInfo.viewType )
7216 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageViewCreateInfo.format )
7217 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageViewCreateInfo.components )
7218 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageViewCreateInfo.subresourceRange )
7219 Возвращает seed
```

<a id="sym-1950034"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 7226 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::ImageDescriptorInfoEXT const & imageDescriptorInfoEXT) const
```

AST · строки 7226–7234

```
7228 Объявляет — std::size_t seed = 0;
7229 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageDescriptorInfoEXT.sType )
7230 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageDescriptorInfoEXT.pNext )
7231 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageDescriptorInfoEXT.pView )
7232 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageDescriptorInfoEXT.layout )
7233 Возвращает seed
```

<a id="sym-1950035"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 7240 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::SubresourceLayout const & subresourceLayout) const
```

AST · строки 7240–7249

```
7242 Объявляет — std::size_t seed = 0;
7243 Вызывает VULKAN_HPP_HASH_COMBINE( seed, subresourceLayout.offset )
7244 Вызывает VULKAN_HPP_HASH_COMBINE( seed, subresourceLayout.size )
7245 Вызывает VULKAN_HPP_HASH_COMBINE( seed, subresourceLayout.rowPitch )
7246 Вызывает VULKAN_HPP_HASH_COMBINE( seed, subresourceLayout.arrayPitch )
7247 Вызывает VULKAN_HPP_HASH_COMBINE( seed, subresourceLayout.depthPitch )
7248 Возвращает seed
```

<a id="sym-1950036"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 7255 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::ImageDrmFormatModifierExplicitCreateInfoEXT const & imageDrmFormatModifierExplicitCreateInfoEXT) const
```

AST · строки 7255–7265

```
7258 Объявляет — std::size_t seed = 0;
7259 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageDrmFormatModifierExplicitCreateInfoEXT.sType )
7260 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageDrmFormatModifierExplicitCreateInfoEXT.pNext )
7261 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageDrmFormatModifierExplicitCreateInfoEXT.drmFormatModifier )
7262 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageDrmFormatModifierExplicitCreateInfoEXT.drmFormatModifierPlaneCount )
7263 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageDrmFormatModifierExplicitCreateInfoEXT.pPlaneLayouts )
7264 Возвращает seed
```

<a id="sym-1950037"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 7272 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::ImageDrmFormatModifierListCreateInfoEXT const & imageDrmFormatModifierListCreateInfoEXT) const
```

AST · строки 7272–7280

```
7274 Объявляет — std::size_t seed = 0;
7275 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageDrmFormatModifierListCreateInfoEXT.sType )
7276 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageDrmFormatModifierListCreateInfoEXT.pNext )
7277 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageDrmFormatModifierListCreateInfoEXT.drmFormatModifierCount )
7278 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageDrmFormatModifierListCreateInfoEXT.pDrmFormatModifiers )
7279 Возвращает seed
```

<a id="sym-1950038"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 7286 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::ImageDrmFormatModifierPropertiesEXT const & imageDrmFormatModifierPropertiesEXT) const
```

AST · строки 7286–7293

```
7288 Объявляет — std::size_t seed = 0;
7289 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageDrmFormatModifierPropertiesEXT.sType )
7290 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageDrmFormatModifierPropertiesEXT.pNext )
7291 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageDrmFormatModifierPropertiesEXT.drmFormatModifier )
7292 Возвращает seed
```

<a id="sym-1950039"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 7299 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::ImageFormatListCreateInfo const & imageFormatListCreateInfo) const
```

AST · строки 7299–7307

```
7301 Объявляет — std::size_t seed = 0;
7302 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageFormatListCreateInfo.sType )
7303 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageFormatListCreateInfo.pNext )
7304 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageFormatListCreateInfo.viewFormatCount )
7305 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageFormatListCreateInfo.pViewFormats )
7306 Возвращает seed
```

<a id="sym-1950040"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 7313 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::ImageFormatProperties2 const & imageFormatProperties2) const
```

AST · строки 7313–7320

```
7315 Объявляет — std::size_t seed = 0;
7316 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageFormatProperties2.sType )
7317 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageFormatProperties2.pNext )
7318 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageFormatProperties2.imageFormatProperties )
7319 Возвращает seed
```

<a id="sym-1950041"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 7326 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::ImageMemoryBarrier const & imageMemoryBarrier) const
```

AST · строки 7326–7340

```
7328 Объявляет — std::size_t seed = 0;
7329 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageMemoryBarrier.sType )
7330 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageMemoryBarrier.pNext )
7331 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageMemoryBarrier.srcAccessMask )
7332 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageMemoryBarrier.dstAccessMask )
7333 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageMemoryBarrier.oldLayout )
7334 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageMemoryBarrier.newLayout )
7335 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageMemoryBarrier.srcQueueFamilyIndex )
7336 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageMemoryBarrier.dstQueueFamilyIndex )
7337 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageMemoryBarrier.image )
7338 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageMemoryBarrier.subresourceRange )
7339 Возвращает seed
```

<a id="sym-1950042"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 7346 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::ImageMemoryRequirementsInfo2 const & imageMemoryRequirementsInfo2) const
```

AST · строки 7346–7353

```
7348 Объявляет — std::size_t seed = 0;
7349 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageMemoryRequirementsInfo2.sType )
7350 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageMemoryRequirementsInfo2.pNext )
7351 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageMemoryRequirementsInfo2.image )
7352 Возвращает seed
```

<a id="sym-1950043"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 7360 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::ImagePipeSurfaceCreateInfoFUCHSIA const & imagePipeSurfaceCreateInfoFUCHSIA) const
```

AST · строки 7360–7368

```
7362 Объявляет — std::size_t seed = 0;
7363 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imagePipeSurfaceCreateInfoFUCHSIA.sType )
7364 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imagePipeSurfaceCreateInfoFUCHSIA.pNext )
7365 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imagePipeSurfaceCreateInfoFUCHSIA.flags )
7366 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imagePipeSurfaceCreateInfoFUCHSIA.imagePipeHandle )
7367 Возвращает seed
```

<a id="sym-1950044"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 7375 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::ImagePlaneMemoryRequirementsInfo const & imagePlaneMemoryRequirementsInfo) const
```

AST · строки 7375–7382

```
7377 Объявляет — std::size_t seed = 0;
7378 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imagePlaneMemoryRequirementsInfo.sType )
7379 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imagePlaneMemoryRequirementsInfo.pNext )
7380 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imagePlaneMemoryRequirementsInfo.planeAspect )
7381 Возвращает seed
```

<a id="sym-1950045"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 7388 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::ImageResolve const & imageResolve) const
```

AST · строки 7388–7397

```
7390 Объявляет — std::size_t seed = 0;
7391 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageResolve.srcSubresource )
7392 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageResolve.srcOffset )
7393 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageResolve.dstSubresource )
7394 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageResolve.dstOffset )
7395 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageResolve.extent )
7396 Возвращает seed
```

<a id="sym-1950046"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 7403 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::ImageResolve2 const & imageResolve2) const
```

AST · строки 7403–7414

```
7405 Объявляет — std::size_t seed = 0;
7406 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageResolve2.sType )
7407 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageResolve2.pNext )
7408 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageResolve2.srcSubresource )
7409 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageResolve2.srcOffset )
7410 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageResolve2.dstSubresource )
7411 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageResolve2.dstOffset )
7412 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageResolve2.extent )
7413 Возвращает seed
```

<a id="sym-1950047"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 7420 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::ImageSparseMemoryRequirementsInfo2 const & imageSparseMemoryRequirementsInfo2) const
```

AST · строки 7420–7427

```
7422 Объявляет — std::size_t seed = 0;
7423 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageSparseMemoryRequirementsInfo2.sType )
7424 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageSparseMemoryRequirementsInfo2.pNext )
7425 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageSparseMemoryRequirementsInfo2.image )
7426 Возвращает seed
```

<a id="sym-1950048"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 7433 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::ImageStencilUsageCreateInfo const & imageStencilUsageCreateInfo) const
```

AST · строки 7433–7440

```
7435 Объявляет — std::size_t seed = 0;
7436 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageStencilUsageCreateInfo.sType )
7437 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageStencilUsageCreateInfo.pNext )
7438 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageStencilUsageCreateInfo.stencilUsage )
7439 Возвращает seed
```

<a id="sym-1950049"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 7446 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::ImageSwapchainCreateInfoKHR const & imageSwapchainCreateInfoKHR) const
```

AST · строки 7446–7453

```
7448 Объявляет — std::size_t seed = 0;
7449 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageSwapchainCreateInfoKHR.sType )
7450 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageSwapchainCreateInfoKHR.pNext )
7451 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageSwapchainCreateInfoKHR.swapchain )
7452 Возвращает seed
```

<a id="sym-1950050"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 7459 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::ImageViewASTCDecodeModeEXT const & imageViewASTCDecodeModeEXT) const
```

AST · строки 7459–7466

```
7461 Объявляет — std::size_t seed = 0;
7462 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageViewASTCDecodeModeEXT.sType )
7463 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageViewASTCDecodeModeEXT.pNext )
7464 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageViewASTCDecodeModeEXT.decodeMode )
7465 Возвращает seed
```

<a id="sym-1950051"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 7472 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::ImageViewAddressPropertiesNVX const & imageViewAddressPropertiesNVX) const
```

AST · строки 7472–7480

```
7474 Объявляет — std::size_t seed = 0;
7475 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageViewAddressPropertiesNVX.sType )
7476 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageViewAddressPropertiesNVX.pNext )
7477 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageViewAddressPropertiesNVX.deviceAddress )
7478 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageViewAddressPropertiesNVX.size )
7479 Возвращает seed
```

<a id="sym-1950052"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 7487 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::ImageViewCaptureDescriptorDataInfoEXT const & imageViewCaptureDescriptorDataInfoEXT) const
```

AST · строки 7487–7494

```
7489 Объявляет — std::size_t seed = 0;
7490 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageViewCaptureDescriptorDataInfoEXT.sType )
7491 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageViewCaptureDescriptorDataInfoEXT.pNext )
7492 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageViewCaptureDescriptorDataInfoEXT.imageView )
7493 Возвращает seed
```

<a id="sym-1950053"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 7500 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::ImageViewHandleInfoNVX const & imageViewHandleInfoNVX) const
```

AST · строки 7500–7509

```
7502 Объявляет — std::size_t seed = 0;
7503 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageViewHandleInfoNVX.sType )
7504 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageViewHandleInfoNVX.pNext )
7505 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageViewHandleInfoNVX.imageView )
7506 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageViewHandleInfoNVX.descriptorType )
7507 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageViewHandleInfoNVX.sampler )
7508 Возвращает seed
```

<a id="sym-1950054"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 7515 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::ImageViewMinLodCreateInfoEXT const & imageViewMinLodCreateInfoEXT) const
```

AST · строки 7515–7522

```
7517 Объявляет — std::size_t seed = 0;
7518 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageViewMinLodCreateInfoEXT.sType )
7519 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageViewMinLodCreateInfoEXT.pNext )
7520 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageViewMinLodCreateInfoEXT.minLod )
7521 Возвращает seed
```

<a id="sym-1950055"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 7528 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::ImageViewSampleWeightCreateInfoQCOM const & imageViewSampleWeightCreateInfoQCOM) const
```

AST · строки 7528–7537

```
7530 Объявляет — std::size_t seed = 0;
7531 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageViewSampleWeightCreateInfoQCOM.sType )
7532 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageViewSampleWeightCreateInfoQCOM.pNext )
7533 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageViewSampleWeightCreateInfoQCOM.filterCenter )
7534 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageViewSampleWeightCreateInfoQCOM.filterSize )
7535 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageViewSampleWeightCreateInfoQCOM.numPhases )
7536 Возвращает seed
```

<a id="sym-1950056"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 7543 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::ImageViewSlicedCreateInfoEXT const & imageViewSlicedCreateInfoEXT) const
```

AST · строки 7543–7551

```
7545 Объявляет — std::size_t seed = 0;
7546 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageViewSlicedCreateInfoEXT.sType )
7547 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageViewSlicedCreateInfoEXT.pNext )
7548 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageViewSlicedCreateInfoEXT.sliceOffset )
7549 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageViewSlicedCreateInfoEXT.sliceCount )
7550 Возвращает seed
```

<a id="sym-1950057"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 7557 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::ImageViewUsageCreateInfo const & imageViewUsageCreateInfo) const
```

AST · строки 7557–7564

```
7559 Объявляет — std::size_t seed = 0;
7560 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageViewUsageCreateInfo.sType )
7561 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageViewUsageCreateInfo.pNext )
7562 Вызывает VULKAN_HPP_HASH_COMBINE( seed, imageViewUsageCreateInfo.usage )
7563 Возвращает seed
```

<a id="sym-1950058"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 7572 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::ImportAndroidHardwareBufferInfoANDROID const & importAndroidHardwareBufferInfoANDROID) const
```

AST · строки 7572–7579

```
7574 Объявляет — std::size_t seed = 0;
7575 Вызывает VULKAN_HPP_HASH_COMBINE( seed, importAndroidHardwareBufferInfoANDROID.sType )
7576 Вызывает VULKAN_HPP_HASH_COMBINE( seed, importAndroidHardwareBufferInfoANDROID.pNext )
7577 Вызывает VULKAN_HPP_HASH_COMBINE( seed, importAndroidHardwareBufferInfoANDROID.buffer )
7578 Возвращает seed
```

<a id="sym-1950059"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 7586 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::ImportFenceFdInfoKHR const & importFenceFdInfoKHR) const
```

AST · строки 7586–7596

```
7588 Объявляет — std::size_t seed = 0;
7589 Вызывает VULKAN_HPP_HASH_COMBINE( seed, importFenceFdInfoKHR.sType )
7590 Вызывает VULKAN_HPP_HASH_COMBINE( seed, importFenceFdInfoKHR.pNext )
7591 Вызывает VULKAN_HPP_HASH_COMBINE( seed, importFenceFdInfoKHR.fence )
7592 Вызывает VULKAN_HPP_HASH_COMBINE( seed, importFenceFdInfoKHR.flags )
7593 Вызывает VULKAN_HPP_HASH_COMBINE( seed, importFenceFdInfoKHR.handleType )
7594 Вызывает VULKAN_HPP_HASH_COMBINE( seed, importFenceFdInfoKHR.fd )
7595 Возвращает seed
```

<a id="sym-1950060"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 7603 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::ImportFenceWin32HandleInfoKHR const & importFenceWin32HandleInfoKHR) const
```

AST · строки 7603–7614

```
7605 Объявляет — std::size_t seed = 0;
7606 Вызывает VULKAN_HPP_HASH_COMBINE( seed, importFenceWin32HandleInfoKHR.sType )
7607 Вызывает VULKAN_HPP_HASH_COMBINE( seed, importFenceWin32HandleInfoKHR.pNext )
7608 Вызывает VULKAN_HPP_HASH_COMBINE( seed, importFenceWin32HandleInfoKHR.fence )
7609 Вызывает VULKAN_HPP_HASH_COMBINE( seed, importFenceWin32HandleInfoKHR.flags )
7610 Вызывает VULKAN_HPP_HASH_COMBINE( seed, importFenceWin32HandleInfoKHR.handleType )
7611 Вызывает VULKAN_HPP_HASH_COMBINE( seed, importFenceWin32HandleInfoKHR.handle )
7612 Вызывает VULKAN_HPP_HASH_COMBINE( seed, importFenceWin32HandleInfoKHR.name )
7613 Возвращает seed
```

<a id="sym-1950061"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 7622 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::ImportMemoryBufferCollectionFUCHSIA const & importMemoryBufferCollectionFUCHSIA) const
```

AST · строки 7622–7630

```
7624 Объявляет — std::size_t seed = 0;
7625 Вызывает VULKAN_HPP_HASH_COMBINE( seed, importMemoryBufferCollectionFUCHSIA.sType )
7626 Вызывает VULKAN_HPP_HASH_COMBINE( seed, importMemoryBufferCollectionFUCHSIA.pNext )
7627 Вызывает VULKAN_HPP_HASH_COMBINE( seed, importMemoryBufferCollectionFUCHSIA.collection )
7628 Вызывает VULKAN_HPP_HASH_COMBINE( seed, importMemoryBufferCollectionFUCHSIA.index )
7629 Возвращает seed
```

<a id="sym-1950062"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 7637 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::ImportMemoryFdInfoKHR const & importMemoryFdInfoKHR) const
```

AST · строки 7637–7645

```
7639 Объявляет — std::size_t seed = 0;
7640 Вызывает VULKAN_HPP_HASH_COMBINE( seed, importMemoryFdInfoKHR.sType )
7641 Вызывает VULKAN_HPP_HASH_COMBINE( seed, importMemoryFdInfoKHR.pNext )
7642 Вызывает VULKAN_HPP_HASH_COMBINE( seed, importMemoryFdInfoKHR.handleType )
7643 Вызывает VULKAN_HPP_HASH_COMBINE( seed, importMemoryFdInfoKHR.fd )
7644 Возвращает seed
```

<a id="sym-1950063"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 7651 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::ImportMemoryHostPointerInfoEXT const & importMemoryHostPointerInfoEXT) const
```

AST · строки 7651–7659

```
7653 Объявляет — std::size_t seed = 0;
7654 Вызывает VULKAN_HPP_HASH_COMBINE( seed, importMemoryHostPointerInfoEXT.sType )
7655 Вызывает VULKAN_HPP_HASH_COMBINE( seed, importMemoryHostPointerInfoEXT.pNext )
7656 Вызывает VULKAN_HPP_HASH_COMBINE( seed, importMemoryHostPointerInfoEXT.handleType )
7657 Вызывает VULKAN_HPP_HASH_COMBINE( seed, importMemoryHostPointerInfoEXT.pHostPointer )
7658 Возвращает seed
```

<a id="sym-1950064"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 7666 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::ImportMemoryMetalHandleInfoEXT const & importMemoryMetalHandleInfoEXT) const
```

AST · строки 7666–7674

```
7668 Объявляет — std::size_t seed = 0;
7669 Вызывает VULKAN_HPP_HASH_COMBINE( seed, importMemoryMetalHandleInfoEXT.sType )
7670 Вызывает VULKAN_HPP_HASH_COMBINE( seed, importMemoryMetalHandleInfoEXT.pNext )
7671 Вызывает VULKAN_HPP_HASH_COMBINE( seed, importMemoryMetalHandleInfoEXT.handleType )
7672 Вызывает VULKAN_HPP_HASH_COMBINE( seed, importMemoryMetalHandleInfoEXT.handle )
7673 Возвращает seed
```

<a id="sym-1950065"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 7682 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::ImportMemoryWin32HandleInfoKHR const & importMemoryWin32HandleInfoKHR) const
```

AST · строки 7682–7691

```
7684 Объявляет — std::size_t seed = 0;
7685 Вызывает VULKAN_HPP_HASH_COMBINE( seed, importMemoryWin32HandleInfoKHR.sType )
7686 Вызывает VULKAN_HPP_HASH_COMBINE( seed, importMemoryWin32HandleInfoKHR.pNext )
7687 Вызывает VULKAN_HPP_HASH_COMBINE( seed, importMemoryWin32HandleInfoKHR.handleType )
7688 Вызывает VULKAN_HPP_HASH_COMBINE( seed, importMemoryWin32HandleInfoKHR.handle )
7689 Вызывает VULKAN_HPP_HASH_COMBINE( seed, importMemoryWin32HandleInfoKHR.name )
7690 Возвращает seed
```

<a id="sym-1950066"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 7699 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::ImportMemoryWin32HandleInfoNV const & importMemoryWin32HandleInfoNV) const
```

AST · строки 7699–7707

```
7701 Объявляет — std::size_t seed = 0;
7702 Вызывает VULKAN_HPP_HASH_COMBINE( seed, importMemoryWin32HandleInfoNV.sType )
7703 Вызывает VULKAN_HPP_HASH_COMBINE( seed, importMemoryWin32HandleInfoNV.pNext )
7704 Вызывает VULKAN_HPP_HASH_COMBINE( seed, importMemoryWin32HandleInfoNV.handleType )
7705 Вызывает VULKAN_HPP_HASH_COMBINE( seed, importMemoryWin32HandleInfoNV.handle )
7706 Возвращает seed
```

<a id="sym-1950067"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 7715 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::ImportMemoryZirconHandleInfoFUCHSIA const & importMemoryZirconHandleInfoFUCHSIA) const
```

AST · строки 7715–7723

```
7717 Объявляет — std::size_t seed = 0;
7718 Вызывает VULKAN_HPP_HASH_COMBINE( seed, importMemoryZirconHandleInfoFUCHSIA.sType )
7719 Вызывает VULKAN_HPP_HASH_COMBINE( seed, importMemoryZirconHandleInfoFUCHSIA.pNext )
7720 Вызывает VULKAN_HPP_HASH_COMBINE( seed, importMemoryZirconHandleInfoFUCHSIA.handleType )
7721 Вызывает VULKAN_HPP_HASH_COMBINE( seed, importMemoryZirconHandleInfoFUCHSIA.handle )
7722 Возвращает seed
```

<a id="sym-1950068"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 7731 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::ImportMetalBufferInfoEXT const & importMetalBufferInfoEXT) const
```

AST · строки 7731–7738

```
7733 Объявляет — std::size_t seed = 0;
7734 Вызывает VULKAN_HPP_HASH_COMBINE( seed, importMetalBufferInfoEXT.sType )
7735 Вызывает VULKAN_HPP_HASH_COMBINE( seed, importMetalBufferInfoEXT.pNext )
7736 Вызывает VULKAN_HPP_HASH_COMBINE( seed, importMetalBufferInfoEXT.mtlBuffer )
7737 Возвращает seed
```

<a id="sym-1950069"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 7746 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::ImportMetalIOSurfaceInfoEXT const & importMetalIOSurfaceInfoEXT) const
```

AST · строки 7746–7753

```
7748 Объявляет — std::size_t seed = 0;
7749 Вызывает VULKAN_HPP_HASH_COMBINE( seed, importMetalIOSurfaceInfoEXT.sType )
7750 Вызывает VULKAN_HPP_HASH_COMBINE( seed, importMetalIOSurfaceInfoEXT.pNext )
7751 Вызывает VULKAN_HPP_HASH_COMBINE( seed, importMetalIOSurfaceInfoEXT.ioSurface )
7752 Возвращает seed
```

<a id="sym-1950070"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 7761 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::ImportMetalSharedEventInfoEXT const & importMetalSharedEventInfoEXT) const
```

AST · строки 7761–7768

```
7763 Объявляет — std::size_t seed = 0;
7764 Вызывает VULKAN_HPP_HASH_COMBINE( seed, importMetalSharedEventInfoEXT.sType )
7765 Вызывает VULKAN_HPP_HASH_COMBINE( seed, importMetalSharedEventInfoEXT.pNext )
7766 Вызывает VULKAN_HPP_HASH_COMBINE( seed, importMetalSharedEventInfoEXT.mtlSharedEvent )
7767 Возвращает seed
```

<a id="sym-1950071"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 7776 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::ImportMetalTextureInfoEXT const & importMetalTextureInfoEXT) const
```

AST · строки 7776–7784

```
7778 Объявляет — std::size_t seed = 0;
7779 Вызывает VULKAN_HPP_HASH_COMBINE( seed, importMetalTextureInfoEXT.sType )
7780 Вызывает VULKAN_HPP_HASH_COMBINE( seed, importMetalTextureInfoEXT.pNext )
7781 Вызывает VULKAN_HPP_HASH_COMBINE( seed, importMetalTextureInfoEXT.plane )
7782 Вызывает VULKAN_HPP_HASH_COMBINE( seed, importMetalTextureInfoEXT.mtlTexture )
7783 Возвращает seed
```

<a id="sym-1950072"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 7792 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::ImportNativeBufferInfoOHOS const & importNativeBufferInfoOHOS) const
```

AST · строки 7792–7799

```
7794 Объявляет — std::size_t seed = 0;
7795 Вызывает VULKAN_HPP_HASH_COMBINE( seed, importNativeBufferInfoOHOS.sType )
7796 Вызывает VULKAN_HPP_HASH_COMBINE( seed, importNativeBufferInfoOHOS.pNext )
7797 Вызывает VULKAN_HPP_HASH_COMBINE( seed, importNativeBufferInfoOHOS.buffer )
7798 Возвращает seed
```

<a id="sym-1950073"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 7807 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::ImportScreenBufferInfoQNX const & importScreenBufferInfoQNX) const
```

AST · строки 7807–7814

```
7809 Объявляет — std::size_t seed = 0;
7810 Вызывает VULKAN_HPP_HASH_COMBINE( seed, importScreenBufferInfoQNX.sType )
7811 Вызывает VULKAN_HPP_HASH_COMBINE( seed, importScreenBufferInfoQNX.pNext )
7812 Вызывает VULKAN_HPP_HASH_COMBINE( seed, importScreenBufferInfoQNX.buffer )
7813 Возвращает seed
```

<a id="sym-1950074"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 7821 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::ImportSemaphoreFdInfoKHR const & importSemaphoreFdInfoKHR) const
```

AST · строки 7821–7831

```
7823 Объявляет — std::size_t seed = 0;
7824 Вызывает VULKAN_HPP_HASH_COMBINE( seed, importSemaphoreFdInfoKHR.sType )
7825 Вызывает VULKAN_HPP_HASH_COMBINE( seed, importSemaphoreFdInfoKHR.pNext )
7826 Вызывает VULKAN_HPP_HASH_COMBINE( seed, importSemaphoreFdInfoKHR.semaphore )
7827 Вызывает VULKAN_HPP_HASH_COMBINE( seed, importSemaphoreFdInfoKHR.flags )
7828 Вызывает VULKAN_HPP_HASH_COMBINE( seed, importSemaphoreFdInfoKHR.handleType )
7829 Вызывает VULKAN_HPP_HASH_COMBINE( seed, importSemaphoreFdInfoKHR.fd )
7830 Возвращает seed
```

<a id="sym-1950075"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 7838 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::ImportSemaphoreWin32HandleInfoKHR const & importSemaphoreWin32HandleInfoKHR) const
```

AST · строки 7838–7849

```
7840 Объявляет — std::size_t seed = 0;
7841 Вызывает VULKAN_HPP_HASH_COMBINE( seed, importSemaphoreWin32HandleInfoKHR.sType )
7842 Вызывает VULKAN_HPP_HASH_COMBINE( seed, importSemaphoreWin32HandleInfoKHR.pNext )
7843 Вызывает VULKAN_HPP_HASH_COMBINE( seed, importSemaphoreWin32HandleInfoKHR.semaphore )
7844 Вызывает VULKAN_HPP_HASH_COMBINE( seed, importSemaphoreWin32HandleInfoKHR.flags )
7845 Вызывает VULKAN_HPP_HASH_COMBINE( seed, importSemaphoreWin32HandleInfoKHR.handleType )
7846 Вызывает VULKAN_HPP_HASH_COMBINE( seed, importSemaphoreWin32HandleInfoKHR.handle )
7847 Вызывает VULKAN_HPP_HASH_COMBINE( seed, importSemaphoreWin32HandleInfoKHR.name )
7848 Возвращает seed
```

<a id="sym-1950076"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 7858 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::ImportSemaphoreZirconHandleInfoFUCHSIA const & importSemaphoreZirconHandleInfoFUCHSIA) const
```

AST · строки 7858–7868

```
7860 Объявляет — std::size_t seed = 0;
7861 Вызывает VULKAN_HPP_HASH_COMBINE( seed, importSemaphoreZirconHandleInfoFUCHSIA.sType )
7862 Вызывает VULKAN_HPP_HASH_COMBINE( seed, importSemaphoreZirconHandleInfoFUCHSIA.pNext )
7863 Вызывает VULKAN_HPP_HASH_COMBINE( seed, importSemaphoreZirconHandleInfoFUCHSIA.semaphore )
7864 Вызывает VULKAN_HPP_HASH_COMBINE( seed, importSemaphoreZirconHandleInfoFUCHSIA.flags )
7865 Вызывает VULKAN_HPP_HASH_COMBINE( seed, importSemaphoreZirconHandleInfoFUCHSIA.handleType )
7866 Вызывает VULKAN_HPP_HASH_COMBINE( seed, importSemaphoreZirconHandleInfoFUCHSIA.zirconHandle )
7867 Возвращает seed
```

<a id="sym-1950077"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 7875 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::IndirectCommandsExecutionSetTokenEXT const & indirectCommandsExecutionSetTokenEXT) const
```

AST · строки 7875–7881

```
7877 Объявляет — std::size_t seed = 0;
7878 Вызывает VULKAN_HPP_HASH_COMBINE( seed, indirectCommandsExecutionSetTokenEXT.type )
7879 Вызывает VULKAN_HPP_HASH_COMBINE( seed, indirectCommandsExecutionSetTokenEXT.shaderStages )
7880 Возвращает seed
```

<a id="sym-1950078"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 7887 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::IndirectCommandsIndexBufferTokenEXT const & indirectCommandsIndexBufferTokenEXT) const
```

AST · строки 7887–7892

```
7889 Объявляет — std::size_t seed = 0;
7890 Вызывает VULKAN_HPP_HASH_COMBINE( seed, indirectCommandsIndexBufferTokenEXT.mode )
7891 Возвращает seed
```

<a id="sym-1950079"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 7898 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PushConstantRange const & pushConstantRange) const
```

AST · строки 7898–7905

```
7900 Объявляет — std::size_t seed = 0;
7901 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pushConstantRange.stageFlags )
7902 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pushConstantRange.offset )
7903 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pushConstantRange.size )
7904 Возвращает seed
```

<a id="sym-1950080"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 7911 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::IndirectCommandsPushConstantTokenEXT const & indirectCommandsPushConstantTokenEXT) const
```

AST · строки 7911–7916

```
7913 Объявляет — std::size_t seed = 0;
7914 Вызывает VULKAN_HPP_HASH_COMBINE( seed, indirectCommandsPushConstantTokenEXT.updateRange )
7915 Возвращает seed
```

<a id="sym-1950081"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 7922 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::IndirectCommandsVertexBufferTokenEXT const & indirectCommandsVertexBufferTokenEXT) const
```

AST · строки 7922–7927

```
7924 Объявляет — std::size_t seed = 0;
7925 Вызывает VULKAN_HPP_HASH_COMBINE( seed, indirectCommandsVertexBufferTokenEXT.vertexBindingUnit )
7926 Возвращает seed
```

<a id="sym-1950082"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 7933 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoEXT const & indirectCommandsLayoutCreateInfoEXT) const
```

AST · строки 7933–7945

```
7935 Объявляет — std::size_t seed = 0;
7936 Вызывает VULKAN_HPP_HASH_COMBINE( seed, indirectCommandsLayoutCreateInfoEXT.sType )
7937 Вызывает VULKAN_HPP_HASH_COMBINE( seed, indirectCommandsLayoutCreateInfoEXT.pNext )
7938 Вызывает VULKAN_HPP_HASH_COMBINE( seed, indirectCommandsLayoutCreateInfoEXT.flags )
7939 Вызывает VULKAN_HPP_HASH_COMBINE( seed, indirectCommandsLayoutCreateInfoEXT.shaderStages )
7940 Вызывает VULKAN_HPP_HASH_COMBINE( seed, indirectCommandsLayoutCreateInfoEXT.indirectStride )
7941 Вызывает VULKAN_HPP_HASH_COMBINE( seed, indirectCommandsLayoutCreateInfoEXT.pipelineLayout )
7942 Вызывает VULKAN_HPP_HASH_COMBINE( seed, indirectCommandsLayoutCreateInfoEXT.tokenCount )
7943 Вызывает VULKAN_HPP_HASH_COMBINE( seed, indirectCommandsLayoutCreateInfoEXT.pTokens )
7944 Возвращает seed
```

<a id="sym-1950083"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 7951 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutTokenNV const & indirectCommandsLayoutTokenNV) const
```

AST · строки 7951–7970

```
7953 Объявляет — std::size_t seed = 0;
7954 Вызывает VULKAN_HPP_HASH_COMBINE( seed, indirectCommandsLayoutTokenNV.sType )
7955 Вызывает VULKAN_HPP_HASH_COMBINE( seed, indirectCommandsLayoutTokenNV.pNext )
7956 Вызывает VULKAN_HPP_HASH_COMBINE( seed, indirectCommandsLayoutTokenNV.tokenType )
7957 Вызывает VULKAN_HPP_HASH_COMBINE( seed, indirectCommandsLayoutTokenNV.stream )
7958 Вызывает VULKAN_HPP_HASH_COMBINE( seed, indirectCommandsLayoutTokenNV.offset )
7959 Вызывает VULKAN_HPP_HASH_COMBINE( seed, indirectCommandsLayoutTokenNV.vertexBindingUnit )
7960 Вызывает VULKAN_HPP_HASH_COMBINE( seed, indirectCommandsLayoutTokenNV.vertexDynamicStride )
7961 Вызывает VULKAN_HPP_HASH_COMBINE( seed, indirectCommandsLayoutTokenNV.pushconstantPipelineLayout )
7962 Вызывает VULKAN_HPP_HASH_COMBINE( seed, indirectCommandsLayoutTokenNV.pushconstantShaderStageFlags )
7963 Вызывает VULKAN_HPP_HASH_COMBINE( seed, indirectCommandsLayoutTokenNV.pushconstantOffset )
7964 Вызывает VULKAN_HPP_HASH_COMBINE( seed, indirectCommandsLayoutTokenNV.pushconstantSize )
7965 Вызывает VULKAN_HPP_HASH_COMBINE( seed, indirectCommandsLayoutTokenNV.indirectStateFlags )
7966 Вызывает VULKAN_HPP_HASH_COMBINE( seed, indirectCommandsLayoutTokenNV.indexTypeCount )
7967 Вызывает VULKAN_HPP_HASH_COMBINE( seed, indirectCommandsLayoutTokenNV.pIndexTypes )
7968 Вызывает VULKAN_HPP_HASH_COMBINE( seed, indirectCommandsLayoutTokenNV.pIndexTypeValues )
7969 Возвращает seed
```

<a id="sym-1950084"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 7976 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutCreateInfoNV const & indirectCommandsLayoutCreateInfoNV) const
```

AST · строки 7976–7988

```
7978 Объявляет — std::size_t seed = 0;
7979 Вызывает VULKAN_HPP_HASH_COMBINE( seed, indirectCommandsLayoutCreateInfoNV.sType )
7980 Вызывает VULKAN_HPP_HASH_COMBINE( seed, indirectCommandsLayoutCreateInfoNV.pNext )
7981 Вызывает VULKAN_HPP_HASH_COMBINE( seed, indirectCommandsLayoutCreateInfoNV.flags )
7982 Вызывает VULKAN_HPP_HASH_COMBINE( seed, indirectCommandsLayoutCreateInfoNV.pipelineBindPoint )
7983 Вызывает VULKAN_HPP_HASH_COMBINE( seed, indirectCommandsLayoutCreateInfoNV.tokenCount )
7984 Вызывает VULKAN_HPP_HASH_COMBINE( seed, indirectCommandsLayoutCreateInfoNV.pTokens )
7985 Вызывает VULKAN_HPP_HASH_COMBINE( seed, indirectCommandsLayoutCreateInfoNV.streamCount )
7986 Вызывает VULKAN_HPP_HASH_COMBINE( seed, indirectCommandsLayoutCreateInfoNV.pStreamStrides )
7987 Возвращает seed
```

<a id="sym-1950085"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 7995 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::IndirectCommandsLayoutPushDataTokenNV const & indirectCommandsLayoutPushDataTokenNV) const
```

AST · строки 7995–8003

```
7997 Объявляет — std::size_t seed = 0;
7998 Вызывает VULKAN_HPP_HASH_COMBINE( seed, indirectCommandsLayoutPushDataTokenNV.sType )
7999 Вызывает VULKAN_HPP_HASH_COMBINE( seed, indirectCommandsLayoutPushDataTokenNV.pNext )
8000 Вызывает VULKAN_HPP_HASH_COMBINE( seed, indirectCommandsLayoutPushDataTokenNV.pushDataOffset )
8001 Вызывает VULKAN_HPP_HASH_COMBINE( seed, indirectCommandsLayoutPushDataTokenNV.pushDataSize )
8002 Возвращает seed
```

<a id="sym-1950086"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 8009 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::IndirectExecutionSetPipelineInfoEXT const & indirectExecutionSetPipelineInfoEXT) const
```

AST · строки 8009–8017

```
8011 Объявляет — std::size_t seed = 0;
8012 Вызывает VULKAN_HPP_HASH_COMBINE( seed, indirectExecutionSetPipelineInfoEXT.sType )
8013 Вызывает VULKAN_HPP_HASH_COMBINE( seed, indirectExecutionSetPipelineInfoEXT.pNext )
8014 Вызывает VULKAN_HPP_HASH_COMBINE( seed, indirectExecutionSetPipelineInfoEXT.initialPipeline )
8015 Вызывает VULKAN_HPP_HASH_COMBINE( seed, indirectExecutionSetPipelineInfoEXT.maxPipelineCount )
8016 Возвращает seed
```

<a id="sym-1950087"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 8024 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::IndirectExecutionSetShaderLayoutInfoEXT const & indirectExecutionSetShaderLayoutInfoEXT) const
```

AST · строки 8024–8032

```
8026 Объявляет — std::size_t seed = 0;
8027 Вызывает VULKAN_HPP_HASH_COMBINE( seed, indirectExecutionSetShaderLayoutInfoEXT.sType )
8028 Вызывает VULKAN_HPP_HASH_COMBINE( seed, indirectExecutionSetShaderLayoutInfoEXT.pNext )
8029 Вызывает VULKAN_HPP_HASH_COMBINE( seed, indirectExecutionSetShaderLayoutInfoEXT.setLayoutCount )
8030 Вызывает VULKAN_HPP_HASH_COMBINE( seed, indirectExecutionSetShaderLayoutInfoEXT.pSetLayouts )
8031 Возвращает seed
```

<a id="sym-1950088"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 8038 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::IndirectExecutionSetShaderInfoEXT const & indirectExecutionSetShaderInfoEXT) const
```

AST · строки 8038–8050

```
8040 Объявляет — std::size_t seed = 0;
8041 Вызывает VULKAN_HPP_HASH_COMBINE( seed, indirectExecutionSetShaderInfoEXT.sType )
8042 Вызывает VULKAN_HPP_HASH_COMBINE( seed, indirectExecutionSetShaderInfoEXT.pNext )
8043 Вызывает VULKAN_HPP_HASH_COMBINE( seed, indirectExecutionSetShaderInfoEXT.shaderCount )
8044 Вызывает VULKAN_HPP_HASH_COMBINE( seed, indirectExecutionSetShaderInfoEXT.pInitialShaders )
8045 Вызывает VULKAN_HPP_HASH_COMBINE( seed, indirectExecutionSetShaderInfoEXT.pSetLayoutInfos )
8046 Вызывает VULKAN_HPP_HASH_COMBINE( seed, indirectExecutionSetShaderInfoEXT.maxShaderCount )
8047 Вызывает VULKAN_HPP_HASH_COMBINE( seed, indirectExecutionSetShaderInfoEXT.pushConstantRangeCount )
8048 Вызывает VULKAN_HPP_HASH_COMBINE( seed, indirectExecutionSetShaderInfoEXT.pPushConstantRanges )
8049 Возвращает seed
```

<a id="sym-1950089"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 8056 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::InitializePerformanceApiInfoINTEL const & initializePerformanceApiInfoINTEL) const
```

AST · строки 8056–8063

```
8058 Объявляет — std::size_t seed = 0;
8059 Вызывает VULKAN_HPP_HASH_COMBINE( seed, initializePerformanceApiInfoINTEL.sType )
8060 Вызывает VULKAN_HPP_HASH_COMBINE( seed, initializePerformanceApiInfoINTEL.pNext )
8061 Вызывает VULKAN_HPP_HASH_COMBINE( seed, initializePerformanceApiInfoINTEL.pUserData )
8062 Возвращает seed
```

<a id="sym-1950090"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 8069 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::InputAttachmentAspectReference const & inputAttachmentAspectReference) const
```

AST · строки 8069–8076

```
8071 Объявляет — std::size_t seed = 0;
8072 Вызывает VULKAN_HPP_HASH_COMBINE( seed, inputAttachmentAspectReference.subpass )
8073 Вызывает VULKAN_HPP_HASH_COMBINE( seed, inputAttachmentAspectReference.inputAttachmentIndex )
8074 Вызывает VULKAN_HPP_HASH_COMBINE( seed, inputAttachmentAspectReference.aspectMask )
8075 Возвращает seed
```

<a id="sym-1950091"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 8082 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::InstanceCreateInfo const & instanceCreateInfo) const
```

AST · строки 8082–8106

```
8084 Объявляет — std::size_t seed = 0;
8085 Вызывает VULKAN_HPP_HASH_COMBINE( seed, instanceCreateInfo.sType )
8086 Вызывает VULKAN_HPP_HASH_COMBINE( seed, instanceCreateInfo.pNext )
8087 Вызывает VULKAN_HPP_HASH_COMBINE( seed, instanceCreateInfo.flags )
8088 Вызывает VULKAN_HPP_HASH_COMBINE( seed, instanceCreateInfo.pApplicationInfo )
8089 Вызывает VULKAN_HPP_HASH_COMBINE( seed, instanceCreateInfo.enabledLayerCount )
8090 Цикл — for ( size_t i = 0; i < instanceCreateInfo.enabledLayerCount; ++i )
8092   Цикл — for ( const char * p = instanceCreateInfo.ppEnabledLayerNames[i]; *p != '\0'; ++p )
8094     Вызывает VULKAN_HPP_HASH_COMBINE( seed, *p )
8097 Вызывает VULKAN_HPP_HASH_COMBINE( seed, instanceCreateInfo.enabledExtensionCount )
8098 Цикл — for ( size_t i = 0; i < instanceCreateInfo.enabledExtensionCount; ++i )
8100   Цикл — for ( const char * p = instanceCreateInfo.ppEnabledExtensionNames[i]; *p != '\0'; ++p )
8102     Вызывает VULKAN_HPP_HASH_COMBINE( seed, *p )
8105 Возвращает seed
```

<a id="sym-1950092"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 8112 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::LatencySleepInfoNV const & latencySleepInfoNV) const
```

AST · строки 8112–8120

```
8114 Объявляет — std::size_t seed = 0;
8115 Вызывает VULKAN_HPP_HASH_COMBINE( seed, latencySleepInfoNV.sType )
8116 Вызывает VULKAN_HPP_HASH_COMBINE( seed, latencySleepInfoNV.pNext )
8117 Вызывает VULKAN_HPP_HASH_COMBINE( seed, latencySleepInfoNV.signalSemaphore )
8118 Вызывает VULKAN_HPP_HASH_COMBINE( seed, latencySleepInfoNV.value )
8119 Возвращает seed
```

<a id="sym-1950093"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 8126 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::LatencySleepModeInfoNV const & latencySleepModeInfoNV) const
```

AST · строки 8126–8135

```
8128 Объявляет — std::size_t seed = 0;
8129 Вызывает VULKAN_HPP_HASH_COMBINE( seed, latencySleepModeInfoNV.sType )
8130 Вызывает VULKAN_HPP_HASH_COMBINE( seed, latencySleepModeInfoNV.pNext )
8131 Вызывает VULKAN_HPP_HASH_COMBINE( seed, latencySleepModeInfoNV.lowLatencyMode )
8132 Вызывает VULKAN_HPP_HASH_COMBINE( seed, latencySleepModeInfoNV.lowLatencyBoost )
8133 Вызывает VULKAN_HPP_HASH_COMBINE( seed, latencySleepModeInfoNV.minimumIntervalUs )
8134 Возвращает seed
```

<a id="sym-1950094"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 8141 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::LatencySubmissionPresentIdNV const & latencySubmissionPresentIdNV) const
```

AST · строки 8141–8148

```
8143 Объявляет — std::size_t seed = 0;
8144 Вызывает VULKAN_HPP_HASH_COMBINE( seed, latencySubmissionPresentIdNV.sType )
8145 Вызывает VULKAN_HPP_HASH_COMBINE( seed, latencySubmissionPresentIdNV.pNext )
8146 Вызывает VULKAN_HPP_HASH_COMBINE( seed, latencySubmissionPresentIdNV.presentID )
8147 Возвращает seed
```

<a id="sym-1950095"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 8154 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::LatencySurfaceCapabilitiesNV const & latencySurfaceCapabilitiesNV) const
```

AST · строки 8154–8162

```
8156 Объявляет — std::size_t seed = 0;
8157 Вызывает VULKAN_HPP_HASH_COMBINE( seed, latencySurfaceCapabilitiesNV.sType )
8158 Вызывает VULKAN_HPP_HASH_COMBINE( seed, latencySurfaceCapabilitiesNV.pNext )
8159 Вызывает VULKAN_HPP_HASH_COMBINE( seed, latencySurfaceCapabilitiesNV.presentModeCount )
8160 Вызывает VULKAN_HPP_HASH_COMBINE( seed, latencySurfaceCapabilitiesNV.pPresentModes )
8161 Возвращает seed
```

<a id="sym-1950096"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 8168 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::LayerProperties const & layerProperties) const
```

AST · строки 8168–8182

```
8170 Объявляет — std::size_t seed = 0;
8171 Цикл — for ( size_t i = 0; i < VK_MAX_EXTENSION_NAME_SIZE; ++i )
8173   Вызывает VULKAN_HPP_HASH_COMBINE( seed, layerProperties.layerName[i] )
8175 Вызывает VULKAN_HPP_HASH_COMBINE( seed, layerProperties.specVersion )
8176 Вызывает VULKAN_HPP_HASH_COMBINE( seed, layerProperties.implementationVersion )
8177 Цикл — for ( size_t i = 0; i < VK_MAX_DESCRIPTION_SIZE; ++i )
8179   Вызывает VULKAN_HPP_HASH_COMBINE( seed, layerProperties.description[i] )
8181 Возвращает seed
```

<a id="sym-1950097"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 8188 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::LayerSettingEXT const & layerSettingEXT) const
```

AST · строки 8188–8203

```
8190 Объявляет — std::size_t seed = 0;
8191 Цикл — for ( const char * p = layerSettingEXT.pLayerName; *p != '\0'; ++p )
8193   Вызывает VULKAN_HPP_HASH_COMBINE( seed, *p )
8195 Цикл — for ( const char * p = layerSettingEXT.pSettingName; *p != '\0'; ++p )
8197   Вызывает VULKAN_HPP_HASH_COMBINE( seed, *p )
8199 Вызывает VULKAN_HPP_HASH_COMBINE( seed, layerSettingEXT.type )
8200 Вызывает VULKAN_HPP_HASH_COMBINE( seed, layerSettingEXT.valueCount )
8201 Вызывает VULKAN_HPP_HASH_COMBINE( seed, layerSettingEXT.pValues )
8202 Возвращает seed
```

<a id="sym-1950098"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 8209 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::LayerSettingsCreateInfoEXT const & layerSettingsCreateInfoEXT) const
```

AST · строки 8209–8217

```
8211 Объявляет — std::size_t seed = 0;
8212 Вызывает VULKAN_HPP_HASH_COMBINE( seed, layerSettingsCreateInfoEXT.sType )
8213 Вызывает VULKAN_HPP_HASH_COMBINE( seed, layerSettingsCreateInfoEXT.pNext )
8214 Вызывает VULKAN_HPP_HASH_COMBINE( seed, layerSettingsCreateInfoEXT.settingCount )
8215 Вызывает VULKAN_HPP_HASH_COMBINE( seed, layerSettingsCreateInfoEXT.pSettings )
8216 Возвращает seed
```

<a id="sym-1950099"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 8224 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::MacOSSurfaceCreateInfoMVK const & macOSSurfaceCreateInfoMVK) const
```

AST · строки 8224–8232

```
8226 Объявляет — std::size_t seed = 0;
8227 Вызывает VULKAN_HPP_HASH_COMBINE( seed, macOSSurfaceCreateInfoMVK.sType )
8228 Вызывает VULKAN_HPP_HASH_COMBINE( seed, macOSSurfaceCreateInfoMVK.pNext )
8229 Вызывает VULKAN_HPP_HASH_COMBINE( seed, macOSSurfaceCreateInfoMVK.flags )
8230 Вызывает VULKAN_HPP_HASH_COMBINE( seed, macOSSurfaceCreateInfoMVK.pView )
8231 Возвращает seed
```

<a id="sym-1950100"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 8239 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::MappedMemoryRange const & mappedMemoryRange) const
```

AST · строки 8239–8248

```
8241 Объявляет — std::size_t seed = 0;
8242 Вызывает VULKAN_HPP_HASH_COMBINE( seed, mappedMemoryRange.sType )
8243 Вызывает VULKAN_HPP_HASH_COMBINE( seed, mappedMemoryRange.pNext )
8244 Вызывает VULKAN_HPP_HASH_COMBINE( seed, mappedMemoryRange.memory )
8245 Вызывает VULKAN_HPP_HASH_COMBINE( seed, mappedMemoryRange.offset )
8246 Вызывает VULKAN_HPP_HASH_COMBINE( seed, mappedMemoryRange.size )
8247 Возвращает seed
```

<a id="sym-1950101"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 8254 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::MemoryAllocateFlagsInfo const & memoryAllocateFlagsInfo) const
```

AST · строки 8254–8262

```
8256 Объявляет — std::size_t seed = 0;
8257 Вызывает VULKAN_HPP_HASH_COMBINE( seed, memoryAllocateFlagsInfo.sType )
8258 Вызывает VULKAN_HPP_HASH_COMBINE( seed, memoryAllocateFlagsInfo.pNext )
8259 Вызывает VULKAN_HPP_HASH_COMBINE( seed, memoryAllocateFlagsInfo.flags )
8260 Вызывает VULKAN_HPP_HASH_COMBINE( seed, memoryAllocateFlagsInfo.deviceMask )
8261 Возвращает seed
```

<a id="sym-1950102"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 8268 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::MemoryAllocateInfo const & memoryAllocateInfo) const
```

AST · строки 8268–8276

```
8270 Объявляет — std::size_t seed = 0;
8271 Вызывает VULKAN_HPP_HASH_COMBINE( seed, memoryAllocateInfo.sType )
8272 Вызывает VULKAN_HPP_HASH_COMBINE( seed, memoryAllocateInfo.pNext )
8273 Вызывает VULKAN_HPP_HASH_COMBINE( seed, memoryAllocateInfo.allocationSize )
8274 Вызывает VULKAN_HPP_HASH_COMBINE( seed, memoryAllocateInfo.memoryTypeIndex )
8275 Возвращает seed
```

<a id="sym-1950103"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 8282 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::MemoryBarrier const & memoryBarrier) const
```

AST · строки 8282–8290

```
8284 Объявляет — std::size_t seed = 0;
8285 Вызывает VULKAN_HPP_HASH_COMBINE( seed, memoryBarrier.sType )
8286 Вызывает VULKAN_HPP_HASH_COMBINE( seed, memoryBarrier.pNext )
8287 Вызывает VULKAN_HPP_HASH_COMBINE( seed, memoryBarrier.srcAccessMask )
8288 Вызывает VULKAN_HPP_HASH_COMBINE( seed, memoryBarrier.dstAccessMask )
8289 Возвращает seed
```

<a id="sym-1950104"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 8296 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::MemoryBarrierAccessFlags3KHR const & memoryBarrierAccessFlags3KHR) const
```

AST · строки 8296–8304

```
8298 Объявляет — std::size_t seed = 0;
8299 Вызывает VULKAN_HPP_HASH_COMBINE( seed, memoryBarrierAccessFlags3KHR.sType )
8300 Вызывает VULKAN_HPP_HASH_COMBINE( seed, memoryBarrierAccessFlags3KHR.pNext )
8301 Вызывает VULKAN_HPP_HASH_COMBINE( seed, memoryBarrierAccessFlags3KHR.srcAccessMask3 )
8302 Вызывает VULKAN_HPP_HASH_COMBINE( seed, memoryBarrierAccessFlags3KHR.dstAccessMask3 )
8303 Возвращает seed
```

<a id="sym-1950105"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 8310 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::MemoryDedicatedAllocateInfo const & memoryDedicatedAllocateInfo) const
```

AST · строки 8310–8318

```
8312 Объявляет — std::size_t seed = 0;
8313 Вызывает VULKAN_HPP_HASH_COMBINE( seed, memoryDedicatedAllocateInfo.sType )
8314 Вызывает VULKAN_HPP_HASH_COMBINE( seed, memoryDedicatedAllocateInfo.pNext )
8315 Вызывает VULKAN_HPP_HASH_COMBINE( seed, memoryDedicatedAllocateInfo.image )
8316 Вызывает VULKAN_HPP_HASH_COMBINE( seed, memoryDedicatedAllocateInfo.buffer )
8317 Возвращает seed
```

<a id="sym-1950106"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 8324 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::MemoryDedicatedAllocateInfoTensorARM const & memoryDedicatedAllocateInfoTensorARM) const
```

AST · строки 8324–8331

```
8326 Объявляет — std::size_t seed = 0;
8327 Вызывает VULKAN_HPP_HASH_COMBINE( seed, memoryDedicatedAllocateInfoTensorARM.sType )
8328 Вызывает VULKAN_HPP_HASH_COMBINE( seed, memoryDedicatedAllocateInfoTensorARM.pNext )
8329 Вызывает VULKAN_HPP_HASH_COMBINE( seed, memoryDedicatedAllocateInfoTensorARM.tensor )
8330 Возвращает seed
```

<a id="sym-1950107"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 8337 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::MemoryDedicatedRequirements const & memoryDedicatedRequirements) const
```

AST · строки 8337–8345

```
8339 Объявляет — std::size_t seed = 0;
8340 Вызывает VULKAN_HPP_HASH_COMBINE( seed, memoryDedicatedRequirements.sType )
8341 Вызывает VULKAN_HPP_HASH_COMBINE( seed, memoryDedicatedRequirements.pNext )
8342 Вызывает VULKAN_HPP_HASH_COMBINE( seed, memoryDedicatedRequirements.prefersDedicatedAllocation )
8343 Вызывает VULKAN_HPP_HASH_COMBINE( seed, memoryDedicatedRequirements.requiresDedicatedAllocation )
8344 Возвращает seed
```

<a id="sym-1950108"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 8351 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::MemoryFdPropertiesKHR const & memoryFdPropertiesKHR) const
```

AST · строки 8351–8358

```
8353 Объявляет — std::size_t seed = 0;
8354 Вызывает VULKAN_HPP_HASH_COMBINE( seed, memoryFdPropertiesKHR.sType )
8355 Вызывает VULKAN_HPP_HASH_COMBINE( seed, memoryFdPropertiesKHR.pNext )
8356 Вызывает VULKAN_HPP_HASH_COMBINE( seed, memoryFdPropertiesKHR.memoryTypeBits )
8357 Возвращает seed
```

<a id="sym-1950109"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 8366 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::MemoryGetAndroidHardwareBufferInfoANDROID const & memoryGetAndroidHardwareBufferInfoANDROID) const
```

AST · строки 8366–8373

```
8368 Объявляет — std::size_t seed = 0;
8369 Вызывает VULKAN_HPP_HASH_COMBINE( seed, memoryGetAndroidHardwareBufferInfoANDROID.sType )
8370 Вызывает VULKAN_HPP_HASH_COMBINE( seed, memoryGetAndroidHardwareBufferInfoANDROID.pNext )
8371 Вызывает VULKAN_HPP_HASH_COMBINE( seed, memoryGetAndroidHardwareBufferInfoANDROID.memory )
8372 Возвращает seed
```

<a id="sym-1950110"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 8380 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::MemoryGetFdInfoKHR const & memoryGetFdInfoKHR) const
```

AST · строки 8380–8388

```
8382 Объявляет — std::size_t seed = 0;
8383 Вызывает VULKAN_HPP_HASH_COMBINE( seed, memoryGetFdInfoKHR.sType )
8384 Вызывает VULKAN_HPP_HASH_COMBINE( seed, memoryGetFdInfoKHR.pNext )
8385 Вызывает VULKAN_HPP_HASH_COMBINE( seed, memoryGetFdInfoKHR.memory )
8386 Вызывает VULKAN_HPP_HASH_COMBINE( seed, memoryGetFdInfoKHR.handleType )
8387 Возвращает seed
```

<a id="sym-1950111"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 8395 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::MemoryGetMetalHandleInfoEXT const & memoryGetMetalHandleInfoEXT) const
```

AST · строки 8395–8403

```
8397 Объявляет — std::size_t seed = 0;
8398 Вызывает VULKAN_HPP_HASH_COMBINE( seed, memoryGetMetalHandleInfoEXT.sType )
8399 Вызывает VULKAN_HPP_HASH_COMBINE( seed, memoryGetMetalHandleInfoEXT.pNext )
8400 Вызывает VULKAN_HPP_HASH_COMBINE( seed, memoryGetMetalHandleInfoEXT.memory )
8401 Вызывает VULKAN_HPP_HASH_COMBINE( seed, memoryGetMetalHandleInfoEXT.handleType )
8402 Возвращает seed
```

<a id="sym-1950112"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 8411 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::MemoryGetNativeBufferInfoOHOS const & memoryGetNativeBufferInfoOHOS) const
```

AST · строки 8411–8418

```
8413 Объявляет — std::size_t seed = 0;
8414 Вызывает VULKAN_HPP_HASH_COMBINE( seed, memoryGetNativeBufferInfoOHOS.sType )
8415 Вызывает VULKAN_HPP_HASH_COMBINE( seed, memoryGetNativeBufferInfoOHOS.pNext )
8416 Вызывает VULKAN_HPP_HASH_COMBINE( seed, memoryGetNativeBufferInfoOHOS.memory )
8417 Возвращает seed
```

<a id="sym-1950113"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 8425 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::MemoryGetRemoteAddressInfoNV const & memoryGetRemoteAddressInfoNV) const
```

AST · строки 8425–8433

```
8427 Объявляет — std::size_t seed = 0;
8428 Вызывает VULKAN_HPP_HASH_COMBINE( seed, memoryGetRemoteAddressInfoNV.sType )
8429 Вызывает VULKAN_HPP_HASH_COMBINE( seed, memoryGetRemoteAddressInfoNV.pNext )
8430 Вызывает VULKAN_HPP_HASH_COMBINE( seed, memoryGetRemoteAddressInfoNV.memory )
8431 Вызывает VULKAN_HPP_HASH_COMBINE( seed, memoryGetRemoteAddressInfoNV.handleType )
8432 Возвращает seed
```

<a id="sym-1950114"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 8440 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::MemoryGetWin32HandleInfoKHR const & memoryGetWin32HandleInfoKHR) const
```

AST · строки 8440–8448

```
8442 Объявляет — std::size_t seed = 0;
8443 Вызывает VULKAN_HPP_HASH_COMBINE( seed, memoryGetWin32HandleInfoKHR.sType )
8444 Вызывает VULKAN_HPP_HASH_COMBINE( seed, memoryGetWin32HandleInfoKHR.pNext )
8445 Вызывает VULKAN_HPP_HASH_COMBINE( seed, memoryGetWin32HandleInfoKHR.memory )
8446 Вызывает VULKAN_HPP_HASH_COMBINE( seed, memoryGetWin32HandleInfoKHR.handleType )
8447 Возвращает seed
```

<a id="sym-1950115"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 8456 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::MemoryGetZirconHandleInfoFUCHSIA const & memoryGetZirconHandleInfoFUCHSIA) const
```

AST · строки 8456–8464

```
8458 Объявляет — std::size_t seed = 0;
8459 Вызывает VULKAN_HPP_HASH_COMBINE( seed, memoryGetZirconHandleInfoFUCHSIA.sType )
8460 Вызывает VULKAN_HPP_HASH_COMBINE( seed, memoryGetZirconHandleInfoFUCHSIA.pNext )
8461 Вызывает VULKAN_HPP_HASH_COMBINE( seed, memoryGetZirconHandleInfoFUCHSIA.memory )
8462 Вызывает VULKAN_HPP_HASH_COMBINE( seed, memoryGetZirconHandleInfoFUCHSIA.handleType )
8463 Возвращает seed
```

<a id="sym-1950116"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 8471 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::MemoryHeap const & memoryHeap) const
```

AST · строки 8471–8477

```
8473 Объявляет — std::size_t seed = 0;
8474 Вызывает VULKAN_HPP_HASH_COMBINE( seed, memoryHeap.size )
8475 Вызывает VULKAN_HPP_HASH_COMBINE( seed, memoryHeap.flags )
8476 Возвращает seed
```

<a id="sym-1950117"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 8483 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::MemoryHostPointerPropertiesEXT const & memoryHostPointerPropertiesEXT) const
```

AST · строки 8483–8490

```
8485 Объявляет — std::size_t seed = 0;
8486 Вызывает VULKAN_HPP_HASH_COMBINE( seed, memoryHostPointerPropertiesEXT.sType )
8487 Вызывает VULKAN_HPP_HASH_COMBINE( seed, memoryHostPointerPropertiesEXT.pNext )
8488 Вызывает VULKAN_HPP_HASH_COMBINE( seed, memoryHostPointerPropertiesEXT.memoryTypeBits )
8489 Возвращает seed
```

<a id="sym-1950118"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 8496 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::MemoryMapInfo const & memoryMapInfo) const
```

AST · строки 8496–8506

```
8498 Объявляет — std::size_t seed = 0;
8499 Вызывает VULKAN_HPP_HASH_COMBINE( seed, memoryMapInfo.sType )
8500 Вызывает VULKAN_HPP_HASH_COMBINE( seed, memoryMapInfo.pNext )
8501 Вызывает VULKAN_HPP_HASH_COMBINE( seed, memoryMapInfo.flags )
8502 Вызывает VULKAN_HPP_HASH_COMBINE( seed, memoryMapInfo.memory )
8503 Вызывает VULKAN_HPP_HASH_COMBINE( seed, memoryMapInfo.offset )
8504 Вызывает VULKAN_HPP_HASH_COMBINE( seed, memoryMapInfo.size )
8505 Возвращает seed
```

<a id="sym-1950119"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 8512 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::MemoryMapPlacedInfoEXT const & memoryMapPlacedInfoEXT) const
```

AST · строки 8512–8519

```
8514 Объявляет — std::size_t seed = 0;
8515 Вызывает VULKAN_HPP_HASH_COMBINE( seed, memoryMapPlacedInfoEXT.sType )
8516 Вызывает VULKAN_HPP_HASH_COMBINE( seed, memoryMapPlacedInfoEXT.pNext )
8517 Вызывает VULKAN_HPP_HASH_COMBINE( seed, memoryMapPlacedInfoEXT.pPlacedAddress )
8518 Возвращает seed
```

<a id="sym-1950120"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 8526 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::MemoryMetalHandlePropertiesEXT const & memoryMetalHandlePropertiesEXT) const
```

AST · строки 8526–8533

```
8528 Объявляет — std::size_t seed = 0;
8529 Вызывает VULKAN_HPP_HASH_COMBINE( seed, memoryMetalHandlePropertiesEXT.sType )
8530 Вызывает VULKAN_HPP_HASH_COMBINE( seed, memoryMetalHandlePropertiesEXT.pNext )
8531 Вызывает VULKAN_HPP_HASH_COMBINE( seed, memoryMetalHandlePropertiesEXT.memoryTypeBits )
8532 Возвращает seed
```

<a id="sym-1950121"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 8541 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::MemoryOpaqueCaptureAddressAllocateInfo const & memoryOpaqueCaptureAddressAllocateInfo) const
```

AST · строки 8541–8548

```
8543 Объявляет — std::size_t seed = 0;
8544 Вызывает VULKAN_HPP_HASH_COMBINE( seed, memoryOpaqueCaptureAddressAllocateInfo.sType )
8545 Вызывает VULKAN_HPP_HASH_COMBINE( seed, memoryOpaqueCaptureAddressAllocateInfo.pNext )
8546 Вызывает VULKAN_HPP_HASH_COMBINE( seed, memoryOpaqueCaptureAddressAllocateInfo.opaqueCaptureAddress )
8547 Возвращает seed
```

<a id="sym-1950122"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 8554 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::MemoryPriorityAllocateInfoEXT const & memoryPriorityAllocateInfoEXT) const
```

AST · строки 8554–8561

```
8556 Объявляет — std::size_t seed = 0;
8557 Вызывает VULKAN_HPP_HASH_COMBINE( seed, memoryPriorityAllocateInfoEXT.sType )
8558 Вызывает VULKAN_HPP_HASH_COMBINE( seed, memoryPriorityAllocateInfoEXT.pNext )
8559 Вызывает VULKAN_HPP_HASH_COMBINE( seed, memoryPriorityAllocateInfoEXT.priority )
8560 Возвращает seed
```

<a id="sym-1950123"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 8567 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::MemoryRequirements const & memoryRequirements) const
```

AST · строки 8567–8574

```
8569 Объявляет — std::size_t seed = 0;
8570 Вызывает VULKAN_HPP_HASH_COMBINE( seed, memoryRequirements.size )
8571 Вызывает VULKAN_HPP_HASH_COMBINE( seed, memoryRequirements.alignment )
8572 Вызывает VULKAN_HPP_HASH_COMBINE( seed, memoryRequirements.memoryTypeBits )
8573 Возвращает seed
```

<a id="sym-1950124"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 8580 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::MemoryRequirements2 const & memoryRequirements2) const
```

AST · строки 8580–8587

```
8582 Объявляет — std::size_t seed = 0;
8583 Вызывает VULKAN_HPP_HASH_COMBINE( seed, memoryRequirements2.sType )
8584 Вызывает VULKAN_HPP_HASH_COMBINE( seed, memoryRequirements2.pNext )
8585 Вызывает VULKAN_HPP_HASH_COMBINE( seed, memoryRequirements2.memoryRequirements )
8586 Возвращает seed
```

<a id="sym-1950125"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 8593 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::MemoryType const & memoryType) const
```

AST · строки 8593–8599

```
8595 Объявляет — std::size_t seed = 0;
8596 Вызывает VULKAN_HPP_HASH_COMBINE( seed, memoryType.propertyFlags )
8597 Вызывает VULKAN_HPP_HASH_COMBINE( seed, memoryType.heapIndex )
8598 Возвращает seed
```

<a id="sym-1950126"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 8605 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::MemoryUnmapInfo const & memoryUnmapInfo) const
```

AST · строки 8605–8613

```
8607 Объявляет — std::size_t seed = 0;
8608 Вызывает VULKAN_HPP_HASH_COMBINE( seed, memoryUnmapInfo.sType )
8609 Вызывает VULKAN_HPP_HASH_COMBINE( seed, memoryUnmapInfo.pNext )
8610 Вызывает VULKAN_HPP_HASH_COMBINE( seed, memoryUnmapInfo.flags )
8611 Вызывает VULKAN_HPP_HASH_COMBINE( seed, memoryUnmapInfo.memory )
8612 Возвращает seed
```

<a id="sym-1950127"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 8620 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::MemoryWin32HandlePropertiesKHR const & memoryWin32HandlePropertiesKHR) const
```

AST · строки 8620–8627

```
8622 Объявляет — std::size_t seed = 0;
8623 Вызывает VULKAN_HPP_HASH_COMBINE( seed, memoryWin32HandlePropertiesKHR.sType )
8624 Вызывает VULKAN_HPP_HASH_COMBINE( seed, memoryWin32HandlePropertiesKHR.pNext )
8625 Вызывает VULKAN_HPP_HASH_COMBINE( seed, memoryWin32HandlePropertiesKHR.memoryTypeBits )
8626 Возвращает seed
```

<a id="sym-1950128"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 8635 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::MemoryZirconHandlePropertiesFUCHSIA const & memoryZirconHandlePropertiesFUCHSIA) const
```

AST · строки 8635–8642

```
8637 Объявляет — std::size_t seed = 0;
8638 Вызывает VULKAN_HPP_HASH_COMBINE( seed, memoryZirconHandlePropertiesFUCHSIA.sType )
8639 Вызывает VULKAN_HPP_HASH_COMBINE( seed, memoryZirconHandlePropertiesFUCHSIA.pNext )
8640 Вызывает VULKAN_HPP_HASH_COMBINE( seed, memoryZirconHandlePropertiesFUCHSIA.memoryTypeBits )
8641 Возвращает seed
```

<a id="sym-1950129"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 8650 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::MetalSurfaceCreateInfoEXT const & metalSurfaceCreateInfoEXT) const
```

AST · строки 8650–8658

```
8652 Объявляет — std::size_t seed = 0;
8653 Вызывает VULKAN_HPP_HASH_COMBINE( seed, metalSurfaceCreateInfoEXT.sType )
8654 Вызывает VULKAN_HPP_HASH_COMBINE( seed, metalSurfaceCreateInfoEXT.pNext )
8655 Вызывает VULKAN_HPP_HASH_COMBINE( seed, metalSurfaceCreateInfoEXT.flags )
8656 Вызывает VULKAN_HPP_HASH_COMBINE( seed, metalSurfaceCreateInfoEXT.pLayer )
8657 Возвращает seed
```

<a id="sym-1950130"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 8665 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::MicromapBuildSizesInfoEXT const & micromapBuildSizesInfoEXT) const
```

AST · строки 8665–8674

```
8667 Объявляет — std::size_t seed = 0;
8668 Вызывает VULKAN_HPP_HASH_COMBINE( seed, micromapBuildSizesInfoEXT.sType )
8669 Вызывает VULKAN_HPP_HASH_COMBINE( seed, micromapBuildSizesInfoEXT.pNext )
8670 Вызывает VULKAN_HPP_HASH_COMBINE( seed, micromapBuildSizesInfoEXT.micromapSize )
8671 Вызывает VULKAN_HPP_HASH_COMBINE( seed, micromapBuildSizesInfoEXT.buildScratchSize )
8672 Вызывает VULKAN_HPP_HASH_COMBINE( seed, micromapBuildSizesInfoEXT.discardable )
8673 Возвращает seed
```

<a id="sym-1950131"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 8680 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::MicromapCreateInfoEXT const & micromapCreateInfoEXT) const
```

AST · строки 8680–8692

```
8682 Объявляет — std::size_t seed = 0;
8683 Вызывает VULKAN_HPP_HASH_COMBINE( seed, micromapCreateInfoEXT.sType )
8684 Вызывает VULKAN_HPP_HASH_COMBINE( seed, micromapCreateInfoEXT.pNext )
8685 Вызывает VULKAN_HPP_HASH_COMBINE( seed, micromapCreateInfoEXT.createFlags )
8686 Вызывает VULKAN_HPP_HASH_COMBINE( seed, micromapCreateInfoEXT.buffer )
8687 Вызывает VULKAN_HPP_HASH_COMBINE( seed, micromapCreateInfoEXT.offset )
8688 Вызывает VULKAN_HPP_HASH_COMBINE( seed, micromapCreateInfoEXT.size )
8689 Вызывает VULKAN_HPP_HASH_COMBINE( seed, micromapCreateInfoEXT.type )
8690 Вызывает VULKAN_HPP_HASH_COMBINE( seed, micromapCreateInfoEXT.deviceAddress )
8691 Возвращает seed
```

<a id="sym-1950132"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 8698 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::MicromapTriangleEXT const & micromapTriangleEXT) const
```

AST · строки 8698–8705

```
8700 Объявляет — std::size_t seed = 0;
8701 Вызывает VULKAN_HPP_HASH_COMBINE( seed, micromapTriangleEXT.dataOffset )
8702 Вызывает VULKAN_HPP_HASH_COMBINE( seed, micromapTriangleEXT.subdivisionLevel )
8703 Вызывает VULKAN_HPP_HASH_COMBINE( seed, micromapTriangleEXT.format )
8704 Возвращает seed
```

<a id="sym-1950133"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 8711 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::MicromapVersionInfoEXT const & micromapVersionInfoEXT) const
```

AST · строки 8711–8718

```
8713 Объявляет — std::size_t seed = 0;
8714 Вызывает VULKAN_HPP_HASH_COMBINE( seed, micromapVersionInfoEXT.sType )
8715 Вызывает VULKAN_HPP_HASH_COMBINE( seed, micromapVersionInfoEXT.pNext )
8716 Вызывает VULKAN_HPP_HASH_COMBINE( seed, micromapVersionInfoEXT.pVersionData )
8717 Возвращает seed
```

<a id="sym-1950134"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 8724 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::MultiDrawIndexedInfoEXT const & multiDrawIndexedInfoEXT) const
```

AST · строки 8724–8731

```
8726 Объявляет — std::size_t seed = 0;
8727 Вызывает VULKAN_HPP_HASH_COMBINE( seed, multiDrawIndexedInfoEXT.firstIndex )
8728 Вызывает VULKAN_HPP_HASH_COMBINE( seed, multiDrawIndexedInfoEXT.indexCount )
8729 Вызывает VULKAN_HPP_HASH_COMBINE( seed, multiDrawIndexedInfoEXT.vertexOffset )
8730 Возвращает seed
```

<a id="sym-1950135"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 8737 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::MultiDrawInfoEXT const & multiDrawInfoEXT) const
```

AST · строки 8737–8743

```
8739 Объявляет — std::size_t seed = 0;
8740 Вызывает VULKAN_HPP_HASH_COMBINE( seed, multiDrawInfoEXT.firstVertex )
8741 Вызывает VULKAN_HPP_HASH_COMBINE( seed, multiDrawInfoEXT.vertexCount )
8742 Возвращает seed
```

<a id="sym-1950136"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 8749 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::MultisamplePropertiesEXT const & multisamplePropertiesEXT) const
```

AST · строки 8749–8756

```
8751 Объявляет — std::size_t seed = 0;
8752 Вызывает VULKAN_HPP_HASH_COMBINE( seed, multisamplePropertiesEXT.sType )
8753 Вызывает VULKAN_HPP_HASH_COMBINE( seed, multisamplePropertiesEXT.pNext )
8754 Вызывает VULKAN_HPP_HASH_COMBINE( seed, multisamplePropertiesEXT.maxSampleLocationGridSize )
8755 Возвращает seed
```

<a id="sym-1950137"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 8763 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::MultisampledRenderToSingleSampledInfoEXT const & multisampledRenderToSingleSampledInfoEXT) const
```

AST · строки 8763–8771

```
8765 Объявляет — std::size_t seed = 0;
8766 Вызывает VULKAN_HPP_HASH_COMBINE( seed, multisampledRenderToSingleSampledInfoEXT.sType )
8767 Вызывает VULKAN_HPP_HASH_COMBINE( seed, multisampledRenderToSingleSampledInfoEXT.pNext )
8768 Вызывает VULKAN_HPP_HASH_COMBINE( seed, multisampledRenderToSingleSampledInfoEXT.multisampledRenderToSingleSampledEnable )
8769 Вызывает VULKAN_HPP_HASH_COMBINE( seed, multisampledRenderToSingleSampledInfoEXT.rasterizationSamples )
8770 Возвращает seed
```

<a id="sym-1950138"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 8777 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::MultiviewPerViewAttributesInfoNVX const & multiviewPerViewAttributesInfoNVX) const
```

AST · строки 8777–8785

```
8779 Объявляет — std::size_t seed = 0;
8780 Вызывает VULKAN_HPP_HASH_COMBINE( seed, multiviewPerViewAttributesInfoNVX.sType )
8781 Вызывает VULKAN_HPP_HASH_COMBINE( seed, multiviewPerViewAttributesInfoNVX.pNext )
8782 Вызывает VULKAN_HPP_HASH_COMBINE( seed, multiviewPerViewAttributesInfoNVX.perViewAttributes )
8783 Вызывает VULKAN_HPP_HASH_COMBINE( seed, multiviewPerViewAttributesInfoNVX.perViewAttributesPositionXOnly )
8784 Возвращает seed
```

<a id="sym-1950139"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 8792 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::MultiviewPerViewRenderAreasRenderPassBeginInfoQCOM const & multiviewPerViewRenderAreasRenderPassBeginInfoQCOM) const
```

AST · строки 8792–8801

```
8795 Объявляет — std::size_t seed = 0;
8796 Вызывает VULKAN_HPP_HASH_COMBINE( seed, multiviewPerViewRenderAreasRenderPassBeginInfoQCOM.sType )
8797 Вызывает VULKAN_HPP_HASH_COMBINE( seed, multiviewPerViewRenderAreasRenderPassBeginInfoQCOM.pNext )
8798 Вызывает VULKAN_HPP_HASH_COMBINE( seed, multiviewPerViewRenderAreasRenderPassBeginInfoQCOM.perViewRenderAreaCount )
8799 Вызывает VULKAN_HPP_HASH_COMBINE( seed, multiviewPerViewRenderAreasRenderPassBeginInfoQCOM.pPerViewRenderAreas )
8800 Возвращает seed
```

<a id="sym-1950140"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 8807 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::MutableDescriptorTypeListEXT const & mutableDescriptorTypeListEXT) const
```

AST · строки 8807–8813

```
8809 Объявляет — std::size_t seed = 0;
8810 Вызывает VULKAN_HPP_HASH_COMBINE( seed, mutableDescriptorTypeListEXT.descriptorTypeCount )
8811 Вызывает VULKAN_HPP_HASH_COMBINE( seed, mutableDescriptorTypeListEXT.pDescriptorTypes )
8812 Возвращает seed
```

<a id="sym-1950141"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 8819 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::MutableDescriptorTypeCreateInfoEXT const & mutableDescriptorTypeCreateInfoEXT) const
```

AST · строки 8819–8827

```
8821 Объявляет — std::size_t seed = 0;
8822 Вызывает VULKAN_HPP_HASH_COMBINE( seed, mutableDescriptorTypeCreateInfoEXT.sType )
8823 Вызывает VULKAN_HPP_HASH_COMBINE( seed, mutableDescriptorTypeCreateInfoEXT.pNext )
8824 Вызывает VULKAN_HPP_HASH_COMBINE( seed, mutableDescriptorTypeCreateInfoEXT.mutableDescriptorTypeListCount )
8825 Вызывает VULKAN_HPP_HASH_COMBINE( seed, mutableDescriptorTypeCreateInfoEXT.pMutableDescriptorTypeLists )
8826 Возвращает seed
```

<a id="sym-1950142"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 8834 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::NativeBufferFormatPropertiesOHOS const & nativeBufferFormatPropertiesOHOS) const
```

AST · строки 8834–8848

```
8836 Объявляет — std::size_t seed = 0;
8837 Вызывает VULKAN_HPP_HASH_COMBINE( seed, nativeBufferFormatPropertiesOHOS.sType )
8838 Вызывает VULKAN_HPP_HASH_COMBINE( seed, nativeBufferFormatPropertiesOHOS.pNext )
8839 Вызывает VULKAN_HPP_HASH_COMBINE( seed, nativeBufferFormatPropertiesOHOS.format )
8840 Вызывает VULKAN_HPP_HASH_COMBINE( seed, nativeBufferFormatPropertiesOHOS.externalFormat )
8841 Вызывает VULKAN_HPP_HASH_COMBINE( seed, nativeBufferFormatPropertiesOHOS.formatFeatures )
8842 Вызывает VULKAN_HPP_HASH_COMBINE( seed, nativeBufferFormatPropertiesOHOS.samplerYcbcrConversionComponents )
8843 Вызывает VULKAN_HPP_HASH_COMBINE( seed, nativeBufferFormatPropertiesOHOS.suggestedYcbcrModel )
8844 Вызывает VULKAN_HPP_HASH_COMBINE( seed, nativeBufferFormatPropertiesOHOS.suggestedYcbcrRange )
8845 Вызывает VULKAN_HPP_HASH_COMBINE( seed, nativeBufferFormatPropertiesOHOS.suggestedXChromaOffset )
8846 Вызывает VULKAN_HPP_HASH_COMBINE( seed, nativeBufferFormatPropertiesOHOS.suggestedYChromaOffset )
8847 Возвращает seed
```

<a id="sym-1950143"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 8856 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::NativeBufferPropertiesOHOS const & nativeBufferPropertiesOHOS) const
```

AST · строки 8856–8864

```
8858 Объявляет — std::size_t seed = 0;
8859 Вызывает VULKAN_HPP_HASH_COMBINE( seed, nativeBufferPropertiesOHOS.sType )
8860 Вызывает VULKAN_HPP_HASH_COMBINE( seed, nativeBufferPropertiesOHOS.pNext )
8861 Вызывает VULKAN_HPP_HASH_COMBINE( seed, nativeBufferPropertiesOHOS.allocationSize )
8862 Вызывает VULKAN_HPP_HASH_COMBINE( seed, nativeBufferPropertiesOHOS.memoryTypeBits )
8863 Возвращает seed
```

<a id="sym-1950144"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 8872 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::NativeBufferUsageOHOS const & nativeBufferUsageOHOS) const
```

AST · строки 8872–8879

```
8874 Объявляет — std::size_t seed = 0;
8875 Вызывает VULKAN_HPP_HASH_COMBINE( seed, nativeBufferUsageOHOS.sType )
8876 Вызывает VULKAN_HPP_HASH_COMBINE( seed, nativeBufferUsageOHOS.pNext )
8877 Вызывает VULKAN_HPP_HASH_COMBINE( seed, nativeBufferUsageOHOS.OHOSNativeBufferUsage )
8878 Возвращает seed
```

<a id="sym-1950145"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 8886 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::OpaqueCaptureDataCreateInfoEXT const & opaqueCaptureDataCreateInfoEXT) const
```

AST · строки 8886–8893

```
8888 Объявляет — std::size_t seed = 0;
8889 Вызывает VULKAN_HPP_HASH_COMBINE( seed, opaqueCaptureDataCreateInfoEXT.sType )
8890 Вызывает VULKAN_HPP_HASH_COMBINE( seed, opaqueCaptureDataCreateInfoEXT.pNext )
8891 Вызывает VULKAN_HPP_HASH_COMBINE( seed, opaqueCaptureDataCreateInfoEXT.pData )
8892 Возвращает seed
```

<a id="sym-1950146"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 8900 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::OpaqueCaptureDescriptorDataCreateInfoEXT const & opaqueCaptureDescriptorDataCreateInfoEXT) const
```

AST · строки 8900–8907

```
8902 Объявляет — std::size_t seed = 0;
8903 Вызывает VULKAN_HPP_HASH_COMBINE( seed, opaqueCaptureDescriptorDataCreateInfoEXT.sType )
8904 Вызывает VULKAN_HPP_HASH_COMBINE( seed, opaqueCaptureDescriptorDataCreateInfoEXT.pNext )
8905 Вызывает VULKAN_HPP_HASH_COMBINE( seed, opaqueCaptureDescriptorDataCreateInfoEXT.opaqueCaptureDescriptorData )
8906 Возвращает seed
```

<a id="sym-1950147"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 8913 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::OpticalFlowExecuteInfoNV const & opticalFlowExecuteInfoNV) const
```

AST · строки 8913–8922

```
8915 Объявляет — std::size_t seed = 0;
8916 Вызывает VULKAN_HPP_HASH_COMBINE( seed, opticalFlowExecuteInfoNV.sType )
8917 Вызывает VULKAN_HPP_HASH_COMBINE( seed, opticalFlowExecuteInfoNV.pNext )
8918 Вызывает VULKAN_HPP_HASH_COMBINE( seed, opticalFlowExecuteInfoNV.flags )
8919 Вызывает VULKAN_HPP_HASH_COMBINE( seed, opticalFlowExecuteInfoNV.regionCount )
8920 Вызывает VULKAN_HPP_HASH_COMBINE( seed, opticalFlowExecuteInfoNV.pRegions )
8921 Возвращает seed
```

<a id="sym-1950148"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 8928 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::OpticalFlowImageFormatInfoNV const & opticalFlowImageFormatInfoNV) const
```

AST · строки 8928–8935

```
8930 Объявляет — std::size_t seed = 0;
8931 Вызывает VULKAN_HPP_HASH_COMBINE( seed, opticalFlowImageFormatInfoNV.sType )
8932 Вызывает VULKAN_HPP_HASH_COMBINE( seed, opticalFlowImageFormatInfoNV.pNext )
8933 Вызывает VULKAN_HPP_HASH_COMBINE( seed, opticalFlowImageFormatInfoNV.usage )
8934 Возвращает seed
```

<a id="sym-1950149"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 8941 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::OpticalFlowImageFormatPropertiesNV const & opticalFlowImageFormatPropertiesNV) const
```

AST · строки 8941–8948

```
8943 Объявляет — std::size_t seed = 0;
8944 Вызывает VULKAN_HPP_HASH_COMBINE( seed, opticalFlowImageFormatPropertiesNV.sType )
8945 Вызывает VULKAN_HPP_HASH_COMBINE( seed, opticalFlowImageFormatPropertiesNV.pNext )
8946 Вызывает VULKAN_HPP_HASH_COMBINE( seed, opticalFlowImageFormatPropertiesNV.format )
8947 Возвращает seed
```

<a id="sym-1950150"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 8954 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::OpticalFlowSessionCreateInfoNV const & opticalFlowSessionCreateInfoNV) const
```

AST · строки 8954–8969

```
8956 Объявляет — std::size_t seed = 0;
8957 Вызывает VULKAN_HPP_HASH_COMBINE( seed, opticalFlowSessionCreateInfoNV.sType )
8958 Вызывает VULKAN_HPP_HASH_COMBINE( seed, opticalFlowSessionCreateInfoNV.pNext )
8959 Вызывает VULKAN_HPP_HASH_COMBINE( seed, opticalFlowSessionCreateInfoNV.width )
8960 Вызывает VULKAN_HPP_HASH_COMBINE( seed, opticalFlowSessionCreateInfoNV.height )
8961 Вызывает VULKAN_HPP_HASH_COMBINE( seed, opticalFlowSessionCreateInfoNV.imageFormat )
8962 Вызывает VULKAN_HPP_HASH_COMBINE( seed, opticalFlowSessionCreateInfoNV.flowVectorFormat )
8963 Вызывает VULKAN_HPP_HASH_COMBINE( seed, opticalFlowSessionCreateInfoNV.costFormat )
8964 Вызывает VULKAN_HPP_HASH_COMBINE( seed, opticalFlowSessionCreateInfoNV.outputGridSize )
8965 Вызывает VULKAN_HPP_HASH_COMBINE( seed, opticalFlowSessionCreateInfoNV.hintGridSize )
8966 Вызывает VULKAN_HPP_HASH_COMBINE( seed, opticalFlowSessionCreateInfoNV.performanceLevel )
8967 Вызывает VULKAN_HPP_HASH_COMBINE( seed, opticalFlowSessionCreateInfoNV.flags )
8968 Возвращает seed
```

<a id="sym-1950151"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 8976 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::OpticalFlowSessionCreatePrivateDataInfoNV const & opticalFlowSessionCreatePrivateDataInfoNV) const
```

AST · строки 8976–8985

```
8978 Объявляет — std::size_t seed = 0;
8979 Вызывает VULKAN_HPP_HASH_COMBINE( seed, opticalFlowSessionCreatePrivateDataInfoNV.sType )
8980 Вызывает VULKAN_HPP_HASH_COMBINE( seed, opticalFlowSessionCreatePrivateDataInfoNV.pNext )
8981 Вызывает VULKAN_HPP_HASH_COMBINE( seed, opticalFlowSessionCreatePrivateDataInfoNV.id )
8982 Вызывает VULKAN_HPP_HASH_COMBINE( seed, opticalFlowSessionCreatePrivateDataInfoNV.size )
8983 Вызывает VULKAN_HPP_HASH_COMBINE( seed, opticalFlowSessionCreatePrivateDataInfoNV.pPrivateData )
8984 Возвращает seed
```

<a id="sym-1950152"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 8991 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::OutOfBandQueueTypeInfoNV const & outOfBandQueueTypeInfoNV) const
```

AST · строки 8991–8998

```
8993 Объявляет — std::size_t seed = 0;
8994 Вызывает VULKAN_HPP_HASH_COMBINE( seed, outOfBandQueueTypeInfoNV.sType )
8995 Вызывает VULKAN_HPP_HASH_COMBINE( seed, outOfBandQueueTypeInfoNV.pNext )
8996 Вызывает VULKAN_HPP_HASH_COMBINE( seed, outOfBandQueueTypeInfoNV.queueType )
8997 Возвращает seed
```

<a id="sym-1950153"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 9005 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureFlagsNV const & partitionedAccelerationStructureFlagsNV) const
```

AST · строки 9005–9012

```
9007 Объявляет — std::size_t seed = 0;
9008 Вызывает VULKAN_HPP_HASH_COMBINE( seed, partitionedAccelerationStructureFlagsNV.sType )
9009 Вызывает VULKAN_HPP_HASH_COMBINE( seed, partitionedAccelerationStructureFlagsNV.pNext )
9010 Вызывает VULKAN_HPP_HASH_COMBINE( seed, partitionedAccelerationStructureFlagsNV.enablePartitionTranslation )
9011 Возвращает seed
```

<a id="sym-1950154"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 9018 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureUpdateInstanceDataNV const & partitionedAccelerationStructureUpdateInstanceDataNV) const
```

AST · строки 9018–9026

```
9021 Объявляет — std::size_t seed = 0;
9022 Вызывает VULKAN_HPP_HASH_COMBINE( seed, partitionedAccelerationStructureUpdateInstanceDataNV.instanceIndex )
9023 Вызывает VULKAN_HPP_HASH_COMBINE( seed, partitionedAccelerationStructureUpdateInstanceDataNV.instanceContributionToHitGroupIndex )
9024 Вызывает VULKAN_HPP_HASH_COMBINE( seed, partitionedAccelerationStructureUpdateInstanceDataNV.accelerationStructure )
9025 Возвращает seed
```

<a id="sym-1950155"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 9033 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureWriteInstanceDataNV const & partitionedAccelerationStructureWriteInstanceDataNV) const
```

AST · строки 9033–9050

```
9036 Объявляет — std::size_t seed = 0;
9037 Вызывает VULKAN_HPP_HASH_COMBINE( seed, partitionedAccelerationStructureWriteInstanceDataNV.transform )
9038 Цикл — for ( size_t i = 0; i < 6; ++i )
9040   Вызывает VULKAN_HPP_HASH_COMBINE( seed, partitionedAccelerationStructureWriteInstanceDataNV.explicitAABB[i] )
9042 Вызывает VULKAN_HPP_HASH_COMBINE( seed, partitionedAccelerationStructureWriteInstanceDataNV.instanceID )
9043 Вызывает VULKAN_HPP_HASH_COMBINE( seed, partitionedAccelerationStructureWriteInstanceDataNV.instanceMask )
9044 Вызывает VULKAN_HPP_HASH_COMBINE( seed, partitionedAccelerationStructureWriteInstanceDataNV.instanceContributionToHitGroupIndex )
9045 Вызывает VULKAN_HPP_HASH_COMBINE( seed, partitionedAccelerationStructureWriteInstanceDataNV.instanceFlags )
9046 Вызывает VULKAN_HPP_HASH_COMBINE( seed, partitionedAccelerationStructureWriteInstanceDataNV.instanceIndex )
9047 Вызывает VULKAN_HPP_HASH_COMBINE( seed, partitionedAccelerationStructureWriteInstanceDataNV.partitionIndex )
9048 Вызывает VULKAN_HPP_HASH_COMBINE( seed, partitionedAccelerationStructureWriteInstanceDataNV.accelerationStructure )
9049 Возвращает seed
```

<a id="sym-1950156"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 9056 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PartitionedAccelerationStructureWritePartitionTranslationDataNV const & partitionedAccelerationStructureWritePartitionTranslationDataNV) const
```

AST · строки 9056–9066

```
9059 Объявляет — std::size_t seed = 0;
9060 Вызывает VULKAN_HPP_HASH_COMBINE( seed, partitionedAccelerationStructureWritePartitionTranslationDataNV.partitionIndex )
9061 Цикл — for ( size_t i = 0; i < 3; ++i )
9063   Вызывает VULKAN_HPP_HASH_COMBINE( seed, partitionedAccelerationStructureWritePartitionTranslationDataNV.partitionTranslation[i] )
9065 Возвращает seed
```

<a id="sym-1950157"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 9072 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PresentStageTimeEXT const & presentStageTimeEXT) const
```

AST · строки 9072–9078

```
9074 Объявляет — std::size_t seed = 0;
9075 Вызывает VULKAN_HPP_HASH_COMBINE( seed, presentStageTimeEXT.stage )
9076 Вызывает VULKAN_HPP_HASH_COMBINE( seed, presentStageTimeEXT.time )
9077 Возвращает seed
```

<a id="sym-1950158"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 9084 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PastPresentationTimingEXT const & pastPresentationTimingEXT) const
```

AST · строки 9084–9097

```
9086 Объявляет — std::size_t seed = 0;
9087 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pastPresentationTimingEXT.sType )
9088 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pastPresentationTimingEXT.pNext )
9089 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pastPresentationTimingEXT.presentId )
9090 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pastPresentationTimingEXT.targetTime )
9091 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pastPresentationTimingEXT.presentStageCount )
9092 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pastPresentationTimingEXT.pPresentStages )
9093 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pastPresentationTimingEXT.timeDomain )
9094 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pastPresentationTimingEXT.timeDomainId )
9095 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pastPresentationTimingEXT.reportComplete )
9096 Возвращает seed
```

<a id="sym-1950159"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 9103 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PastPresentationTimingGOOGLE const & pastPresentationTimingGOOGLE) const
```

AST · строки 9103–9112

```
9105 Объявляет — std::size_t seed = 0;
9106 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pastPresentationTimingGOOGLE.presentID )
9107 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pastPresentationTimingGOOGLE.desiredPresentTime )
9108 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pastPresentationTimingGOOGLE.actualPresentTime )
9109 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pastPresentationTimingGOOGLE.earliestPresentTime )
9110 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pastPresentationTimingGOOGLE.presentMargin )
9111 Возвращает seed
```

<a id="sym-1950160"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 9118 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PastPresentationTimingInfoEXT const & pastPresentationTimingInfoEXT) const
```

AST · строки 9118–9126

```
9120 Объявляет — std::size_t seed = 0;
9121 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pastPresentationTimingInfoEXT.sType )
9122 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pastPresentationTimingInfoEXT.pNext )
9123 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pastPresentationTimingInfoEXT.flags )
9124 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pastPresentationTimingInfoEXT.swapchain )
9125 Возвращает seed
```

<a id="sym-1950161"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 9132 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PastPresentationTimingPropertiesEXT const & pastPresentationTimingPropertiesEXT) const
```

AST · строки 9132–9142

```
9134 Объявляет — std::size_t seed = 0;
9135 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pastPresentationTimingPropertiesEXT.sType )
9136 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pastPresentationTimingPropertiesEXT.pNext )
9137 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pastPresentationTimingPropertiesEXT.timingPropertiesCounter )
9138 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pastPresentationTimingPropertiesEXT.timeDomainsCounter )
9139 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pastPresentationTimingPropertiesEXT.presentationTimingCount )
9140 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pastPresentationTimingPropertiesEXT.pPresentationTimings )
9141 Возвращает seed
```

<a id="sym-1950162"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 9148 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PerTileBeginInfoQCOM const & perTileBeginInfoQCOM) const
```

AST · строки 9148–9154

```
9150 Объявляет — std::size_t seed = 0;
9151 Вызывает VULKAN_HPP_HASH_COMBINE( seed, perTileBeginInfoQCOM.sType )
9152 Вызывает VULKAN_HPP_HASH_COMBINE( seed, perTileBeginInfoQCOM.pNext )
9153 Возвращает seed
```

<a id="sym-1950163"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 9160 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PerTileEndInfoQCOM const & perTileEndInfoQCOM) const
```

AST · строки 9160–9166

```
9162 Объявляет — std::size_t seed = 0;
9163 Вызывает VULKAN_HPP_HASH_COMBINE( seed, perTileEndInfoQCOM.sType )
9164 Вызывает VULKAN_HPP_HASH_COMBINE( seed, perTileEndInfoQCOM.pNext )
9165 Возвращает seed
```

<a id="sym-1950164"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 9173 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PerformanceConfigurationAcquireInfoINTEL const & performanceConfigurationAcquireInfoINTEL) const
```

AST · строки 9173–9180

```
9175 Объявляет — std::size_t seed = 0;
9176 Вызывает VULKAN_HPP_HASH_COMBINE( seed, performanceConfigurationAcquireInfoINTEL.sType )
9177 Вызывает VULKAN_HPP_HASH_COMBINE( seed, performanceConfigurationAcquireInfoINTEL.pNext )
9178 Вызывает VULKAN_HPP_HASH_COMBINE( seed, performanceConfigurationAcquireInfoINTEL.type )
9179 Возвращает seed
```

<a id="sym-1950165"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 9186 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PerformanceCounterARM const & performanceCounterARM) const
```

AST · строки 9186–9193

```
9188 Объявляет — std::size_t seed = 0;
9189 Вызывает VULKAN_HPP_HASH_COMBINE( seed, performanceCounterARM.sType )
9190 Вызывает VULKAN_HPP_HASH_COMBINE( seed, performanceCounterARM.pNext )
9191 Вызывает VULKAN_HPP_HASH_COMBINE( seed, performanceCounterARM.counterID )
9192 Возвращает seed
```

<a id="sym-1950166"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 9199 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PerformanceCounterDescriptionARM const & performanceCounterDescriptionARM) const
```

AST · строки 9199–9210

```
9201 Объявляет — std::size_t seed = 0;
9202 Вызывает VULKAN_HPP_HASH_COMBINE( seed, performanceCounterDescriptionARM.sType )
9203 Вызывает VULKAN_HPP_HASH_COMBINE( seed, performanceCounterDescriptionARM.pNext )
9204 Вызывает VULKAN_HPP_HASH_COMBINE( seed, performanceCounterDescriptionARM.flags )
9205 Цикл — for ( size_t i = 0; i < VK_MAX_DESCRIPTION_SIZE; ++i )
9207   Вызывает VULKAN_HPP_HASH_COMBINE( seed, performanceCounterDescriptionARM.name[i] )
9209 Возвращает seed
```

<a id="sym-1950167"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 9216 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PerformanceCounterDescriptionKHR const & performanceCounterDescriptionKHR) const
```

AST · строки 9216–9235

```
9218 Объявляет — std::size_t seed = 0;
9219 Вызывает VULKAN_HPP_HASH_COMBINE( seed, performanceCounterDescriptionKHR.sType )
9220 Вызывает VULKAN_HPP_HASH_COMBINE( seed, performanceCounterDescriptionKHR.pNext )
9221 Вызывает VULKAN_HPP_HASH_COMBINE( seed, performanceCounterDescriptionKHR.flags )
9222 Цикл — for ( size_t i = 0; i < VK_MAX_DESCRIPTION_SIZE; ++i )
9224   Вызывает VULKAN_HPP_HASH_COMBINE( seed, performanceCounterDescriptionKHR.name[i] )
9226 Цикл — for ( size_t i = 0; i < VK_MAX_DESCRIPTION_SIZE; ++i )
9228   Вызывает VULKAN_HPP_HASH_COMBINE( seed, performanceCounterDescriptionKHR.category[i] )
9230 Цикл — for ( size_t i = 0; i < VK_MAX_DESCRIPTION_SIZE; ++i )
9232   Вызывает VULKAN_HPP_HASH_COMBINE( seed, performanceCounterDescriptionKHR.description[i] )
9234 Возвращает seed
```

<a id="sym-1950168"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 9241 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PerformanceCounterKHR const & performanceCounterKHR) const
```

AST · строки 9241–9254

```
9243 Объявляет — std::size_t seed = 0;
9244 Вызывает VULKAN_HPP_HASH_COMBINE( seed, performanceCounterKHR.sType )
9245 Вызывает VULKAN_HPP_HASH_COMBINE( seed, performanceCounterKHR.pNext )
9246 Вызывает VULKAN_HPP_HASH_COMBINE( seed, performanceCounterKHR.unit )
9247 Вызывает VULKAN_HPP_HASH_COMBINE( seed, performanceCounterKHR.scope )
9248 Вызывает VULKAN_HPP_HASH_COMBINE( seed, performanceCounterKHR.storage )
9249 Цикл — for ( size_t i = 0; i < VK_UUID_SIZE; ++i )
9251   Вызывает VULKAN_HPP_HASH_COMBINE( seed, performanceCounterKHR.uuid[i] )
9253 Возвращает seed
```

<a id="sym-1950169"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 9260 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PerformanceMarkerInfoINTEL const & performanceMarkerInfoINTEL) const
```

AST · строки 9260–9267

```
9262 Объявляет — std::size_t seed = 0;
9263 Вызывает VULKAN_HPP_HASH_COMBINE( seed, performanceMarkerInfoINTEL.sType )
9264 Вызывает VULKAN_HPP_HASH_COMBINE( seed, performanceMarkerInfoINTEL.pNext )
9265 Вызывает VULKAN_HPP_HASH_COMBINE( seed, performanceMarkerInfoINTEL.marker )
9266 Возвращает seed
```

<a id="sym-1950170"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 9273 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PerformanceOverrideInfoINTEL const & performanceOverrideInfoINTEL) const
```

AST · строки 9273–9282

```
9275 Объявляет — std::size_t seed = 0;
9276 Вызывает VULKAN_HPP_HASH_COMBINE( seed, performanceOverrideInfoINTEL.sType )
9277 Вызывает VULKAN_HPP_HASH_COMBINE( seed, performanceOverrideInfoINTEL.pNext )
9278 Вызывает VULKAN_HPP_HASH_COMBINE( seed, performanceOverrideInfoINTEL.type )
9279 Вызывает VULKAN_HPP_HASH_COMBINE( seed, performanceOverrideInfoINTEL.enable )
9280 Вызывает VULKAN_HPP_HASH_COMBINE( seed, performanceOverrideInfoINTEL.parameter )
9281 Возвращает seed
```

<a id="sym-1950171"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 9288 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PerformanceQuerySubmitInfoKHR const & performanceQuerySubmitInfoKHR) const
```

AST · строки 9288–9295

```
9290 Объявляет — std::size_t seed = 0;
9291 Вызывает VULKAN_HPP_HASH_COMBINE( seed, performanceQuerySubmitInfoKHR.sType )
9292 Вызывает VULKAN_HPP_HASH_COMBINE( seed, performanceQuerySubmitInfoKHR.pNext )
9293 Вызывает VULKAN_HPP_HASH_COMBINE( seed, performanceQuerySubmitInfoKHR.counterPassIndex )
9294 Возвращает seed
```

<a id="sym-1950172"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 9301 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PerformanceStreamMarkerInfoINTEL const & performanceStreamMarkerInfoINTEL) const
```

AST · строки 9301–9308

```
9303 Объявляет — std::size_t seed = 0;
9304 Вызывает VULKAN_HPP_HASH_COMBINE( seed, performanceStreamMarkerInfoINTEL.sType )
9305 Вызывает VULKAN_HPP_HASH_COMBINE( seed, performanceStreamMarkerInfoINTEL.pNext )
9306 Вызывает VULKAN_HPP_HASH_COMBINE( seed, performanceStreamMarkerInfoINTEL.marker )
9307 Возвращает seed
```

<a id="sym-1950173"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 9314 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDevice16BitStorageFeatures const & physicalDevice16BitStorageFeatures) const
```

AST · строки 9314–9324

```
9316 Объявляет — std::size_t seed = 0;
9317 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevice16BitStorageFeatures.sType )
9318 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevice16BitStorageFeatures.pNext )
9319 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevice16BitStorageFeatures.storageBuffer16BitAccess )
9320 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevice16BitStorageFeatures.uniformAndStorageBuffer16BitAccess )
9321 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevice16BitStorageFeatures.storagePushConstant16 )
9322 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevice16BitStorageFeatures.storageInputOutput16 )
9323 Возвращает seed
```

<a id="sym-1950174"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 9330 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDevice4444FormatsFeaturesEXT const & physicalDevice4444FormatsFeaturesEXT) const
```

AST · строки 9330–9338

```
9332 Объявляет — std::size_t seed = 0;
9333 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevice4444FormatsFeaturesEXT.sType )
9334 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevice4444FormatsFeaturesEXT.pNext )
9335 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevice4444FormatsFeaturesEXT.formatA4R4G4B4 )
9336 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevice4444FormatsFeaturesEXT.formatA4B4G4R4 )
9337 Возвращает seed
```

<a id="sym-1950175"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 9344 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDevice8BitStorageFeatures const & physicalDevice8BitStorageFeatures) const
```

AST · строки 9344–9353

```
9346 Объявляет — std::size_t seed = 0;
9347 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevice8BitStorageFeatures.sType )
9348 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevice8BitStorageFeatures.pNext )
9349 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevice8BitStorageFeatures.storageBuffer8BitAccess )
9350 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevice8BitStorageFeatures.uniformAndStorageBuffer8BitAccess )
9351 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevice8BitStorageFeatures.storagePushConstant8 )
9352 Возвращает seed
```

<a id="sym-1950176"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 9359 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceASTCDecodeFeaturesEXT const & physicalDeviceASTCDecodeFeaturesEXT) const
```

AST · строки 9359–9366

```
9361 Объявляет — std::size_t seed = 0;
9362 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceASTCDecodeFeaturesEXT.sType )
9363 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceASTCDecodeFeaturesEXT.pNext )
9364 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceASTCDecodeFeaturesEXT.decodeModeSharedExponent )
9365 Возвращает seed
```

<a id="sym-1950177"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 9372 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceAccelerationStructureFeaturesKHR const & physicalDeviceAccelerationStructureFeaturesKHR) const
```

AST · строки 9372–9384

```
9375 Объявляет — std::size_t seed = 0;
9376 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceAccelerationStructureFeaturesKHR.sType )
9377 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceAccelerationStructureFeaturesKHR.pNext )
9378 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceAccelerationStructureFeaturesKHR.accelerationStructure )
9379 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceAccelerationStructureFeaturesKHR.accelerationStructureCaptureReplay )
9380 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceAccelerationStructureFeaturesKHR.accelerationStructureIndirectBuild )
9381 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceAccelerationStructureFeaturesKHR.accelerationStructureHostCommands )
9382 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceAccelerationStructureFeaturesKHR.descriptorBindingAccelerationStructureUpdateAfterBind )
9383 Возвращает seed
```

<a id="sym-1950178"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 9390 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceAccelerationStructurePropertiesKHR const & physicalDeviceAccelerationStructurePropertiesKHR) const
```

AST · строки 9390–9405

```
9393 Объявляет — std::size_t seed = 0;
9394 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceAccelerationStructurePropertiesKHR.sType )
9395 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceAccelerationStructurePropertiesKHR.pNext )
9396 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceAccelerationStructurePropertiesKHR.maxGeometryCount )
9397 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceAccelerationStructurePropertiesKHR.maxInstanceCount )
9398 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceAccelerationStructurePropertiesKHR.maxPrimitiveCount )
9399 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceAccelerationStructurePropertiesKHR.maxPerStageDescriptorAccelerationStructures )
9400 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceAccelerationStructurePropertiesKHR.maxPerStageDescriptorUpdateAfterBindAccelerationStructures )
9401 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceAccelerationStructurePropertiesKHR.maxDescriptorSetAccelerationStructures )
9402 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceAccelerationStructurePropertiesKHR.maxDescriptorSetUpdateAfterBindAccelerationStructures )
9403 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceAccelerationStructurePropertiesKHR.minAccelerationStructureScratchOffsetAlignment )
9404 Возвращает seed
```

<a id="sym-1950179"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 9411 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceAddressBindingReportFeaturesEXT const & physicalDeviceAddressBindingReportFeaturesEXT) const
```

AST · строки 9411–9419

```
9414 Объявляет — std::size_t seed = 0;
9415 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceAddressBindingReportFeaturesEXT.sType )
9416 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceAddressBindingReportFeaturesEXT.pNext )
9417 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceAddressBindingReportFeaturesEXT.reportAddressBinding )
9418 Возвращает seed
```

<a id="sym-1950180"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 9426 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceAmigoProfilingFeaturesSEC const & physicalDeviceAmigoProfilingFeaturesSEC) const
```

AST · строки 9426–9433

```
9428 Объявляет — std::size_t seed = 0;
9429 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceAmigoProfilingFeaturesSEC.sType )
9430 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceAmigoProfilingFeaturesSEC.pNext )
9431 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceAmigoProfilingFeaturesSEC.amigoProfiling )
9432 Возвращает seed
```

<a id="sym-1950181"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 9439 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceAntiLagFeaturesAMD const & physicalDeviceAntiLagFeaturesAMD) const
```

AST · строки 9439–9446

```
9441 Объявляет — std::size_t seed = 0;
9442 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceAntiLagFeaturesAMD.sType )
9443 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceAntiLagFeaturesAMD.pNext )
9444 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceAntiLagFeaturesAMD.antiLag )
9445 Возвращает seed
```

<a id="sym-1950182"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 9452 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceAttachmentFeedbackLoopDynamicStateFeaturesEXT const & physicalDeviceAttachmentFeedbackLoopDynamicStateFeaturesEXT) const
```

AST · строки 9452–9460

```
9455 Объявляет — std::size_t seed = 0;
9456 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceAttachmentFeedbackLoopDynamicStateFeaturesEXT.sType )
9457 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceAttachmentFeedbackLoopDynamicStateFeaturesEXT.pNext )
9458 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceAttachmentFeedbackLoopDynamicStateFeaturesEXT.attachmentFeedbackLoopDynamicState )
9459 Возвращает seed
```

<a id="sym-1950183"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 9466 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceAttachmentFeedbackLoopLayoutFeaturesEXT const & physicalDeviceAttachmentFeedbackLoopLayoutFeaturesEXT) const
```

AST · строки 9466–9474

```
9469 Объявляет — std::size_t seed = 0;
9470 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceAttachmentFeedbackLoopLayoutFeaturesEXT.sType )
9471 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceAttachmentFeedbackLoopLayoutFeaturesEXT.pNext )
9472 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceAttachmentFeedbackLoopLayoutFeaturesEXT.attachmentFeedbackLoopLayout )
9473 Возвращает seed
```

<a id="sym-1950184"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 9480 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceBlendOperationAdvancedFeaturesEXT const & physicalDeviceBlendOperationAdvancedFeaturesEXT) const
```

AST · строки 9480–9488

```
9483 Объявляет — std::size_t seed = 0;
9484 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceBlendOperationAdvancedFeaturesEXT.sType )
9485 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceBlendOperationAdvancedFeaturesEXT.pNext )
9486 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceBlendOperationAdvancedFeaturesEXT.advancedBlendCoherentOperations )
9487 Возвращает seed
```

<a id="sym-1950185"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 9494 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceBlendOperationAdvancedPropertiesEXT const & physicalDeviceBlendOperationAdvancedPropertiesEXT) const
```

AST · строки 9494–9507

```
9497 Объявляет — std::size_t seed = 0;
9498 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceBlendOperationAdvancedPropertiesEXT.sType )
9499 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceBlendOperationAdvancedPropertiesEXT.pNext )
9500 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceBlendOperationAdvancedPropertiesEXT.advancedBlendMaxColorAttachments )
9501 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceBlendOperationAdvancedPropertiesEXT.advancedBlendIndependentBlend )
9502 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceBlendOperationAdvancedPropertiesEXT.advancedBlendNonPremultipliedSrcColor )
9503 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceBlendOperationAdvancedPropertiesEXT.advancedBlendNonPremultipliedDstColor )
9504 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceBlendOperationAdvancedPropertiesEXT.advancedBlendCorrelatedOverlap )
9505 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceBlendOperationAdvancedPropertiesEXT.advancedBlendAllOperations )
9506 Возвращает seed
```

<a id="sym-1950186"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 9513 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceBorderColorSwizzleFeaturesEXT const & physicalDeviceBorderColorSwizzleFeaturesEXT) const
```

AST · строки 9513–9522

```
9516 Объявляет — std::size_t seed = 0;
9517 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceBorderColorSwizzleFeaturesEXT.sType )
9518 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceBorderColorSwizzleFeaturesEXT.pNext )
9519 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceBorderColorSwizzleFeaturesEXT.borderColorSwizzle )
9520 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceBorderColorSwizzleFeaturesEXT.borderColorSwizzleFromImage )
9521 Возвращает seed
```

<a id="sym-1950187"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 9529 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceBufferDeviceAddressFeatures const & physicalDeviceBufferDeviceAddressFeatures) const
```

AST · строки 9529–9538

```
9531 Объявляет — std::size_t seed = 0;
9532 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceBufferDeviceAddressFeatures.sType )
9533 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceBufferDeviceAddressFeatures.pNext )
9534 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceBufferDeviceAddressFeatures.bufferDeviceAddress )
9535 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceBufferDeviceAddressFeatures.bufferDeviceAddressCaptureReplay )
9536 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceBufferDeviceAddressFeatures.bufferDeviceAddressMultiDevice )
9537 Возвращает seed
```

<a id="sym-1950188"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 9544 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceBufferDeviceAddressFeaturesEXT const & physicalDeviceBufferDeviceAddressFeaturesEXT) const
```

AST · строки 9544–9554

```
9547 Объявляет — std::size_t seed = 0;
9548 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceBufferDeviceAddressFeaturesEXT.sType )
9549 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceBufferDeviceAddressFeaturesEXT.pNext )
9550 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceBufferDeviceAddressFeaturesEXT.bufferDeviceAddress )
9551 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceBufferDeviceAddressFeaturesEXT.bufferDeviceAddressCaptureReplay )
9552 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceBufferDeviceAddressFeaturesEXT.bufferDeviceAddressMultiDevice )
9553 Возвращает seed
```

<a id="sym-1950189"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 9560 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterAccelerationStructureFeaturesNV const & physicalDeviceClusterAccelerationStructureFeaturesNV) const
```

AST · строки 9560–9568

```
9563 Объявляет — std::size_t seed = 0;
9564 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceClusterAccelerationStructureFeaturesNV.sType )
9565 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceClusterAccelerationStructureFeaturesNV.pNext )
9566 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceClusterAccelerationStructureFeaturesNV.clusterAccelerationStructure )
9567 Возвращает seed
```

<a id="sym-1950190"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 9574 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterAccelerationStructurePropertiesNV const & physicalDeviceClusterAccelerationStructurePropertiesNV) const
```

AST · строки 9574–9589

```
9577 Объявляет — std::size_t seed = 0;
9578 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceClusterAccelerationStructurePropertiesNV.sType )
9579 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceClusterAccelerationStructurePropertiesNV.pNext )
9580 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceClusterAccelerationStructurePropertiesNV.maxVerticesPerCluster )
9581 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceClusterAccelerationStructurePropertiesNV.maxTrianglesPerCluster )
9582 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceClusterAccelerationStructurePropertiesNV.clusterScratchByteAlignment )
9583 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceClusterAccelerationStructurePropertiesNV.clusterByteAlignment )
9584 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceClusterAccelerationStructurePropertiesNV.clusterTemplateByteAlignment )
9585 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceClusterAccelerationStructurePropertiesNV.clusterBottomLevelByteAlignment )
9586 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceClusterAccelerationStructurePropertiesNV.clusterTemplateBoundsByteAlignment )
9587 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceClusterAccelerationStructurePropertiesNV.maxClusterGeometryIndex )
9588 Возвращает seed
```

<a id="sym-1950191"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 9595 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterCullingShaderFeaturesHUAWEI const & physicalDeviceClusterCullingShaderFeaturesHUAWEI) const
```

AST · строки 9595–9604

```
9598 Объявляет — std::size_t seed = 0;
9599 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceClusterCullingShaderFeaturesHUAWEI.sType )
9600 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceClusterCullingShaderFeaturesHUAWEI.pNext )
9601 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceClusterCullingShaderFeaturesHUAWEI.clustercullingShader )
9602 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceClusterCullingShaderFeaturesHUAWEI.multiviewClusterCullingShader )
9603 Возвращает seed
```

<a id="sym-1950192"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 9611 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterCullingShaderPropertiesHUAWEI const & physicalDeviceClusterCullingShaderPropertiesHUAWEI) const
```

AST · строки 9611–9628

```
9614 Объявляет — std::size_t seed = 0;
9615 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceClusterCullingShaderPropertiesHUAWEI.sType )
9616 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceClusterCullingShaderPropertiesHUAWEI.pNext )
9617 Цикл — for ( size_t i = 0; i < 3; ++i )
9619   Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceClusterCullingShaderPropertiesHUAWEI.maxWorkGroupCount[i] )
9621 Цикл — for ( size_t i = 0; i < 3; ++i )
9623   Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceClusterCullingShaderPropertiesHUAWEI.maxWorkGroupSize[i] )
9625 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceClusterCullingShaderPropertiesHUAWEI.maxOutputClusterCount )
9626 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceClusterCullingShaderPropertiesHUAWEI.indirectBufferOffsetAlignment )
9627 Возвращает seed
```

<a id="sym-1950193"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 9635 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceClusterCullingShaderVrsFeaturesHUAWEI const & physicalDeviceClusterCullingShaderVrsFeaturesHUAWEI) const
```

AST · строки 9635–9643

```
9638 Объявляет — std::size_t seed = 0;
9639 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceClusterCullingShaderVrsFeaturesHUAWEI.sType )
9640 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceClusterCullingShaderVrsFeaturesHUAWEI.pNext )
9641 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceClusterCullingShaderVrsFeaturesHUAWEI.clusterShadingRate )
9642 Возвращает seed
```

<a id="sym-1950194"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 9650 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceCoherentMemoryFeaturesAMD const & physicalDeviceCoherentMemoryFeaturesAMD) const
```

AST · строки 9650–9657

```
9652 Объявляет — std::size_t seed = 0;
9653 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceCoherentMemoryFeaturesAMD.sType )
9654 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceCoherentMemoryFeaturesAMD.pNext )
9655 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceCoherentMemoryFeaturesAMD.deviceCoherentMemory )
9656 Возвращает seed
```

<a id="sym-1950195"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 9664 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceColorWriteEnableFeaturesEXT const & physicalDeviceColorWriteEnableFeaturesEXT) const
```

AST · строки 9664–9671

```
9666 Объявляет — std::size_t seed = 0;
9667 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceColorWriteEnableFeaturesEXT.sType )
9668 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceColorWriteEnableFeaturesEXT.pNext )
9669 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceColorWriteEnableFeaturesEXT.colorWriteEnable )
9670 Возвращает seed
```

<a id="sym-1950196"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 9677 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceCommandBufferInheritanceFeaturesNV const & physicalDeviceCommandBufferInheritanceFeaturesNV) const
```

AST · строки 9677–9685

```
9680 Объявляет — std::size_t seed = 0;
9681 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceCommandBufferInheritanceFeaturesNV.sType )
9682 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceCommandBufferInheritanceFeaturesNV.pNext )
9683 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceCommandBufferInheritanceFeaturesNV.commandBufferInheritance )
9684 Возвращает seed
```

<a id="sym-1950197"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 9691 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceComputeOccupancyPriorityFeaturesNV const & physicalDeviceComputeOccupancyPriorityFeaturesNV) const
```

AST · строки 9691–9699

```
9694 Объявляет — std::size_t seed = 0;
9695 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceComputeOccupancyPriorityFeaturesNV.sType )
9696 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceComputeOccupancyPriorityFeaturesNV.pNext )
9697 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceComputeOccupancyPriorityFeaturesNV.computeOccupancyPriority )
9698 Возвращает seed
```

<a id="sym-1950198"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 9705 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceComputeShaderDerivativesFeaturesKHR const & physicalDeviceComputeShaderDerivativesFeaturesKHR) const
```

AST · строки 9705–9714

```
9708 Объявляет — std::size_t seed = 0;
9709 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceComputeShaderDerivativesFeaturesKHR.sType )
9710 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceComputeShaderDerivativesFeaturesKHR.pNext )
9711 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceComputeShaderDerivativesFeaturesKHR.computeDerivativeGroupQuads )
9712 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceComputeShaderDerivativesFeaturesKHR.computeDerivativeGroupLinear )
9713 Возвращает seed
```

<a id="sym-1950199"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 9721 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceComputeShaderDerivativesPropertiesKHR const & physicalDeviceComputeShaderDerivativesPropertiesKHR) const
```

AST · строки 9721–9729

```
9724 Объявляет — std::size_t seed = 0;
9725 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceComputeShaderDerivativesPropertiesKHR.sType )
9726 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceComputeShaderDerivativesPropertiesKHR.pNext )
9727 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceComputeShaderDerivativesPropertiesKHR.meshAndTaskShaderDerivatives )
9728 Возвращает seed
```

<a id="sym-1950200"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 9735 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceConditionalRenderingFeaturesEXT const & physicalDeviceConditionalRenderingFeaturesEXT) const
```

AST · строки 9735–9744

```
9738 Объявляет — std::size_t seed = 0;
9739 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceConditionalRenderingFeaturesEXT.sType )
9740 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceConditionalRenderingFeaturesEXT.pNext )
9741 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceConditionalRenderingFeaturesEXT.conditionalRendering )
9742 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceConditionalRenderingFeaturesEXT.inheritedConditionalRendering )
9743 Возвращает seed
```

<a id="sym-1950201"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 9750 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceConservativeRasterizationPropertiesEXT const & physicalDeviceConservativeRasterizationPropertiesEXT) const
```

AST · строки 9750–9766

```
9753 Объявляет — std::size_t seed = 0;
9754 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceConservativeRasterizationPropertiesEXT.sType )
9755 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceConservativeRasterizationPropertiesEXT.pNext )
9756 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceConservativeRasterizationPropertiesEXT.primitiveOverestimationSize )
9757 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceConservativeRasterizationPropertiesEXT.maxExtraPrimitiveOverestimationSize )
9758 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceConservativeRasterizationPropertiesEXT.extraPrimitiveOverestimationSizeGranularity )
9759 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceConservativeRasterizationPropertiesEXT.primitiveUnderestimation )
9760 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceConservativeRasterizationPropertiesEXT.conservativePointAndLineRasterization )
9761 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceConservativeRasterizationPropertiesEXT.degenerateTrianglesRasterized )
9762 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceConservativeRasterizationPropertiesEXT.degenerateLinesRasterized )
9763 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceConservativeRasterizationPropertiesEXT.fullyCoveredFragmentShaderInputVariable )
9764 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceConservativeRasterizationPropertiesEXT.conservativeRasterizationPostDepthCoverage )
9765 Возвращает seed
```

<a id="sym-1950202"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 9772 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrix2FeaturesNV const & physicalDeviceCooperativeMatrix2FeaturesNV) const
```

AST · строки 9772–9786

```
9775 Объявляет — std::size_t seed = 0;
9776 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceCooperativeMatrix2FeaturesNV.sType )
9777 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceCooperativeMatrix2FeaturesNV.pNext )
9778 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceCooperativeMatrix2FeaturesNV.cooperativeMatrixWorkgroupScope )
9779 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceCooperativeMatrix2FeaturesNV.cooperativeMatrixFlexibleDimensions )
9780 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceCooperativeMatrix2FeaturesNV.cooperativeMatrixReductions )
9781 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceCooperativeMatrix2FeaturesNV.cooperativeMatrixConversions )
9782 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceCooperativeMatrix2FeaturesNV.cooperativeMatrixPerElementOperations )
9783 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceCooperativeMatrix2FeaturesNV.cooperativeMatrixTensorAddressing )
9784 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceCooperativeMatrix2FeaturesNV.cooperativeMatrixBlockLoads )
9785 Возвращает seed
```

<a id="sym-1950203"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 9792 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrix2PropertiesNV const & physicalDeviceCooperativeMatrix2PropertiesNV) const
```

AST · строки 9792–9802

```
9795 Объявляет — std::size_t seed = 0;
9796 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceCooperativeMatrix2PropertiesNV.sType )
9797 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceCooperativeMatrix2PropertiesNV.pNext )
9798 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceCooperativeMatrix2PropertiesNV.cooperativeMatrixWorkgroupScopeMaxWorkgroupSize )
9799 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceCooperativeMatrix2PropertiesNV.cooperativeMatrixFlexibleDimensionsMaxDimension )
9800 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceCooperativeMatrix2PropertiesNV.cooperativeMatrixWorkgroupScopeReservedSharedMemory )
9801 Возвращает seed
```

<a id="sym-1950204"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 9808 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixFeaturesKHR const & physicalDeviceCooperativeMatrixFeaturesKHR) const
```

AST · строки 9808–9817

```
9811 Объявляет — std::size_t seed = 0;
9812 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceCooperativeMatrixFeaturesKHR.sType )
9813 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceCooperativeMatrixFeaturesKHR.pNext )
9814 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceCooperativeMatrixFeaturesKHR.cooperativeMatrix )
9815 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceCooperativeMatrixFeaturesKHR.cooperativeMatrixRobustBufferAccess )
9816 Возвращает seed
```

<a id="sym-1950205"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 9824 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixFeaturesNV const & physicalDeviceCooperativeMatrixFeaturesNV) const
```

AST · строки 9824–9832

```
9826 Объявляет — std::size_t seed = 0;
9827 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceCooperativeMatrixFeaturesNV.sType )
9828 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceCooperativeMatrixFeaturesNV.pNext )
9829 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceCooperativeMatrixFeaturesNV.cooperativeMatrix )
9830 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceCooperativeMatrixFeaturesNV.cooperativeMatrixRobustBufferAccess )
9831 Возвращает seed
```

<a id="sym-1950206"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 9838 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixPropertiesKHR const & physicalDeviceCooperativeMatrixPropertiesKHR) const
```

AST · строки 9838–9846

```
9841 Объявляет — std::size_t seed = 0;
9842 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceCooperativeMatrixPropertiesKHR.sType )
9843 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceCooperativeMatrixPropertiesKHR.pNext )
9844 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceCooperativeMatrixPropertiesKHR.cooperativeMatrixSupportedStages )
9845 Возвращает seed
```

<a id="sym-1950207"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 9852 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeMatrixPropertiesNV const & physicalDeviceCooperativeMatrixPropertiesNV) const
```

AST · строки 9852–9860

```
9855 Объявляет — std::size_t seed = 0;
9856 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceCooperativeMatrixPropertiesNV.sType )
9857 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceCooperativeMatrixPropertiesNV.pNext )
9858 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceCooperativeMatrixPropertiesNV.cooperativeMatrixSupportedStages )
9859 Возвращает seed
```

<a id="sym-1950208"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 9867 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeVectorFeaturesNV const & physicalDeviceCooperativeVectorFeaturesNV) const
```

AST · строки 9867–9875

```
9869 Объявляет — std::size_t seed = 0;
9870 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceCooperativeVectorFeaturesNV.sType )
9871 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceCooperativeVectorFeaturesNV.pNext )
9872 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceCooperativeVectorFeaturesNV.cooperativeVector )
9873 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceCooperativeVectorFeaturesNV.cooperativeVectorTraining )
9874 Возвращает seed
```

<a id="sym-1950209"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 9881 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceCooperativeVectorPropertiesNV const & physicalDeviceCooperativeVectorPropertiesNV) const
```

AST · строки 9881–9892

```
9884 Объявляет — std::size_t seed = 0;
9885 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceCooperativeVectorPropertiesNV.sType )
9886 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceCooperativeVectorPropertiesNV.pNext )
9887 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceCooperativeVectorPropertiesNV.cooperativeVectorSupportedStages )
9888 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceCooperativeVectorPropertiesNV.cooperativeVectorTrainingFloat16Accumulation )
9889 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceCooperativeVectorPropertiesNV.cooperativeVectorTrainingFloat32Accumulation )
9890 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceCooperativeVectorPropertiesNV.maxCooperativeVectorComponents )
9891 Возвращает seed
```

<a id="sym-1950210"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 9898 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceCopyMemoryIndirectFeaturesKHR const & physicalDeviceCopyMemoryIndirectFeaturesKHR) const
```

AST · строки 9898–9907

```
9901 Объявляет — std::size_t seed = 0;
9902 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceCopyMemoryIndirectFeaturesKHR.sType )
9903 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceCopyMemoryIndirectFeaturesKHR.pNext )
9904 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceCopyMemoryIndirectFeaturesKHR.indirectMemoryCopy )
9905 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceCopyMemoryIndirectFeaturesKHR.indirectMemoryToImageCopy )
9906 Возвращает seed
```

<a id="sym-1950211"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 9913 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceCopyMemoryIndirectFeaturesNV const & physicalDeviceCopyMemoryIndirectFeaturesNV) const
```

AST · строки 9913–9921

```
9916 Объявляет — std::size_t seed = 0;
9917 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceCopyMemoryIndirectFeaturesNV.sType )
9918 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceCopyMemoryIndirectFeaturesNV.pNext )
9919 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceCopyMemoryIndirectFeaturesNV.indirectCopy )
9920 Возвращает seed
```

<a id="sym-1950212"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 9927 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceCopyMemoryIndirectPropertiesKHR const & physicalDeviceCopyMemoryIndirectPropertiesKHR) const
```

AST · строки 9927–9935

```
9930 Объявляет — std::size_t seed = 0;
9931 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceCopyMemoryIndirectPropertiesKHR.sType )
9932 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceCopyMemoryIndirectPropertiesKHR.pNext )
9933 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceCopyMemoryIndirectPropertiesKHR.supportedQueues )
9934 Возвращает seed
```

<a id="sym-1950213"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 9941 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceCornerSampledImageFeaturesNV const & physicalDeviceCornerSampledImageFeaturesNV) const
```

AST · строки 9941–9949

```
9944 Объявляет — std::size_t seed = 0;
9945 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceCornerSampledImageFeaturesNV.sType )
9946 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceCornerSampledImageFeaturesNV.pNext )
9947 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceCornerSampledImageFeaturesNV.cornerSampledImage )
9948 Возвращает seed
```

<a id="sym-1950214"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 9955 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceCoverageReductionModeFeaturesNV const & physicalDeviceCoverageReductionModeFeaturesNV) const
```

AST · строки 9955–9963

```
9958 Объявляет — std::size_t seed = 0;
9959 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceCoverageReductionModeFeaturesNV.sType )
9960 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceCoverageReductionModeFeaturesNV.pNext )
9961 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceCoverageReductionModeFeaturesNV.coverageReductionMode )
9962 Возвращает seed
```

<a id="sym-1950215"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 9969 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceCubicClampFeaturesQCOM const & physicalDeviceCubicClampFeaturesQCOM) const
```

AST · строки 9969–9976

```
9971 Объявляет — std::size_t seed = 0;
9972 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceCubicClampFeaturesQCOM.sType )
9973 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceCubicClampFeaturesQCOM.pNext )
9974 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceCubicClampFeaturesQCOM.cubicRangeClamp )
9975 Возвращает seed
```

<a id="sym-1950216"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 9983 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceCubicWeightsFeaturesQCOM const & physicalDeviceCubicWeightsFeaturesQCOM) const
```

AST · строки 9983–9990

```
9985 Объявляет — std::size_t seed = 0;
9986 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceCubicWeightsFeaturesQCOM.sType )
9987 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceCubicWeightsFeaturesQCOM.pNext )
9988 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceCubicWeightsFeaturesQCOM.selectableCubicWeights )
9989 Возвращает seed
```

<a id="sym-1950217"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 9998 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceCudaKernelLaunchFeaturesNV const & physicalDeviceCudaKernelLaunchFeaturesNV) const
```

AST · строки 9998–10005

```
10000 Объявляет — std::size_t seed = 0;
10001 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceCudaKernelLaunchFeaturesNV.sType )
10002 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceCudaKernelLaunchFeaturesNV.pNext )
10003 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceCudaKernelLaunchFeaturesNV.cudaKernelLaunchFeatures )
10004 Возвращает seed
```

<a id="sym-1950218"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 10013 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceCudaKernelLaunchPropertiesNV const & physicalDeviceCudaKernelLaunchPropertiesNV) const
```

AST · строки 10013–10022

```
10016 Объявляет — std::size_t seed = 0;
10017 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceCudaKernelLaunchPropertiesNV.sType )
10018 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceCudaKernelLaunchPropertiesNV.pNext )
10019 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceCudaKernelLaunchPropertiesNV.computeCapabilityMinor )
10020 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceCudaKernelLaunchPropertiesNV.computeCapabilityMajor )
10021 Возвращает seed
```

<a id="sym-1950219"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 10029 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceCustomBorderColorFeaturesEXT const & physicalDeviceCustomBorderColorFeaturesEXT) const
```

AST · строки 10029–10038

```
10032 Объявляет — std::size_t seed = 0;
10033 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceCustomBorderColorFeaturesEXT.sType )
10034 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceCustomBorderColorFeaturesEXT.pNext )
10035 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceCustomBorderColorFeaturesEXT.customBorderColors )
10036 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceCustomBorderColorFeaturesEXT.customBorderColorWithoutFormat )
10037 Возвращает seed
```

<a id="sym-1950220"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 10044 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceCustomBorderColorPropertiesEXT const & physicalDeviceCustomBorderColorPropertiesEXT) const
```

AST · строки 10044–10052

```
10047 Объявляет — std::size_t seed = 0;
10048 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceCustomBorderColorPropertiesEXT.sType )
10049 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceCustomBorderColorPropertiesEXT.pNext )
10050 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceCustomBorderColorPropertiesEXT.maxCustomBorderColorSamplers )
10051 Возвращает seed
```

<a id="sym-1950221"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 10059 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceCustomResolveFeaturesEXT const & physicalDeviceCustomResolveFeaturesEXT) const
```

AST · строки 10059–10066

```
10061 Объявляет — std::size_t seed = 0;
10062 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceCustomResolveFeaturesEXT.sType )
10063 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceCustomResolveFeaturesEXT.pNext )
10064 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceCustomResolveFeaturesEXT.customResolve )
10065 Возвращает seed
```

<a id="sym-1950222"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 10072 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphFeaturesARM const & physicalDeviceDataGraphFeaturesARM) const
```

AST · строки 10072–10083

```
10074 Объявляет — std::size_t seed = 0;
10075 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDataGraphFeaturesARM.sType )
10076 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDataGraphFeaturesARM.pNext )
10077 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDataGraphFeaturesARM.dataGraph )
10078 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDataGraphFeaturesARM.dataGraphUpdateAfterBind )
10079 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDataGraphFeaturesARM.dataGraphSpecializationConstants )
10080 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDataGraphFeaturesARM.dataGraphDescriptorBuffer )
10081 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDataGraphFeaturesARM.dataGraphShaderModule )
10082 Возвращает seed
```

<a id="sym-1950223"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 10090 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceDataGraphModelFeaturesQCOM const & physicalDeviceDataGraphModelFeaturesQCOM) const
```

AST · строки 10090–10097

```
10092 Объявляет — std::size_t seed = 0;
10093 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDataGraphModelFeaturesQCOM.sType )
10094 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDataGraphModelFeaturesQCOM.pNext )
10095 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDataGraphModelFeaturesQCOM.dataGraphModel )
10096 Возвращает seed
```

<a id="sym-1950224"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 10103 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceDedicatedAllocationImageAliasingFeaturesNV const & physicalDeviceDedicatedAllocationImageAliasingFeaturesNV) const
```

AST · строки 10103–10111

```
10106 Объявляет — std::size_t seed = 0;
10107 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDedicatedAllocationImageAliasingFeaturesNV.sType )
10108 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDedicatedAllocationImageAliasingFeaturesNV.pNext )
10109 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDedicatedAllocationImageAliasingFeaturesNV.dedicatedAllocationImageAliasing )
10110 Возвращает seed
```

<a id="sym-1950225"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 10118 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceDenseGeometryFormatFeaturesAMDX const & physicalDeviceDenseGeometryFormatFeaturesAMDX) const
```

AST · строки 10118–10126

```
10121 Объявляет — std::size_t seed = 0;
10122 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDenseGeometryFormatFeaturesAMDX.sType )
10123 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDenseGeometryFormatFeaturesAMDX.pNext )
10124 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDenseGeometryFormatFeaturesAMDX.denseGeometryFormat )
10125 Возвращает seed
```

<a id="sym-1950226"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 10134 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceDepthBiasControlFeaturesEXT const & physicalDeviceDepthBiasControlFeaturesEXT) const
```

AST · строки 10134–10144

```
10136 Объявляет — std::size_t seed = 0;
10137 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDepthBiasControlFeaturesEXT.sType )
10138 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDepthBiasControlFeaturesEXT.pNext )
10139 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDepthBiasControlFeaturesEXT.depthBiasControl )
10140 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDepthBiasControlFeaturesEXT.leastRepresentableValueForceUnormRepresentation )
10141 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDepthBiasControlFeaturesEXT.floatRepresentation )
10142 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDepthBiasControlFeaturesEXT.depthBiasExact )
10143 Возвращает seed
```

<a id="sym-1950227"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 10150 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceDepthClampControlFeaturesEXT const & physicalDeviceDepthClampControlFeaturesEXT) const
```

AST · строки 10150–10158

```
10153 Объявляет — std::size_t seed = 0;
10154 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDepthClampControlFeaturesEXT.sType )
10155 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDepthClampControlFeaturesEXT.pNext )
10156 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDepthClampControlFeaturesEXT.depthClampControl )
10157 Возвращает seed
```

<a id="sym-1950228"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 10164 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceDepthClampZeroOneFeaturesKHR const & physicalDeviceDepthClampZeroOneFeaturesKHR) const
```

AST · строки 10164–10172

```
10167 Объявляет — std::size_t seed = 0;
10168 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDepthClampZeroOneFeaturesKHR.sType )
10169 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDepthClampZeroOneFeaturesKHR.pNext )
10170 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDepthClampZeroOneFeaturesKHR.depthClampZeroOne )
10171 Возвращает seed
```

<a id="sym-1950229"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 10179 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceDepthClipControlFeaturesEXT const & physicalDeviceDepthClipControlFeaturesEXT) const
```

AST · строки 10179–10186

```
10181 Объявляет — std::size_t seed = 0;
10182 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDepthClipControlFeaturesEXT.sType )
10183 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDepthClipControlFeaturesEXT.pNext )
10184 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDepthClipControlFeaturesEXT.depthClipControl )
10185 Возвращает seed
```

<a id="sym-1950230"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 10193 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceDepthClipEnableFeaturesEXT const & physicalDeviceDepthClipEnableFeaturesEXT) const
```

AST · строки 10193–10200

```
10195 Объявляет — std::size_t seed = 0;
10196 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDepthClipEnableFeaturesEXT.sType )
10197 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDepthClipEnableFeaturesEXT.pNext )
10198 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDepthClipEnableFeaturesEXT.depthClipEnable )
10199 Возвращает seed
```

<a id="sym-1950231"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 10206 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceDepthStencilResolveProperties const & physicalDeviceDepthStencilResolveProperties) const
```

AST · строки 10206–10217

```
10209 Объявляет — std::size_t seed = 0;
10210 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDepthStencilResolveProperties.sType )
10211 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDepthStencilResolveProperties.pNext )
10212 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDepthStencilResolveProperties.supportedDepthResolveModes )
10213 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDepthStencilResolveProperties.supportedStencilResolveModes )
10214 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDepthStencilResolveProperties.independentResolveNone )
10215 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDepthStencilResolveProperties.independentResolve )
10216 Возвращает seed
```

<a id="sym-1950232"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 10223 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceDescriptorBufferDensityMapPropertiesEXT const & physicalDeviceDescriptorBufferDensityMapPropertiesEXT) const
```

AST · строки 10223–10231

```
10226 Объявляет — std::size_t seed = 0;
10227 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorBufferDensityMapPropertiesEXT.sType )
10228 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorBufferDensityMapPropertiesEXT.pNext )
10229 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorBufferDensityMapPropertiesEXT.combinedImageSamplerDensityMapDescriptorSize )
10230 Возвращает seed
```

<a id="sym-1950233"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 10238 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceDescriptorBufferFeaturesEXT const & physicalDeviceDescriptorBufferFeaturesEXT) const
```

AST · строки 10238–10248

```
10240 Объявляет — std::size_t seed = 0;
10241 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorBufferFeaturesEXT.sType )
10242 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorBufferFeaturesEXT.pNext )
10243 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorBufferFeaturesEXT.descriptorBuffer )
10244 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorBufferFeaturesEXT.descriptorBufferCaptureReplay )
10245 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorBufferFeaturesEXT.descriptorBufferImageLayoutIgnored )
10246 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorBufferFeaturesEXT.descriptorBufferPushDescriptors )
10247 Возвращает seed
```

<a id="sym-1950234"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 10254 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceDescriptorBufferPropertiesEXT const & physicalDeviceDescriptorBufferPropertiesEXT) const
```

AST · строки 10254–10294

```
10257 Объявляет — std::size_t seed = 0;
10258 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorBufferPropertiesEXT.sType )
10259 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorBufferPropertiesEXT.pNext )
10260 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorBufferPropertiesEXT.combinedImageSamplerDescriptorSingleArray )
10261 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorBufferPropertiesEXT.bufferlessPushDescriptors )
10262 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorBufferPropertiesEXT.allowSamplerImageViewPostSubmitCreation )
10263 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorBufferPropertiesEXT.descriptorBufferOffsetAlignment )
10264 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorBufferPropertiesEXT.maxDescriptorBufferBindings )
10265 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorBufferPropertiesEXT.maxResourceDescriptorBufferBindings )
10266 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorBufferPropertiesEXT.maxSamplerDescriptorBufferBindings )
10267 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorBufferPropertiesEXT.maxEmbeddedImmutableSamplerBindings )
10268 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorBufferPropertiesEXT.maxEmbeddedImmutableSamplers )
10269 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorBufferPropertiesEXT.bufferCaptureReplayDescriptorDataSize )
10270 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorBufferPropertiesEXT.imageCaptureReplayDescriptorDataSize )
10271 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorBufferPropertiesEXT.imageViewCaptureReplayDescriptorDataSize )
10272 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorBufferPropertiesEXT.samplerCaptureReplayDescriptorDataSize )
10273 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorBufferPropertiesEXT.accelerationStructureCaptureReplayDescriptorDataSize )
10274 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorBufferPropertiesEXT.samplerDescriptorSize )
10275 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorBufferPropertiesEXT.combinedImageSamplerDescriptorSize )
10276 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorBufferPropertiesEXT.sampledImageDescriptorSize )
10277 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorBufferPropertiesEXT.storageImageDescriptorSize )
10278 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorBufferPropertiesEXT.uniformTexelBufferDescriptorSize )
10279 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorBufferPropertiesEXT.robustUniformTexelBufferDescriptorSize )
10280 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorBufferPropertiesEXT.storageTexelBufferDescriptorSize )
10281 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorBufferPropertiesEXT.robustStorageTexelBufferDescriptorSize )
10282 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorBufferPropertiesEXT.uniformBufferDescriptorSize )
10283 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorBufferPropertiesEXT.robustUniformBufferDescriptorSize )
10284 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorBufferPropertiesEXT.storageBufferDescriptorSize )
10285 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorBufferPropertiesEXT.robustStorageBufferDescriptorSize )
10286 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorBufferPropertiesEXT.inputAttachmentDescriptorSize )
10287 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorBufferPropertiesEXT.accelerationStructureDescriptorSize )
10288 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorBufferPropertiesEXT.maxSamplerDescriptorBufferRange )
10289 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorBufferPropertiesEXT.maxResourceDescriptorBufferRange )
10290 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorBufferPropertiesEXT.samplerDescriptorBufferAddressSpaceSize )
10291 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorBufferPropertiesEXT.resourceDescriptorBufferAddressSpaceSize )
10292 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorBufferPropertiesEXT.descriptorBufferAddressSpaceSize )
10293 Возвращает seed
```

<a id="sym-1950235"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 10300 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceDescriptorBufferTensorFeaturesARM const & physicalDeviceDescriptorBufferTensorFeaturesARM) const
```

AST · строки 10300–10308

```
10303 Объявляет — std::size_t seed = 0;
10304 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorBufferTensorFeaturesARM.sType )
10305 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorBufferTensorFeaturesARM.pNext )
10306 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorBufferTensorFeaturesARM.descriptorBufferTensorDescriptors )
10307 Возвращает seed
```

<a id="sym-1950236"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 10314 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceDescriptorBufferTensorPropertiesARM const & physicalDeviceDescriptorBufferTensorPropertiesARM) const
```

AST · строки 10314–10324

```
10317 Объявляет — std::size_t seed = 0;
10318 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorBufferTensorPropertiesARM.sType )
10319 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorBufferTensorPropertiesARM.pNext )
10320 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorBufferTensorPropertiesARM.tensorCaptureReplayDescriptorDataSize )
10321 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorBufferTensorPropertiesARM.tensorViewCaptureReplayDescriptorDataSize )
10322 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorBufferTensorPropertiesARM.tensorDescriptorSize )
10323 Возвращает seed
```

<a id="sym-1950237"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 10331 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceDescriptorHeapFeaturesEXT const & physicalDeviceDescriptorHeapFeaturesEXT) const
```

AST · строки 10331–10339

```
10333 Объявляет — std::size_t seed = 0;
10334 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorHeapFeaturesEXT.sType )
10335 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorHeapFeaturesEXT.pNext )
10336 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorHeapFeaturesEXT.descriptorHeap )
10337 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorHeapFeaturesEXT.descriptorHeapCaptureReplay )
10338 Возвращает seed
```

<a id="sym-1950238"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 10346 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceDescriptorHeapPropertiesEXT const & physicalDeviceDescriptorHeapPropertiesEXT) const
```

AST · строки 10346–10371

```
10348 Объявляет — std::size_t seed = 0;
10349 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorHeapPropertiesEXT.sType )
10350 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorHeapPropertiesEXT.pNext )
10351 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorHeapPropertiesEXT.samplerHeapAlignment )
10352 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorHeapPropertiesEXT.resourceHeapAlignment )
10353 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorHeapPropertiesEXT.maxSamplerHeapSize )
10354 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorHeapPropertiesEXT.maxResourceHeapSize )
10355 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorHeapPropertiesEXT.minSamplerHeapReservedRange )
10356 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorHeapPropertiesEXT.minSamplerHeapReservedRangeWithEmbedded )
10357 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorHeapPropertiesEXT.minResourceHeapReservedRange )
10358 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorHeapPropertiesEXT.samplerDescriptorSize )
10359 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorHeapPropertiesEXT.imageDescriptorSize )
10360 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorHeapPropertiesEXT.bufferDescriptorSize )
10361 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorHeapPropertiesEXT.samplerDescriptorAlignment )
10362 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorHeapPropertiesEXT.imageDescriptorAlignment )
10363 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorHeapPropertiesEXT.bufferDescriptorAlignment )
10364 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorHeapPropertiesEXT.maxPushDataSize )
10365 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorHeapPropertiesEXT.imageCaptureReplayOpaqueDataSize )
10366 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorHeapPropertiesEXT.maxDescriptorHeapEmbeddedSamplers )
10367 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorHeapPropertiesEXT.samplerYcbcrConversionCount )
10368 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorHeapPropertiesEXT.sparseDescriptorHeaps )
10369 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorHeapPropertiesEXT.protectedDescriptorHeaps )
10370 Возвращает seed
```

<a id="sym-1950239"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 10377 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceDescriptorHeapTensorPropertiesARM const & physicalDeviceDescriptorHeapTensorPropertiesARM) const
```

AST · строки 10377–10387

```
10380 Объявляет — std::size_t seed = 0;
10381 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorHeapTensorPropertiesARM.sType )
10382 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorHeapTensorPropertiesARM.pNext )
10383 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorHeapTensorPropertiesARM.tensorDescriptorSize )
10384 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorHeapTensorPropertiesARM.tensorDescriptorAlignment )
10385 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorHeapTensorPropertiesARM.tensorCaptureReplayOpaqueDataSize )
10386 Возвращает seed
```

<a id="sym-1950240"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 10394 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceDescriptorIndexingFeatures const & physicalDeviceDescriptorIndexingFeatures) const
```

AST · строки 10394–10420

```
10396 Объявляет — std::size_t seed = 0;
10397 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorIndexingFeatures.sType )
10398 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorIndexingFeatures.pNext )
10399 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorIndexingFeatures.shaderInputAttachmentArrayDynamicIndexing )
10400 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorIndexingFeatures.shaderUniformTexelBufferArrayDynamicIndexing )
10401 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorIndexingFeatures.shaderStorageTexelBufferArrayDynamicIndexing )
10402 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorIndexingFeatures.shaderUniformBufferArrayNonUniformIndexing )
10403 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorIndexingFeatures.shaderSampledImageArrayNonUniformIndexing )
10404 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorIndexingFeatures.shaderStorageBufferArrayNonUniformIndexing )
10405 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorIndexingFeatures.shaderStorageImageArrayNonUniformIndexing )
10406 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorIndexingFeatures.shaderInputAttachmentArrayNonUniformIndexing )
10407 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorIndexingFeatures.shaderUniformTexelBufferArrayNonUniformIndexing )
10408 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorIndexingFeatures.shaderStorageTexelBufferArrayNonUniformIndexing )
10409 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorIndexingFeatures.descriptorBindingUniformBufferUpdateAfterBind )
10410 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorIndexingFeatures.descriptorBindingSampledImageUpdateAfterBind )
10411 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorIndexingFeatures.descriptorBindingStorageImageUpdateAfterBind )
10412 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorIndexingFeatures.descriptorBindingStorageBufferUpdateAfterBind )
10413 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorIndexingFeatures.descriptorBindingUniformTexelBufferUpdateAfterBind )
10414 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorIndexingFeatures.descriptorBindingStorageTexelBufferUpdateAfterBind )
10415 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorIndexingFeatures.descriptorBindingUpdateUnusedWhilePending )
10416 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorIndexingFeatures.descriptorBindingPartiallyBound )
10417 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorIndexingFeatures.descriptorBindingVariableDescriptorCount )
10418 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorIndexingFeatures.runtimeDescriptorArray )
10419 Возвращает seed
```

<a id="sym-1950241"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 10426 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceDescriptorIndexingProperties const & physicalDeviceDescriptorIndexingProperties) const
```

AST · строки 10426–10456

```
10429 Объявляет — std::size_t seed = 0;
10430 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorIndexingProperties.sType )
10431 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorIndexingProperties.pNext )
10432 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorIndexingProperties.maxUpdateAfterBindDescriptorsInAllPools )
10433 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorIndexingProperties.shaderUniformBufferArrayNonUniformIndexingNative )
10434 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorIndexingProperties.shaderSampledImageArrayNonUniformIndexingNative )
10435 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorIndexingProperties.shaderStorageBufferArrayNonUniformIndexingNative )
10436 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorIndexingProperties.shaderStorageImageArrayNonUniformIndexingNative )
10437 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorIndexingProperties.shaderInputAttachmentArrayNonUniformIndexingNative )
10438 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorIndexingProperties.robustBufferAccessUpdateAfterBind )
10439 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorIndexingProperties.quadDivergentImplicitLod )
10440 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorIndexingProperties.maxPerStageDescriptorUpdateAfterBindSamplers )
10441 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorIndexingProperties.maxPerStageDescriptorUpdateAfterBindUniformBuffers )
10442 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorIndexingProperties.maxPerStageDescriptorUpdateAfterBindStorageBuffers )
10443 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorIndexingProperties.maxPerStageDescriptorUpdateAfterBindSampledImages )
10444 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorIndexingProperties.maxPerStageDescriptorUpdateAfterBindStorageImages )
10445 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorIndexingProperties.maxPerStageDescriptorUpdateAfterBindInputAttachments )
10446 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorIndexingProperties.maxPerStageUpdateAfterBindResources )
10447 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorIndexingProperties.maxDescriptorSetUpdateAfterBindSamplers )
10448 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorIndexingProperties.maxDescriptorSetUpdateAfterBindUniformBuffers )
10449 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorIndexingProperties.maxDescriptorSetUpdateAfterBindUniformBuffersDynamic )
10450 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorIndexingProperties.maxDescriptorSetUpdateAfterBindStorageBuffers )
10451 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorIndexingProperties.maxDescriptorSetUpdateAfterBindStorageBuffersDynamic )
10452 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorIndexingProperties.maxDescriptorSetUpdateAfterBindSampledImages )
10453 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorIndexingProperties.maxDescriptorSetUpdateAfterBindStorageImages )
10454 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorIndexingProperties.maxDescriptorSetUpdateAfterBindInputAttachments )
10455 Возвращает seed
```

<a id="sym-1950242"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 10462 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceDescriptorPoolOverallocationFeaturesNV const & physicalDeviceDescriptorPoolOverallocationFeaturesNV) const
```

AST · строки 10462–10470

```
10465 Объявляет — std::size_t seed = 0;
10466 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorPoolOverallocationFeaturesNV.sType )
10467 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorPoolOverallocationFeaturesNV.pNext )
10468 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorPoolOverallocationFeaturesNV.descriptorPoolOverallocation )
10469 Возвращает seed
```

<a id="sym-1950243"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 10477 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceDescriptorSetHostMappingFeaturesVALVE const & physicalDeviceDescriptorSetHostMappingFeaturesVALVE) const
```

AST · строки 10477–10485

```
10480 Объявляет — std::size_t seed = 0;
10481 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorSetHostMappingFeaturesVALVE.sType )
10482 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorSetHostMappingFeaturesVALVE.pNext )
10483 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDescriptorSetHostMappingFeaturesVALVE.descriptorSetHostMapping )
10484 Возвращает seed
```

<a id="sym-1950244"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 10491 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceDeviceGeneratedCommandsComputeFeaturesNV const & physicalDeviceDeviceGeneratedCommandsComputeFeaturesNV) const
```

AST · строки 10491–10501

```
10494 Объявляет — std::size_t seed = 0;
10495 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDeviceGeneratedCommandsComputeFeaturesNV.sType )
10496 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDeviceGeneratedCommandsComputeFeaturesNV.pNext )
10497 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDeviceGeneratedCommandsComputeFeaturesNV.deviceGeneratedCompute )
10498 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDeviceGeneratedCommandsComputeFeaturesNV.deviceGeneratedComputePipelines )
10499 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDeviceGeneratedCommandsComputeFeaturesNV.deviceGeneratedComputeCaptureReplay )
10500 Возвращает seed
```

<a id="sym-1950245"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 10507 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceDeviceGeneratedCommandsFeaturesEXT const & physicalDeviceDeviceGeneratedCommandsFeaturesEXT) const
```

AST · строки 10507–10516

```
10510 Объявляет — std::size_t seed = 0;
10511 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDeviceGeneratedCommandsFeaturesEXT.sType )
10512 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDeviceGeneratedCommandsFeaturesEXT.pNext )
10513 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDeviceGeneratedCommandsFeaturesEXT.deviceGeneratedCommands )
10514 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDeviceGeneratedCommandsFeaturesEXT.dynamicGeneratedPipelineLayout )
10515 Возвращает seed
```

<a id="sym-1950246"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 10522 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceDeviceGeneratedCommandsFeaturesNV const & physicalDeviceDeviceGeneratedCommandsFeaturesNV) const
```

AST · строки 10522–10530

```
10525 Объявляет — std::size_t seed = 0;
10526 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDeviceGeneratedCommandsFeaturesNV.sType )
10527 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDeviceGeneratedCommandsFeaturesNV.pNext )
10528 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDeviceGeneratedCommandsFeaturesNV.deviceGeneratedCommands )
10529 Возвращает seed
```

<a id="sym-1950247"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 10537 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceDeviceGeneratedCommandsPropertiesEXT const & physicalDeviceDeviceGeneratedCommandsPropertiesEXT) const
```

AST · строки 10537–10556

```
10540 Объявляет — std::size_t seed = 0;
10541 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDeviceGeneratedCommandsPropertiesEXT.sType )
10542 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDeviceGeneratedCommandsPropertiesEXT.pNext )
10543 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDeviceGeneratedCommandsPropertiesEXT.maxIndirectPipelineCount )
10544 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDeviceGeneratedCommandsPropertiesEXT.maxIndirectShaderObjectCount )
10545 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDeviceGeneratedCommandsPropertiesEXT.maxIndirectSequenceCount )
10546 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDeviceGeneratedCommandsPropertiesEXT.maxIndirectCommandsTokenCount )
10547 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDeviceGeneratedCommandsPropertiesEXT.maxIndirectCommandsTokenOffset )
10548 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDeviceGeneratedCommandsPropertiesEXT.maxIndirectCommandsIndirectStride )
10549 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDeviceGeneratedCommandsPropertiesEXT.supportedIndirectCommandsInputModes )
10550 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDeviceGeneratedCommandsPropertiesEXT.supportedIndirectCommandsShaderStages )
10551 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDeviceGeneratedCommandsPropertiesEXT.supportedIndirectCommandsShaderStagesPipelineBinding )
10552 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDeviceGeneratedCommandsPropertiesEXT.supportedIndirectCommandsShaderStagesShaderBinding )
10553 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDeviceGeneratedCommandsPropertiesEXT.deviceGeneratedCommandsTransformFeedback )
10554 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDeviceGeneratedCommandsPropertiesEXT.deviceGeneratedCommandsMultiDrawIndirectCount )
10555 Возвращает seed
```

<a id="sym-1950248"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 10562 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceDeviceGeneratedCommandsPropertiesNV const & physicalDeviceDeviceGeneratedCommandsPropertiesNV) const
```

AST · строки 10562–10578

```
10565 Объявляет — std::size_t seed = 0;
10566 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDeviceGeneratedCommandsPropertiesNV.sType )
10567 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDeviceGeneratedCommandsPropertiesNV.pNext )
10568 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDeviceGeneratedCommandsPropertiesNV.maxGraphicsShaderGroupCount )
10569 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDeviceGeneratedCommandsPropertiesNV.maxIndirectSequenceCount )
10570 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDeviceGeneratedCommandsPropertiesNV.maxIndirectCommandsTokenCount )
10571 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDeviceGeneratedCommandsPropertiesNV.maxIndirectCommandsStreamCount )
10572 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDeviceGeneratedCommandsPropertiesNV.maxIndirectCommandsTokenOffset )
10573 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDeviceGeneratedCommandsPropertiesNV.maxIndirectCommandsStreamStride )
10574 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDeviceGeneratedCommandsPropertiesNV.minSequencesCountBufferOffsetAlignment )
10575 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDeviceGeneratedCommandsPropertiesNV.minSequencesIndexBufferOffsetAlignment )
10576 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDeviceGeneratedCommandsPropertiesNV.minIndirectCommandsBufferOffsetAlignment )
10577 Возвращает seed
```

<a id="sym-1950249"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 10584 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceDeviceMemoryReportFeaturesEXT const & physicalDeviceDeviceMemoryReportFeaturesEXT) const
```

AST · строки 10584–10592

```
10587 Объявляет — std::size_t seed = 0;
10588 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDeviceMemoryReportFeaturesEXT.sType )
10589 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDeviceMemoryReportFeaturesEXT.pNext )
10590 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDeviceMemoryReportFeaturesEXT.deviceMemoryReport )
10591 Возвращает seed
```

<a id="sym-1950250"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 10599 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceDiagnosticsConfigFeaturesNV const & physicalDeviceDiagnosticsConfigFeaturesNV) const
```

AST · строки 10599–10606

```
10601 Объявляет — std::size_t seed = 0;
10602 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDiagnosticsConfigFeaturesNV.sType )
10603 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDiagnosticsConfigFeaturesNV.pNext )
10604 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDiagnosticsConfigFeaturesNV.diagnosticsConfig )
10605 Возвращает seed
```

<a id="sym-1950251"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 10612 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceDiscardRectanglePropertiesEXT const & physicalDeviceDiscardRectanglePropertiesEXT) const
```

AST · строки 10612–10620

```
10615 Объявляет — std::size_t seed = 0;
10616 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDiscardRectanglePropertiesEXT.sType )
10617 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDiscardRectanglePropertiesEXT.pNext )
10618 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDiscardRectanglePropertiesEXT.maxDiscardRectangles )
10619 Возвращает seed
```

<a id="sym-1950252"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 10627 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceDisplacementMicromapFeaturesNV const & physicalDeviceDisplacementMicromapFeaturesNV) const
```

AST · строки 10627–10635

```
10630 Объявляет — std::size_t seed = 0;
10631 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDisplacementMicromapFeaturesNV.sType )
10632 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDisplacementMicromapFeaturesNV.pNext )
10633 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDisplacementMicromapFeaturesNV.displacementMicromap )
10634 Возвращает seed
```

<a id="sym-1950253"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 10643 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceDisplacementMicromapPropertiesNV const & physicalDeviceDisplacementMicromapPropertiesNV) const
```

AST · строки 10643–10651

```
10646 Объявляет — std::size_t seed = 0;
10647 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDisplacementMicromapPropertiesNV.sType )
10648 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDisplacementMicromapPropertiesNV.pNext )
10649 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDisplacementMicromapPropertiesNV.maxDisplacementMicromapSubdivisionLevel )
10650 Возвращает seed
```

<a id="sym-1950254"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 10658 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceDriverProperties const & physicalDeviceDriverProperties) const
```

AST · строки 10658–10674

```
10660 Объявляет — std::size_t seed = 0;
10661 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDriverProperties.sType )
10662 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDriverProperties.pNext )
10663 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDriverProperties.driverID )
10664 Цикл — for ( size_t i = 0; i < VK_MAX_DRIVER_NAME_SIZE; ++i )
10666   Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDriverProperties.driverName[i] )
10668 Цикл — for ( size_t i = 0; i < VK_MAX_DRIVER_INFO_SIZE; ++i )
10670   Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDriverProperties.driverInfo[i] )
10672 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDriverProperties.conformanceVersion )
10673 Возвращает seed
```

<a id="sym-1950255"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 10680 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceDrmPropertiesEXT const & physicalDeviceDrmPropertiesEXT) const
```

AST · строки 10680–10692

```
10682 Объявляет — std::size_t seed = 0;
10683 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDrmPropertiesEXT.sType )
10684 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDrmPropertiesEXT.pNext )
10685 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDrmPropertiesEXT.hasPrimary )
10686 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDrmPropertiesEXT.hasRender )
10687 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDrmPropertiesEXT.primaryMajor )
10688 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDrmPropertiesEXT.primaryMinor )
10689 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDrmPropertiesEXT.renderMajor )
10690 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDrmPropertiesEXT.renderMinor )
10691 Возвращает seed
```

<a id="sym-1950256"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 10699 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceDynamicRenderingFeatures const & physicalDeviceDynamicRenderingFeatures) const
```

AST · строки 10699–10706

```
10701 Объявляет — std::size_t seed = 0;
10702 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDynamicRenderingFeatures.sType )
10703 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDynamicRenderingFeatures.pNext )
10704 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDynamicRenderingFeatures.dynamicRendering )
10705 Возвращает seed
```

<a id="sym-1950257"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 10712 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceDynamicRenderingLocalReadFeatures const & physicalDeviceDynamicRenderingLocalReadFeatures) const
```

AST · строки 10712–10720

```
10715 Объявляет — std::size_t seed = 0;
10716 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDynamicRenderingLocalReadFeatures.sType )
10717 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDynamicRenderingLocalReadFeatures.pNext )
10718 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDynamicRenderingLocalReadFeatures.dynamicRenderingLocalRead )
10719 Возвращает seed
```

<a id="sym-1950258"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 10726 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceDynamicRenderingUnusedAttachmentsFeaturesEXT const & physicalDeviceDynamicRenderingUnusedAttachmentsFeaturesEXT) const
```

AST · строки 10726–10734

```
10729 Объявляет — std::size_t seed = 0;
10730 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDynamicRenderingUnusedAttachmentsFeaturesEXT.sType )
10731 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDynamicRenderingUnusedAttachmentsFeaturesEXT.pNext )
10732 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceDynamicRenderingUnusedAttachmentsFeaturesEXT.dynamicRenderingUnusedAttachments )
10733 Возвращает seed
```

<a id="sym-1950259"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 10741 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceExclusiveScissorFeaturesNV const & physicalDeviceExclusiveScissorFeaturesNV) const
```

AST · строки 10741–10748

```
10743 Объявляет — std::size_t seed = 0;
10744 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceExclusiveScissorFeaturesNV.sType )
10745 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceExclusiveScissorFeaturesNV.pNext )
10746 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceExclusiveScissorFeaturesNV.exclusiveScissor )
10747 Возвращает seed
```

<a id="sym-1950260"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 10754 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceExtendedDynamicState2FeaturesEXT const & physicalDeviceExtendedDynamicState2FeaturesEXT) const
```

AST · строки 10754–10764

```
10757 Объявляет — std::size_t seed = 0;
10758 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceExtendedDynamicState2FeaturesEXT.sType )
10759 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceExtendedDynamicState2FeaturesEXT.pNext )
10760 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceExtendedDynamicState2FeaturesEXT.extendedDynamicState2 )
10761 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceExtendedDynamicState2FeaturesEXT.extendedDynamicState2LogicOp )
10762 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceExtendedDynamicState2FeaturesEXT.extendedDynamicState2PatchControlPoints )
10763 Возвращает seed
```

<a id="sym-1950261"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 10770 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceExtendedDynamicState3FeaturesEXT const & physicalDeviceExtendedDynamicState3FeaturesEXT) const
```

AST · строки 10770–10808

```
10773 Объявляет — std::size_t seed = 0;
10774 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceExtendedDynamicState3FeaturesEXT.sType )
10775 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceExtendedDynamicState3FeaturesEXT.pNext )
10776 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceExtendedDynamicState3FeaturesEXT.extendedDynamicState3TessellationDomainOrigin )
10777 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceExtendedDynamicState3FeaturesEXT.extendedDynamicState3DepthClampEnable )
10778 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceExtendedDynamicState3FeaturesEXT.extendedDynamicState3PolygonMode )
10779 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceExtendedDynamicState3FeaturesEXT.extendedDynamicState3RasterizationSamples )
10780 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceExtendedDynamicState3FeaturesEXT.extendedDynamicState3SampleMask )
10781 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceExtendedDynamicState3FeaturesEXT.extendedDynamicState3AlphaToCoverageEnable )
10782 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceExtendedDynamicState3FeaturesEXT.extendedDynamicState3AlphaToOneEnable )
10783 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceExtendedDynamicState3FeaturesEXT.extendedDynamicState3LogicOpEnable )
10784 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceExtendedDynamicState3FeaturesEXT.extendedDynamicState3ColorBlendEnable )
10785 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceExtendedDynamicState3FeaturesEXT.extendedDynamicState3ColorBlendEquation )
10786 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceExtendedDynamicState3FeaturesEXT.extendedDynamicState3ColorWriteMask )
10787 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceExtendedDynamicState3FeaturesEXT.extendedDynamicState3RasterizationStream )
10788 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceExtendedDynamicState3FeaturesEXT.extendedDynamicState3ConservativeRasterizationMode )
10789 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceExtendedDynamicState3FeaturesEXT.extendedDynamicState3ExtraPrimitiveOverestimationSize )
10790 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceExtendedDynamicState3FeaturesEXT.extendedDynamicState3DepthClipEnable )
10791 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceExtendedDynamicState3FeaturesEXT.extendedDynamicState3SampleLocationsEnable )
10792 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceExtendedDynamicState3FeaturesEXT.extendedDynamicState3ColorBlendAdvanced )
10793 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceExtendedDynamicState3FeaturesEXT.extendedDynamicState3ProvokingVertexMode )
10794 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceExtendedDynamicState3FeaturesEXT.extendedDynamicState3LineRasterizationMode )
10795 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceExtendedDynamicState3FeaturesEXT.extendedDynamicState3LineStippleEnable )
10796 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceExtendedDynamicState3FeaturesEXT.extendedDynamicState3DepthClipNegativeOneToOne )
10797 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceExtendedDynamicState3FeaturesEXT.extendedDynamicState3ViewportWScalingEnable )
10798 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceExtendedDynamicState3FeaturesEXT.extendedDynamicState3ViewportSwizzle )
10799 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceExtendedDynamicState3FeaturesEXT.extendedDynamicState3CoverageToColorEnable )
10800 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceExtendedDynamicState3FeaturesEXT.extendedDynamicState3CoverageToColorLocation )
10801 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceExtendedDynamicState3FeaturesEXT.extendedDynamicState3CoverageModulationMode )
10802 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceExtendedDynamicState3FeaturesEXT.extendedDynamicState3CoverageModulationTableEnable )
10803 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceExtendedDynamicState3FeaturesEXT.extendedDynamicState3CoverageModulationTable )
10804 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceExtendedDynamicState3FeaturesEXT.extendedDynamicState3CoverageReductionMode )
10805 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceExtendedDynamicState3FeaturesEXT.extendedDynamicState3RepresentativeFragmentTestEnable )
10806 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceExtendedDynamicState3FeaturesEXT.extendedDynamicState3ShadingRateImageEnable )
10807 Возвращает seed
```

<a id="sym-1950262"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 10814 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceExtendedDynamicState3PropertiesEXT const & physicalDeviceExtendedDynamicState3PropertiesEXT) const
```

AST · строки 10814–10822

```
10817 Объявляет — std::size_t seed = 0;
10818 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceExtendedDynamicState3PropertiesEXT.sType )
10819 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceExtendedDynamicState3PropertiesEXT.pNext )
10820 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceExtendedDynamicState3PropertiesEXT.dynamicPrimitiveTopologyUnrestricted )
10821 Возвращает seed
```

<a id="sym-1950263"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 10828 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceExtendedDynamicStateFeaturesEXT const & physicalDeviceExtendedDynamicStateFeaturesEXT) const
```

AST · строки 10828–10836

```
10831 Объявляет — std::size_t seed = 0;
10832 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceExtendedDynamicStateFeaturesEXT.sType )
10833 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceExtendedDynamicStateFeaturesEXT.pNext )
10834 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceExtendedDynamicStateFeaturesEXT.extendedDynamicState )
10835 Возвращает seed
```

<a id="sym-1950264"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 10843 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceExtendedSparseAddressSpaceFeaturesNV const & physicalDeviceExtendedSparseAddressSpaceFeaturesNV) const
```

AST · строки 10843–10851

```
10846 Объявляет — std::size_t seed = 0;
10847 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceExtendedSparseAddressSpaceFeaturesNV.sType )
10848 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceExtendedSparseAddressSpaceFeaturesNV.pNext )
10849 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceExtendedSparseAddressSpaceFeaturesNV.extendedSparseAddressSpace )
10850 Возвращает seed
```

<a id="sym-1950265"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 10857 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceExtendedSparseAddressSpacePropertiesNV const & physicalDeviceExtendedSparseAddressSpacePropertiesNV) const
```

AST · строки 10857–10867

```
10860 Объявляет — std::size_t seed = 0;
10861 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceExtendedSparseAddressSpacePropertiesNV.sType )
10862 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceExtendedSparseAddressSpacePropertiesNV.pNext )
10863 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceExtendedSparseAddressSpacePropertiesNV.extendedSparseAddressSpaceSize )
10864 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceExtendedSparseAddressSpacePropertiesNV.extendedSparseImageUsageFlags )
10865 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceExtendedSparseAddressSpacePropertiesNV.extendedSparseBufferUsageFlags )
10866 Возвращает seed
```

<a id="sym-1950266"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 10873 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceExternalBufferInfo const & physicalDeviceExternalBufferInfo) const
```

AST · строки 10873–10882

```
10875 Объявляет — std::size_t seed = 0;
10876 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceExternalBufferInfo.sType )
10877 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceExternalBufferInfo.pNext )
10878 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceExternalBufferInfo.flags )
10879 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceExternalBufferInfo.usage )
10880 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceExternalBufferInfo.handleType )
10881 Возвращает seed
```

<a id="sym-1950267"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 10888 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceExternalComputeQueuePropertiesNV const & physicalDeviceExternalComputeQueuePropertiesNV) const
```

AST · строки 10888–10897

```
10891 Объявляет — std::size_t seed = 0;
10892 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceExternalComputeQueuePropertiesNV.sType )
10893 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceExternalComputeQueuePropertiesNV.pNext )
10894 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceExternalComputeQueuePropertiesNV.externalDataSize )
10895 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceExternalComputeQueuePropertiesNV.maxExternalQueues )
10896 Возвращает seed
```

<a id="sym-1950268"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 10903 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceExternalFenceInfo const & physicalDeviceExternalFenceInfo) const
```

AST · строки 10903–10910

```
10905 Объявляет — std::size_t seed = 0;
10906 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceExternalFenceInfo.sType )
10907 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceExternalFenceInfo.pNext )
10908 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceExternalFenceInfo.handleType )
10909 Возвращает seed
```

<a id="sym-1950269"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 10918 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceExternalFormatResolveFeaturesANDROID const & physicalDeviceExternalFormatResolveFeaturesANDROID) const
```

AST · строки 10918–10926

```
10921 Объявляет — std::size_t seed = 0;
10922 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceExternalFormatResolveFeaturesANDROID.sType )
10923 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceExternalFormatResolveFeaturesANDROID.pNext )
10924 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceExternalFormatResolveFeaturesANDROID.externalFormatResolve )
10925 Возвращает seed
```

<a id="sym-1950270"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 10934 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceExternalFormatResolvePropertiesANDROID const & physicalDeviceExternalFormatResolvePropertiesANDROID) const
```

AST · строки 10934–10944

```
10937 Объявляет — std::size_t seed = 0;
10938 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceExternalFormatResolvePropertiesANDROID.sType )
10939 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceExternalFormatResolvePropertiesANDROID.pNext )
10940 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceExternalFormatResolvePropertiesANDROID.nullColorAttachmentWithExternalFormatResolve )
10941 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceExternalFormatResolvePropertiesANDROID.externalFormatResolveChromaOffsetX )
10942 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceExternalFormatResolvePropertiesANDROID.externalFormatResolveChromaOffsetY )
10943 Возвращает seed
```

<a id="sym-1950271"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 10952 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceExternalImageFormatInfo const & physicalDeviceExternalImageFormatInfo) const
```

AST · строки 10952–10959

```
10954 Объявляет — std::size_t seed = 0;
10955 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceExternalImageFormatInfo.sType )
10956 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceExternalImageFormatInfo.pNext )
10957 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceExternalImageFormatInfo.handleType )
10958 Возвращает seed
```

<a id="sym-1950272"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 10965 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceExternalMemoryHostPropertiesEXT const & physicalDeviceExternalMemoryHostPropertiesEXT) const
```

AST · строки 10965–10973

```
10968 Объявляет — std::size_t seed = 0;
10969 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceExternalMemoryHostPropertiesEXT.sType )
10970 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceExternalMemoryHostPropertiesEXT.pNext )
10971 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceExternalMemoryHostPropertiesEXT.minImportedHostPointerAlignment )
10972 Возвращает seed
```

<a id="sym-1950273"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 10979 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceExternalMemoryRDMAFeaturesNV const & physicalDeviceExternalMemoryRDMAFeaturesNV) const
```

AST · строки 10979–10987

```
10982 Объявляет — std::size_t seed = 0;
10983 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceExternalMemoryRDMAFeaturesNV.sType )
10984 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceExternalMemoryRDMAFeaturesNV.pNext )
10985 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceExternalMemoryRDMAFeaturesNV.externalMemoryRDMA )
10986 Возвращает seed
```

<a id="sym-1950274"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 10995 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceExternalMemoryScreenBufferFeaturesQNX const & physicalDeviceExternalMemoryScreenBufferFeaturesQNX) const
```

AST · строки 10995–11003

```
10998 Объявляет — std::size_t seed = 0;
10999 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceExternalMemoryScreenBufferFeaturesQNX.sType )
11000 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceExternalMemoryScreenBufferFeaturesQNX.pNext )
11001 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceExternalMemoryScreenBufferFeaturesQNX.screenBufferImport )
11002 Возвращает seed
```

<a id="sym-1950275"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 11010 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceExternalSemaphoreInfo const & physicalDeviceExternalSemaphoreInfo) const
```

AST · строки 11010–11017

```
11012 Объявляет — std::size_t seed = 0;
11013 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceExternalSemaphoreInfo.sType )
11014 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceExternalSemaphoreInfo.pNext )
11015 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceExternalSemaphoreInfo.handleType )
11016 Возвращает seed
```

<a id="sym-1950276"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 11023 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceExternalTensorInfoARM const & physicalDeviceExternalTensorInfoARM) const
```

AST · строки 11023–11032

```
11025 Объявляет — std::size_t seed = 0;
11026 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceExternalTensorInfoARM.sType )
11027 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceExternalTensorInfoARM.pNext )
11028 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceExternalTensorInfoARM.flags )
11029 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceExternalTensorInfoARM.pDescription )
11030 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceExternalTensorInfoARM.handleType )
11031 Возвращает seed
```

<a id="sym-1950277"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 11038 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceFaultFeaturesEXT const & physicalDeviceFaultFeaturesEXT) const
```

AST · строки 11038–11046

```
11040 Объявляет — std::size_t seed = 0;
11041 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceFaultFeaturesEXT.sType )
11042 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceFaultFeaturesEXT.pNext )
11043 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceFaultFeaturesEXT.deviceFault )
11044 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceFaultFeaturesEXT.deviceFaultVendorBinary )
11045 Возвращает seed
```

<a id="sym-1950278"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 11052 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceFeatures2 const & physicalDeviceFeatures2) const
```

AST · строки 11052–11059

```
11054 Объявляет — std::size_t seed = 0;
11055 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceFeatures2.sType )
11056 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceFeatures2.pNext )
11057 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceFeatures2.features )
11058 Возвращает seed
```

<a id="sym-1950279"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 11066 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceFloatControlsProperties const & physicalDeviceFloatControlsProperties) const
```

AST · строки 11066–11089

```
11068 Объявляет — std::size_t seed = 0;
11069 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceFloatControlsProperties.sType )
11070 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceFloatControlsProperties.pNext )
11071 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceFloatControlsProperties.denormBehaviorIndependence )
11072 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceFloatControlsProperties.roundingModeIndependence )
11073 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceFloatControlsProperties.shaderSignedZeroInfNanPreserveFloat16 )
11074 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceFloatControlsProperties.shaderSignedZeroInfNanPreserveFloat32 )
11075 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceFloatControlsProperties.shaderSignedZeroInfNanPreserveFloat64 )
11076 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceFloatControlsProperties.shaderDenormPreserveFloat16 )
11077 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceFloatControlsProperties.shaderDenormPreserveFloat32 )
11078 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceFloatControlsProperties.shaderDenormPreserveFloat64 )
11079 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceFloatControlsProperties.shaderDenormFlushToZeroFloat16 )
11080 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceFloatControlsProperties.shaderDenormFlushToZeroFloat32 )
11081 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceFloatControlsProperties.shaderDenormFlushToZeroFloat64 )
11082 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceFloatControlsProperties.shaderRoundingModeRTEFloat16 )
11083 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceFloatControlsProperties.shaderRoundingModeRTEFloat32 )
11084 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceFloatControlsProperties.shaderRoundingModeRTEFloat64 )
11085 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceFloatControlsProperties.shaderRoundingModeRTZFloat16 )
11086 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceFloatControlsProperties.shaderRoundingModeRTZFloat32 )
11087 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceFloatControlsProperties.shaderRoundingModeRTZFloat64 )
11088 Возвращает seed
```

<a id="sym-1950280"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 11095 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceFormatPackFeaturesARM const & physicalDeviceFormatPackFeaturesARM) const
```

AST · строки 11095–11102

```
11097 Объявляет — std::size_t seed = 0;
11098 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceFormatPackFeaturesARM.sType )
11099 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceFormatPackFeaturesARM.pNext )
11100 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceFormatPackFeaturesARM.formatPack )
11101 Возвращает seed
```

<a id="sym-1950281"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 11108 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceFragmentDensityMap2FeaturesEXT const & physicalDeviceFragmentDensityMap2FeaturesEXT) const
```

AST · строки 11108–11116

```
11111 Объявляет — std::size_t seed = 0;
11112 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceFragmentDensityMap2FeaturesEXT.sType )
11113 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceFragmentDensityMap2FeaturesEXT.pNext )
11114 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceFragmentDensityMap2FeaturesEXT.fragmentDensityMapDeferred )
11115 Возвращает seed
```

<a id="sym-1950282"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 11122 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceFragmentDensityMap2PropertiesEXT const & physicalDeviceFragmentDensityMap2PropertiesEXT) const
```

AST · строки 11122–11133

```
11125 Объявляет — std::size_t seed = 0;
11126 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceFragmentDensityMap2PropertiesEXT.sType )
11127 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceFragmentDensityMap2PropertiesEXT.pNext )
11128 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceFragmentDensityMap2PropertiesEXT.subsampledLoads )
11129 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceFragmentDensityMap2PropertiesEXT.subsampledCoarseReconstructionEarlyAccess )
11130 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceFragmentDensityMap2PropertiesEXT.maxSubsampledArrayLayers )
11131 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceFragmentDensityMap2PropertiesEXT.maxDescriptorSetSubsampledSamplers )
11132 Возвращает seed
```

<a id="sym-1950283"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 11139 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceFragmentDensityMapFeaturesEXT const & physicalDeviceFragmentDensityMapFeaturesEXT) const
```

AST · строки 11139–11149

```
11142 Объявляет — std::size_t seed = 0;
11143 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceFragmentDensityMapFeaturesEXT.sType )
11144 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceFragmentDensityMapFeaturesEXT.pNext )
11145 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceFragmentDensityMapFeaturesEXT.fragmentDensityMap )
11146 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceFragmentDensityMapFeaturesEXT.fragmentDensityMapDynamic )
11147 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceFragmentDensityMapFeaturesEXT.fragmentDensityMapNonSubsampledImages )
11148 Возвращает seed
```

<a id="sym-1950284"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 11155 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceFragmentDensityMapLayeredFeaturesVALVE const & physicalDeviceFragmentDensityMapLayeredFeaturesVALVE) const
```

AST · строки 11155–11163

```
11158 Объявляет — std::size_t seed = 0;
11159 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceFragmentDensityMapLayeredFeaturesVALVE.sType )
11160 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceFragmentDensityMapLayeredFeaturesVALVE.pNext )
11161 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceFragmentDensityMapLayeredFeaturesVALVE.fragmentDensityMapLayered )
11162 Возвращает seed
```

<a id="sym-1950285"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 11169 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceFragmentDensityMapLayeredPropertiesVALVE const & physicalDeviceFragmentDensityMapLayeredPropertiesVALVE) const
```

AST · строки 11169–11177

```
11172 Объявляет — std::size_t seed = 0;
11173 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceFragmentDensityMapLayeredPropertiesVALVE.sType )
11174 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceFragmentDensityMapLayeredPropertiesVALVE.pNext )
11175 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceFragmentDensityMapLayeredPropertiesVALVE.maxFragmentDensityMapLayers )
11176 Возвращает seed
```

<a id="sym-1950286"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 11183 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceFragmentDensityMapOffsetFeaturesEXT const & physicalDeviceFragmentDensityMapOffsetFeaturesEXT) const
```

AST · строки 11183–11191

```
11186 Объявляет — std::size_t seed = 0;
11187 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceFragmentDensityMapOffsetFeaturesEXT.sType )
11188 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceFragmentDensityMapOffsetFeaturesEXT.pNext )
11189 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceFragmentDensityMapOffsetFeaturesEXT.fragmentDensityMapOffset )
11190 Возвращает seed
```

<a id="sym-1950287"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 11198 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceFragmentDensityMapOffsetPropertiesEXT const & physicalDeviceFragmentDensityMapOffsetPropertiesEXT) const
```

AST · строки 11198–11206

```
11201 Объявляет — std::size_t seed = 0;
11202 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceFragmentDensityMapOffsetPropertiesEXT.sType )
11203 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceFragmentDensityMapOffsetPropertiesEXT.pNext )
11204 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceFragmentDensityMapOffsetPropertiesEXT.fragmentDensityOffsetGranularity )
11205 Возвращает seed
```

<a id="sym-1950288"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 11212 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceFragmentDensityMapPropertiesEXT const & physicalDeviceFragmentDensityMapPropertiesEXT) const
```

AST · строки 11212–11222

```
11215 Объявляет — std::size_t seed = 0;
11216 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceFragmentDensityMapPropertiesEXT.sType )
11217 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceFragmentDensityMapPropertiesEXT.pNext )
11218 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceFragmentDensityMapPropertiesEXT.minFragmentDensityTexelSize )
11219 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceFragmentDensityMapPropertiesEXT.maxFragmentDensityTexelSize )
11220 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceFragmentDensityMapPropertiesEXT.fragmentDensityInvocations )
11221 Возвращает seed
```

<a id="sym-1950289"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 11229 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceFragmentShaderBarycentricFeaturesKHR const & physicalDeviceFragmentShaderBarycentricFeaturesKHR) const
```

AST · строки 11229–11237

```
11232 Объявляет — std::size_t seed = 0;
11233 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceFragmentShaderBarycentricFeaturesKHR.sType )
11234 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceFragmentShaderBarycentricFeaturesKHR.pNext )
11235 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceFragmentShaderBarycentricFeaturesKHR.fragmentShaderBarycentric )
11236 Возвращает seed
```

<a id="sym-1950290"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 11243 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceFragmentShaderBarycentricPropertiesKHR const & physicalDeviceFragmentShaderBarycentricPropertiesKHR) const
```

AST · строки 11243–11251

```
11246 Объявляет — std::size_t seed = 0;
11247 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceFragmentShaderBarycentricPropertiesKHR.sType )
11248 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceFragmentShaderBarycentricPropertiesKHR.pNext )
11249 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceFragmentShaderBarycentricPropertiesKHR.triStripVertexOrderIndependentOfProvokingVertex )
11250 Возвращает seed
```

<a id="sym-1950291"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 11257 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceFragmentShaderInterlockFeaturesEXT const & physicalDeviceFragmentShaderInterlockFeaturesEXT) const
```

AST · строки 11257–11267

```
11260 Объявляет — std::size_t seed = 0;
11261 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceFragmentShaderInterlockFeaturesEXT.sType )
11262 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceFragmentShaderInterlockFeaturesEXT.pNext )
11263 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceFragmentShaderInterlockFeaturesEXT.fragmentShaderSampleInterlock )
11264 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceFragmentShaderInterlockFeaturesEXT.fragmentShaderPixelInterlock )
11265 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceFragmentShaderInterlockFeaturesEXT.fragmentShaderShadingRateInterlock )
11266 Возвращает seed
```

<a id="sym-1950292"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 11273 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceFragmentShadingRateEnumsFeaturesNV const & physicalDeviceFragmentShadingRateEnumsFeaturesNV) const
```

AST · строки 11273–11283

```
11276 Объявляет — std::size_t seed = 0;
11277 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceFragmentShadingRateEnumsFeaturesNV.sType )
11278 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceFragmentShadingRateEnumsFeaturesNV.pNext )
11279 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceFragmentShadingRateEnumsFeaturesNV.fragmentShadingRateEnums )
11280 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceFragmentShadingRateEnumsFeaturesNV.supersampleFragmentShadingRates )
11281 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceFragmentShadingRateEnumsFeaturesNV.noInvocationFragmentShadingRates )
11282 Возвращает seed
```

<a id="sym-1950293"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 11290 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceFragmentShadingRateEnumsPropertiesNV const & physicalDeviceFragmentShadingRateEnumsPropertiesNV) const
```

AST · строки 11290–11298

```
11293 Объявляет — std::size_t seed = 0;
11294 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceFragmentShadingRateEnumsPropertiesNV.sType )
11295 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceFragmentShadingRateEnumsPropertiesNV.pNext )
11296 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceFragmentShadingRateEnumsPropertiesNV.maxFragmentShadingRateInvocationCount )
11297 Возвращает seed
```

<a id="sym-1950294"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 11304 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceFragmentShadingRateFeaturesKHR const & physicalDeviceFragmentShadingRateFeaturesKHR) const
```

AST · строки 11304–11314

```
11307 Объявляет — std::size_t seed = 0;
11308 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceFragmentShadingRateFeaturesKHR.sType )
11309 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceFragmentShadingRateFeaturesKHR.pNext )
11310 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceFragmentShadingRateFeaturesKHR.pipelineFragmentShadingRate )
11311 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceFragmentShadingRateFeaturesKHR.primitiveFragmentShadingRate )
11312 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceFragmentShadingRateFeaturesKHR.attachmentFragmentShadingRate )
11313 Возвращает seed
```

<a id="sym-1950295"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 11320 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceFragmentShadingRateKHR const & physicalDeviceFragmentShadingRateKHR) const
```

AST · строки 11320–11328

```
11322 Объявляет — std::size_t seed = 0;
11323 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceFragmentShadingRateKHR.sType )
11324 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceFragmentShadingRateKHR.pNext )
11325 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceFragmentShadingRateKHR.sampleCounts )
11326 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceFragmentShadingRateKHR.fragmentSize )
11327 Возвращает seed
```

<a id="sym-1950296"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 11334 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceFragmentShadingRatePropertiesKHR const & physicalDeviceFragmentShadingRatePropertiesKHR) const
```

AST · строки 11334–11358

```
11337 Объявляет — std::size_t seed = 0;
11338 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceFragmentShadingRatePropertiesKHR.sType )
11339 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceFragmentShadingRatePropertiesKHR.pNext )
11340 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceFragmentShadingRatePropertiesKHR.minFragmentShadingRateAttachmentTexelSize )
11341 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceFragmentShadingRatePropertiesKHR.maxFragmentShadingRateAttachmentTexelSize )
11342 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceFragmentShadingRatePropertiesKHR.maxFragmentShadingRateAttachmentTexelSizeAspectRatio )
11343 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceFragmentShadingRatePropertiesKHR.primitiveFragmentShadingRateWithMultipleViewports )
11344 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceFragmentShadingRatePropertiesKHR.layeredShadingRateAttachments )
11345 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceFragmentShadingRatePropertiesKHR.fragmentShadingRateNonTrivialCombinerOps )
11346 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceFragmentShadingRatePropertiesKHR.maxFragmentSize )
11347 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceFragmentShadingRatePropertiesKHR.maxFragmentSizeAspectRatio )
11348 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceFragmentShadingRatePropertiesKHR.maxFragmentShadingRateCoverageSamples )
11349 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceFragmentShadingRatePropertiesKHR.maxFragmentShadingRateRasterizationSamples )
11350 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceFragmentShadingRatePropertiesKHR.fragmentShadingRateWithShaderDepthStencilWrites )
11351 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceFragmentShadingRatePropertiesKHR.fragmentShadingRateWithSampleMask )
11352 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceFragmentShadingRatePropertiesKHR.fragmentShadingRateWithShaderSampleMask )
11353 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceFragmentShadingRatePropertiesKHR.fragmentShadingRateWithConservativeRasterization )
11354 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceFragmentShadingRatePropertiesKHR.fragmentShadingRateWithFragmentShaderInterlock )
11355 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceFragmentShadingRatePropertiesKHR.fragmentShadingRateWithCustomSampleLocations )
11356 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceFragmentShadingRatePropertiesKHR.fragmentShadingRateStrictMultiplyCombiner )
11357 Возвращает seed
```

<a id="sym-1950297"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 11365 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceFrameBoundaryFeaturesEXT const & physicalDeviceFrameBoundaryFeaturesEXT) const
```

AST · строки 11365–11372

```
11367 Объявляет — std::size_t seed = 0;
11368 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceFrameBoundaryFeaturesEXT.sType )
11369 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceFrameBoundaryFeaturesEXT.pNext )
11370 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceFrameBoundaryFeaturesEXT.frameBoundary )
11371 Возвращает seed
```

<a id="sym-1950298"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 11379 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceGlobalPriorityQueryFeatures const & physicalDeviceGlobalPriorityQueryFeatures) const
```

AST · строки 11379–11386

```
11381 Объявляет — std::size_t seed = 0;
11382 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceGlobalPriorityQueryFeatures.sType )
11383 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceGlobalPriorityQueryFeatures.pNext )
11384 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceGlobalPriorityQueryFeatures.globalPriorityQuery )
11385 Возвращает seed
```

<a id="sym-1950299"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 11392 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceGraphicsPipelineLibraryFeaturesEXT const & physicalDeviceGraphicsPipelineLibraryFeaturesEXT) const
```

AST · строки 11392–11400

```
11395 Объявляет — std::size_t seed = 0;
11396 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceGraphicsPipelineLibraryFeaturesEXT.sType )
11397 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceGraphicsPipelineLibraryFeaturesEXT.pNext )
11398 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceGraphicsPipelineLibraryFeaturesEXT.graphicsPipelineLibrary )
11399 Возвращает seed
```

<a id="sym-1950300"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 11407 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceGraphicsPipelineLibraryPropertiesEXT const & physicalDeviceGraphicsPipelineLibraryPropertiesEXT) const
```

AST · строки 11407–11416

```
11410 Объявляет — std::size_t seed = 0;
11411 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceGraphicsPipelineLibraryPropertiesEXT.sType )
11412 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceGraphicsPipelineLibraryPropertiesEXT.pNext )
11413 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceGraphicsPipelineLibraryPropertiesEXT.graphicsPipelineLibraryFastLinking )
11414 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceGraphicsPipelineLibraryPropertiesEXT.graphicsPipelineLibraryIndependentInterpolationDecoration )
11415 Возвращает seed
```

<a id="sym-1950301"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 11422 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceGroupProperties const & physicalDeviceGroupProperties) const
```

AST · строки 11422–11434

```
11424 Объявляет — std::size_t seed = 0;
11425 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceGroupProperties.sType )
11426 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceGroupProperties.pNext )
11427 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceGroupProperties.physicalDeviceCount )
11428 Цикл — for ( size_t i = 0; i < VK_MAX_DEVICE_GROUP_SIZE; ++i )
11430   Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceGroupProperties.physicalDevices[i] )
11432 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceGroupProperties.subsetAllocation )
11433 Возвращает seed
```

<a id="sym-1950302"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 11440 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceHdrVividFeaturesHUAWEI const & physicalDeviceHdrVividFeaturesHUAWEI) const
```

AST · строки 11440–11447

```
11442 Объявляет — std::size_t seed = 0;
11443 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceHdrVividFeaturesHUAWEI.sType )
11444 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceHdrVividFeaturesHUAWEI.pNext )
11445 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceHdrVividFeaturesHUAWEI.hdrVivid )
11446 Возвращает seed
```

<a id="sym-1950303"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 11453 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceHostImageCopyFeatures const & physicalDeviceHostImageCopyFeatures) const
```

AST · строки 11453–11460

```
11455 Объявляет — std::size_t seed = 0;
11456 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceHostImageCopyFeatures.sType )
11457 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceHostImageCopyFeatures.pNext )
11458 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceHostImageCopyFeatures.hostImageCopy )
11459 Возвращает seed
```

<a id="sym-1950304"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 11467 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceHostImageCopyProperties const & physicalDeviceHostImageCopyProperties) const
```

AST · строки 11467–11482

```
11469 Объявляет — std::size_t seed = 0;
11470 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceHostImageCopyProperties.sType )
11471 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceHostImageCopyProperties.pNext )
11472 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceHostImageCopyProperties.copySrcLayoutCount )
11473 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceHostImageCopyProperties.pCopySrcLayouts )
11474 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceHostImageCopyProperties.copyDstLayoutCount )
11475 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceHostImageCopyProperties.pCopyDstLayouts )
11476 Цикл — for ( size_t i = 0; i < VK_UUID_SIZE; ++i )
11478   Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceHostImageCopyProperties.optimalTilingLayoutUUID[i] )
11480 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceHostImageCopyProperties.identicalMemoryTypeRequirements )
11481 Возвращает seed
```

<a id="sym-1950305"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 11488 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceHostQueryResetFeatures const & physicalDeviceHostQueryResetFeatures) const
```

AST · строки 11488–11495

```
11490 Объявляет — std::size_t seed = 0;
11491 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceHostQueryResetFeatures.sType )
11492 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceHostQueryResetFeatures.pNext )
11493 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceHostQueryResetFeatures.hostQueryReset )
11494 Возвращает seed
```

<a id="sym-1950306"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 11501 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceIDProperties const & physicalDeviceIDProperties) const
```

AST · строки 11501–11521

```
11503 Объявляет — std::size_t seed = 0;
11504 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceIDProperties.sType )
11505 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceIDProperties.pNext )
11506 Цикл — for ( size_t i = 0; i < VK_UUID_SIZE; ++i )
11508   Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceIDProperties.deviceUUID[i] )
11510 Цикл — for ( size_t i = 0; i < VK_UUID_SIZE; ++i )
11512   Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceIDProperties.driverUUID[i] )
11514 Цикл — for ( size_t i = 0; i < VK_LUID_SIZE; ++i )
11516   Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceIDProperties.deviceLUID[i] )
11518 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceIDProperties.deviceNodeMask )
11519 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceIDProperties.deviceLUIDValid )
11520 Возвращает seed
```

<a id="sym-1950307"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 11528 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceImage2DViewOf3DFeaturesEXT const & physicalDeviceImage2DViewOf3DFeaturesEXT) const
```

AST · строки 11528–11536

```
11530 Объявляет — std::size_t seed = 0;
11531 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceImage2DViewOf3DFeaturesEXT.sType )
11532 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceImage2DViewOf3DFeaturesEXT.pNext )
11533 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceImage2DViewOf3DFeaturesEXT.image2DViewOf3D )
11534 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceImage2DViewOf3DFeaturesEXT.sampler2DViewOf3D )
11535 Возвращает seed
```

<a id="sym-1950308"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 11542 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceImageAlignmentControlFeaturesMESA const & physicalDeviceImageAlignmentControlFeaturesMESA) const
```

AST · строки 11542–11550

```
11545 Объявляет — std::size_t seed = 0;
11546 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceImageAlignmentControlFeaturesMESA.sType )
11547 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceImageAlignmentControlFeaturesMESA.pNext )
11548 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceImageAlignmentControlFeaturesMESA.imageAlignmentControl )
11549 Возвращает seed
```

<a id="sym-1950309"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 11556 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceImageAlignmentControlPropertiesMESA const & physicalDeviceImageAlignmentControlPropertiesMESA) const
```

AST · строки 11556–11564

```
11559 Объявляет — std::size_t seed = 0;
11560 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceImageAlignmentControlPropertiesMESA.sType )
11561 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceImageAlignmentControlPropertiesMESA.pNext )
11562 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceImageAlignmentControlPropertiesMESA.supportedImageAlignmentMask )
11563 Возвращает seed
```

<a id="sym-1950310"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 11570 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceImageCompressionControlFeaturesEXT const & physicalDeviceImageCompressionControlFeaturesEXT) const
```

AST · строки 11570–11578

```
11573 Объявляет — std::size_t seed = 0;
11574 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceImageCompressionControlFeaturesEXT.sType )
11575 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceImageCompressionControlFeaturesEXT.pNext )
11576 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceImageCompressionControlFeaturesEXT.imageCompressionControl )
11577 Возвращает seed
```

<a id="sym-1950311"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 11584 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceImageCompressionControlSwapchainFeaturesEXT const & physicalDeviceImageCompressionControlSwapchainFeaturesEXT) const
```

AST · строки 11584–11592

```
11587 Объявляет — std::size_t seed = 0;
11588 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceImageCompressionControlSwapchainFeaturesEXT.sType )
11589 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceImageCompressionControlSwapchainFeaturesEXT.pNext )
11590 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceImageCompressionControlSwapchainFeaturesEXT.imageCompressionControlSwapchain )
11591 Возвращает seed
```

<a id="sym-1950312"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 11598 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceImageDrmFormatModifierInfoEXT const & physicalDeviceImageDrmFormatModifierInfoEXT) const
```

AST · строки 11598–11609

```
11601 Объявляет — std::size_t seed = 0;
11602 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceImageDrmFormatModifierInfoEXT.sType )
11603 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceImageDrmFormatModifierInfoEXT.pNext )
11604 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceImageDrmFormatModifierInfoEXT.drmFormatModifier )
11605 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceImageDrmFormatModifierInfoEXT.sharingMode )
11606 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceImageDrmFormatModifierInfoEXT.queueFamilyIndexCount )
11607 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceImageDrmFormatModifierInfoEXT.pQueueFamilyIndices )
11608 Возвращает seed
```

<a id="sym-1950313"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 11615 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceImageFormatInfo2 const & physicalDeviceImageFormatInfo2) const
```

AST · строки 11615–11626

```
11617 Объявляет — std::size_t seed = 0;
11618 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceImageFormatInfo2.sType )
11619 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceImageFormatInfo2.pNext )
11620 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceImageFormatInfo2.format )
11621 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceImageFormatInfo2.type )
11622 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceImageFormatInfo2.tiling )
11623 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceImageFormatInfo2.usage )
11624 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceImageFormatInfo2.flags )
11625 Возвращает seed
```

<a id="sym-1950314"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 11632 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceImageProcessing2FeaturesQCOM const & physicalDeviceImageProcessing2FeaturesQCOM) const
```

AST · строки 11632–11640

```
11635 Объявляет — std::size_t seed = 0;
11636 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceImageProcessing2FeaturesQCOM.sType )
11637 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceImageProcessing2FeaturesQCOM.pNext )
11638 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceImageProcessing2FeaturesQCOM.textureBlockMatch2 )
11639 Возвращает seed
```

<a id="sym-1950315"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 11646 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceImageProcessing2PropertiesQCOM const & physicalDeviceImageProcessing2PropertiesQCOM) const
```

AST · строки 11646–11654

```
11649 Объявляет — std::size_t seed = 0;
11650 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceImageProcessing2PropertiesQCOM.sType )
11651 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceImageProcessing2PropertiesQCOM.pNext )
11652 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceImageProcessing2PropertiesQCOM.maxBlockMatchWindow )
11653 Возвращает seed
```

<a id="sym-1950316"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 11661 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceImageProcessingFeaturesQCOM const & physicalDeviceImageProcessingFeaturesQCOM) const
```

AST · строки 11661–11670

```
11663 Объявляет — std::size_t seed = 0;
11664 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceImageProcessingFeaturesQCOM.sType )
11665 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceImageProcessingFeaturesQCOM.pNext )
11666 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceImageProcessingFeaturesQCOM.textureSampleWeighted )
11667 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceImageProcessingFeaturesQCOM.textureBoxFilter )
11668 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceImageProcessingFeaturesQCOM.textureBlockMatch )
11669 Возвращает seed
```

<a id="sym-1950317"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 11676 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceImageProcessingPropertiesQCOM const & physicalDeviceImageProcessingPropertiesQCOM) const
```

AST · строки 11676–11687

```
11679 Объявляет — std::size_t seed = 0;
11680 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceImageProcessingPropertiesQCOM.sType )
11681 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceImageProcessingPropertiesQCOM.pNext )
11682 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceImageProcessingPropertiesQCOM.maxWeightFilterPhases )
11683 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceImageProcessingPropertiesQCOM.maxWeightFilterDimension )
11684 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceImageProcessingPropertiesQCOM.maxBlockMatchRegion )
11685 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceImageProcessingPropertiesQCOM.maxBoxFilterBlockSize )
11686 Возвращает seed
```

<a id="sym-1950318"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 11694 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceImageRobustnessFeatures const & physicalDeviceImageRobustnessFeatures) const
```

AST · строки 11694–11701

```
11696 Объявляет — std::size_t seed = 0;
11697 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceImageRobustnessFeatures.sType )
11698 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceImageRobustnessFeatures.pNext )
11699 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceImageRobustnessFeatures.robustImageAccess )
11700 Возвращает seed
```

<a id="sym-1950319"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 11707 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceImageSlicedViewOf3DFeaturesEXT const & physicalDeviceImageSlicedViewOf3DFeaturesEXT) const
```

AST · строки 11707–11715

```
11710 Объявляет — std::size_t seed = 0;
11711 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceImageSlicedViewOf3DFeaturesEXT.sType )
11712 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceImageSlicedViewOf3DFeaturesEXT.pNext )
11713 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceImageSlicedViewOf3DFeaturesEXT.imageSlicedViewOf3D )
11714 Возвращает seed
```

<a id="sym-1950320"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 11722 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceImageViewImageFormatInfoEXT const & physicalDeviceImageViewImageFormatInfoEXT) const
```

AST · строки 11722–11729

```
11724 Объявляет — std::size_t seed = 0;
11725 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceImageViewImageFormatInfoEXT.sType )
11726 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceImageViewImageFormatInfoEXT.pNext )
11727 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceImageViewImageFormatInfoEXT.imageViewType )
11728 Возвращает seed
```

<a id="sym-1950321"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 11736 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceImageViewMinLodFeaturesEXT const & physicalDeviceImageViewMinLodFeaturesEXT) const
```

AST · строки 11736–11743

```
11738 Объявляет — std::size_t seed = 0;
11739 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceImageViewMinLodFeaturesEXT.sType )
11740 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceImageViewMinLodFeaturesEXT.pNext )
11741 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceImageViewMinLodFeaturesEXT.minLod )
11742 Возвращает seed
```

<a id="sym-1950322"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 11749 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceImagelessFramebufferFeatures const & physicalDeviceImagelessFramebufferFeatures) const
```

AST · строки 11749–11757

```
11752 Объявляет — std::size_t seed = 0;
11753 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceImagelessFramebufferFeatures.sType )
11754 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceImagelessFramebufferFeatures.pNext )
11755 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceImagelessFramebufferFeatures.imagelessFramebuffer )
11756 Возвращает seed
```

<a id="sym-1950323"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 11763 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceIndexTypeUint8Features const & physicalDeviceIndexTypeUint8Features) const
```

AST · строки 11763–11770

```
11765 Объявляет — std::size_t seed = 0;
11766 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceIndexTypeUint8Features.sType )
11767 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceIndexTypeUint8Features.pNext )
11768 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceIndexTypeUint8Features.indexTypeUint8 )
11769 Возвращает seed
```

<a id="sym-1950324"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 11776 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceInheritedViewportScissorFeaturesNV const & physicalDeviceInheritedViewportScissorFeaturesNV) const
```

AST · строки 11776–11784

```
11779 Объявляет — std::size_t seed = 0;
11780 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceInheritedViewportScissorFeaturesNV.sType )
11781 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceInheritedViewportScissorFeaturesNV.pNext )
11782 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceInheritedViewportScissorFeaturesNV.inheritedViewportScissor2D )
11783 Возвращает seed
```

<a id="sym-1950325"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 11791 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceInlineUniformBlockFeatures const & physicalDeviceInlineUniformBlockFeatures) const
```

AST · строки 11791–11799

```
11793 Объявляет — std::size_t seed = 0;
11794 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceInlineUniformBlockFeatures.sType )
11795 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceInlineUniformBlockFeatures.pNext )
11796 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceInlineUniformBlockFeatures.inlineUniformBlock )
11797 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceInlineUniformBlockFeatures.descriptorBindingInlineUniformBlockUpdateAfterBind )
11798 Возвращает seed
```

<a id="sym-1950326"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 11805 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceInlineUniformBlockProperties const & physicalDeviceInlineUniformBlockProperties) const
```

AST · строки 11805–11817

```
11808 Объявляет — std::size_t seed = 0;
11809 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceInlineUniformBlockProperties.sType )
11810 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceInlineUniformBlockProperties.pNext )
11811 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceInlineUniformBlockProperties.maxInlineUniformBlockSize )
11812 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceInlineUniformBlockProperties.maxPerStageDescriptorInlineUniformBlocks )
11813 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceInlineUniformBlockProperties.maxPerStageDescriptorUpdateAfterBindInlineUniformBlocks )
11814 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceInlineUniformBlockProperties.maxDescriptorSetInlineUniformBlocks )
11815 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceInlineUniformBlockProperties.maxDescriptorSetUpdateAfterBindInlineUniformBlocks )
11816 Возвращает seed
```

<a id="sym-1950327"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 11823 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceInternallySynchronizedQueuesFeaturesKHR const & physicalDeviceInternallySynchronizedQueuesFeaturesKHR) const
```

AST · строки 11823–11831

```
11826 Объявляет — std::size_t seed = 0;
11827 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceInternallySynchronizedQueuesFeaturesKHR.sType )
11828 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceInternallySynchronizedQueuesFeaturesKHR.pNext )
11829 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceInternallySynchronizedQueuesFeaturesKHR.internallySynchronizedQueues )
11830 Возвращает seed
```

<a id="sym-1950328"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 11837 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceInvocationMaskFeaturesHUAWEI const & physicalDeviceInvocationMaskFeaturesHUAWEI) const
```

AST · строки 11837–11845

```
11840 Объявляет — std::size_t seed = 0;
11841 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceInvocationMaskFeaturesHUAWEI.sType )
11842 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceInvocationMaskFeaturesHUAWEI.pNext )
11843 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceInvocationMaskFeaturesHUAWEI.invocationMask )
11844 Возвращает seed
```

<a id="sym-1950329"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 11852 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceLayeredApiPropertiesKHR const & physicalDeviceLayeredApiPropertiesKHR) const
```

AST · строки 11852–11865

```
11854 Объявляет — std::size_t seed = 0;
11855 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLayeredApiPropertiesKHR.sType )
11856 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLayeredApiPropertiesKHR.pNext )
11857 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLayeredApiPropertiesKHR.vendorID )
11858 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLayeredApiPropertiesKHR.deviceID )
11859 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLayeredApiPropertiesKHR.layeredAPI )
11860 Цикл — for ( size_t i = 0; i < VK_MAX_PHYSICAL_DEVICE_NAME_SIZE; ++i )
11862   Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLayeredApiPropertiesKHR.deviceName[i] )
11864 Возвращает seed
```

<a id="sym-1950330"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 11872 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceLayeredApiPropertiesListKHR const & physicalDeviceLayeredApiPropertiesListKHR) const
```

AST · строки 11872–11880

```
11874 Объявляет — std::size_t seed = 0;
11875 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLayeredApiPropertiesListKHR.sType )
11876 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLayeredApiPropertiesListKHR.pNext )
11877 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLayeredApiPropertiesListKHR.layeredApiCount )
11878 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLayeredApiPropertiesListKHR.pLayeredApis )
11879 Возвращает seed
```

<a id="sym-1950331"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 11886 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceLimits const & physicalDeviceLimits) const
```

AST · строки 11886–12014

```
11888 Объявляет — std::size_t seed = 0;
11889 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLimits.maxImageDimension1D )
11890 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLimits.maxImageDimension2D )
11891 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLimits.maxImageDimension3D )
11892 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLimits.maxImageDimensionCube )
11893 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLimits.maxImageArrayLayers )
11894 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLimits.maxTexelBufferElements )
11895 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLimits.maxUniformBufferRange )
11896 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLimits.maxStorageBufferRange )
11897 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLimits.maxPushConstantsSize )
11898 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLimits.maxMemoryAllocationCount )
11899 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLimits.maxSamplerAllocationCount )
11900 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLimits.bufferImageGranularity )
11901 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLimits.sparseAddressSpaceSize )
11902 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLimits.maxBoundDescriptorSets )
11903 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLimits.maxPerStageDescriptorSamplers )
11904 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLimits.maxPerStageDescriptorUniformBuffers )
11905 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLimits.maxPerStageDescriptorStorageBuffers )
11906 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLimits.maxPerStageDescriptorSampledImages )
11907 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLimits.maxPerStageDescriptorStorageImages )
11908 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLimits.maxPerStageDescriptorInputAttachments )
11909 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLimits.maxPerStageResources )
11910 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLimits.maxDescriptorSetSamplers )
11911 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLimits.maxDescriptorSetUniformBuffers )
11912 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLimits.maxDescriptorSetUniformBuffersDynamic )
11913 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLimits.maxDescriptorSetStorageBuffers )
11914 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLimits.maxDescriptorSetStorageBuffersDynamic )
11915 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLimits.maxDescriptorSetSampledImages )
11916 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLimits.maxDescriptorSetStorageImages )
11917 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLimits.maxDescriptorSetInputAttachments )
11918 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLimits.maxVertexInputAttributes )
11919 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLimits.maxVertexInputBindings )
11920 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLimits.maxVertexInputAttributeOffset )
11921 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLimits.maxVertexInputBindingStride )
11922 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLimits.maxVertexOutputComponents )
11923 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLimits.maxTessellationGenerationLevel )
11924 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLimits.maxTessellationPatchSize )
11925 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLimits.maxTessellationControlPerVertexInputComponents )
11926 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLimits.maxTessellationControlPerVertexOutputComponents )
11927 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLimits.maxTessellationControlPerPatchOutputComponents )
11928 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLimits.maxTessellationControlTotalOutputComponents )
11929 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLimits.maxTessellationEvaluationInputComponents )
11930 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLimits.maxTessellationEvaluationOutputComponents )
11931 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLimits.maxGeometryShaderInvocations )
11932 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLimits.maxGeometryInputComponents )
11933 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLimits.maxGeometryOutputComponents )
11934 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLimits.maxGeometryOutputVertices )
11935 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLimits.maxGeometryTotalOutputComponents )
11936 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLimits.maxFragmentInputComponents )
11937 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLimits.maxFragmentOutputAttachments )
11938 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLimits.maxFragmentDualSrcAttachments )
11939 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLimits.maxFragmentCombinedOutputResources )
11940 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLimits.maxComputeSharedMemorySize )
11941 Цикл — for ( size_t i = 0; i < 3; ++i )
11943   Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLimits.maxComputeWorkGroupCount[i] )
11945 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLimits.maxComputeWorkGroupInvocations )
11946 Цикл — for ( size_t i = 0; i < 3; ++i )
11948   Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLimits.maxComputeWorkGroupSize[i] )
11950 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLimits.subPixelPrecisionBits )
11951 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLimits.subTexelPrecisionBits )
11952 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLimits.mipmapPrecisionBits )
11953 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLimits.maxDrawIndexedIndexValue )
11954 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLimits.maxDrawIndirectCount )
11955 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLimits.maxSamplerLodBias )
11956 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLimits.maxSamplerAnisotropy )
11957 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLimits.maxViewports )
11958 Цикл — for ( size_t i = 0; i < 2; ++i )
11960   Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLimits.maxViewportDimensions[i] )
11962 Цикл — for ( size_t i = 0; i < 2; ++i )
11964   Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLimits.viewportBoundsRange[i] )
11966 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLimits.viewportSubPixelBits )
11967 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLimits.minMemoryMapAlignment )
11968 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLimits.minTexelBufferOffsetAlignment )
11969 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLimits.minUniformBufferOffsetAlignment )
11970 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLimits.minStorageBufferOffsetAlignment )
11971 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLimits.minTexelOffset )
11972 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLimits.maxTexelOffset )
11973 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLimits.minTexelGatherOffset )
11974 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLimits.maxTexelGatherOffset )
11975 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLimits.minInterpolationOffset )
11976 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLimits.maxInterpolationOffset )
11977 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLimits.subPixelInterpolationOffsetBits )
11978 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLimits.maxFramebufferWidth )
11979 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLimits.maxFramebufferHeight )
11980 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLimits.maxFramebufferLayers )
11981 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLimits.framebufferColorSampleCounts )
11982 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLimits.framebufferDepthSampleCounts )
11983 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLimits.framebufferStencilSampleCounts )
11984 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLimits.framebufferNoAttachmentsSampleCounts )
11985 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLimits.maxColorAttachments )
11986 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLimits.sampledImageColorSampleCounts )
11987 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLimits.sampledImageIntegerSampleCounts )
11988 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLimits.sampledImageDepthSampleCounts )
11989 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLimits.sampledImageStencilSampleCounts )
11990 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLimits.storageImageSampleCounts )
11991 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLimits.maxSampleMaskWords )
11992 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLimits.timestampComputeAndGraphics )
11993 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLimits.timestampPeriod )
11994 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLimits.maxClipDistances )
11995 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLimits.maxCullDistances )
11996 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLimits.maxCombinedClipAndCullDistances )
11997 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLimits.discreteQueuePriorities )
11998 Цикл — for ( size_t i = 0; i < 2; ++i )
12000   Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLimits.pointSizeRange[i] )
12002 Цикл — for ( size_t i = 0; i < 2; ++i )
12004   Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLimits.lineWidthRange[i] )
12006 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLimits.pointSizeGranularity )
12007 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLimits.lineWidthGranularity )
12008 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLimits.strictLines )
12009 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLimits.standardSampleLocations )
12010 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLimits.optimalBufferCopyOffsetAlignment )
12011 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLimits.optimalBufferCopyRowPitchAlignment )
12012 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLimits.nonCoherentAtomSize )
12013 Возвращает seed
```

<a id="sym-1950332"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 12020 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceSparseProperties const & physicalDeviceSparseProperties) const
```

AST · строки 12020–12029

```
12022 Объявляет — std::size_t seed = 0;
12023 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceSparseProperties.residencyStandard2DBlockShape )
12024 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceSparseProperties.residencyStandard2DMultisampleBlockShape )
12025 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceSparseProperties.residencyStandard3DBlockShape )
12026 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceSparseProperties.residencyAlignedMipSize )
12027 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceSparseProperties.residencyNonResidentStrict )
12028 Возвращает seed
```

<a id="sym-1950333"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 12035 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceProperties const & physicalDeviceProperties) const
```

AST · строки 12035–12054

```
12037 Объявляет — std::size_t seed = 0;
12038 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceProperties.apiVersion )
12039 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceProperties.driverVersion )
12040 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceProperties.vendorID )
12041 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceProperties.deviceID )
12042 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceProperties.deviceType )
12043 Цикл — for ( size_t i = 0; i < VK_MAX_PHYSICAL_DEVICE_NAME_SIZE; ++i )
12045   Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceProperties.deviceName[i] )
12047 Цикл — for ( size_t i = 0; i < VK_UUID_SIZE; ++i )
12049   Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceProperties.pipelineCacheUUID[i] )
12051 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceProperties.limits )
12052 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceProperties.sparseProperties )
12053 Возвращает seed
```

<a id="sym-1950334"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 12060 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceProperties2 const & physicalDeviceProperties2) const
```

AST · строки 12060–12067

```
12062 Объявляет — std::size_t seed = 0;
12063 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceProperties2.sType )
12064 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceProperties2.pNext )
12065 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceProperties2.properties )
12066 Возвращает seed
```

<a id="sym-1950335"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 12073 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceLayeredApiVulkanPropertiesKHR const & physicalDeviceLayeredApiVulkanPropertiesKHR) const
```

AST · строки 12073–12081

```
12076 Объявляет — std::size_t seed = 0;
12077 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLayeredApiVulkanPropertiesKHR.sType )
12078 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLayeredApiVulkanPropertiesKHR.pNext )
12079 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLayeredApiVulkanPropertiesKHR.properties )
12080 Возвращает seed
```

<a id="sym-1950336"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 12088 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceLayeredDriverPropertiesMSFT const & physicalDeviceLayeredDriverPropertiesMSFT) const
```

AST · строки 12088–12095

```
12090 Объявляет — std::size_t seed = 0;
12091 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLayeredDriverPropertiesMSFT.sType )
12092 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLayeredDriverPropertiesMSFT.pNext )
12093 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLayeredDriverPropertiesMSFT.underlyingAPI )
12094 Возвращает seed
```

<a id="sym-1950337"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 12102 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceLegacyDitheringFeaturesEXT const & physicalDeviceLegacyDitheringFeaturesEXT) const
```

AST · строки 12102–12109

```
12104 Объявляет — std::size_t seed = 0;
12105 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLegacyDitheringFeaturesEXT.sType )
12106 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLegacyDitheringFeaturesEXT.pNext )
12107 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLegacyDitheringFeaturesEXT.legacyDithering )
12108 Возвращает seed
```

<a id="sym-1950338"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 12115 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceLegacyVertexAttributesFeaturesEXT const & physicalDeviceLegacyVertexAttributesFeaturesEXT) const
```

AST · строки 12115–12123

```
12118 Объявляет — std::size_t seed = 0;
12119 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLegacyVertexAttributesFeaturesEXT.sType )
12120 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLegacyVertexAttributesFeaturesEXT.pNext )
12121 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLegacyVertexAttributesFeaturesEXT.legacyVertexAttributes )
12122 Возвращает seed
```

<a id="sym-1950339"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 12129 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceLegacyVertexAttributesPropertiesEXT const & physicalDeviceLegacyVertexAttributesPropertiesEXT) const
```

AST · строки 12129–12137

```
12132 Объявляет — std::size_t seed = 0;
12133 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLegacyVertexAttributesPropertiesEXT.sType )
12134 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLegacyVertexAttributesPropertiesEXT.pNext )
12135 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLegacyVertexAttributesPropertiesEXT.nativeUnalignedPerformance )
12136 Возвращает seed
```

<a id="sym-1950340"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 12144 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceLineRasterizationFeatures const & physicalDeviceLineRasterizationFeatures) const
```

AST · строки 12144–12156

```
12146 Объявляет — std::size_t seed = 0;
12147 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLineRasterizationFeatures.sType )
12148 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLineRasterizationFeatures.pNext )
12149 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLineRasterizationFeatures.rectangularLines )
12150 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLineRasterizationFeatures.bresenhamLines )
12151 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLineRasterizationFeatures.smoothLines )
12152 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLineRasterizationFeatures.stippledRectangularLines )
12153 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLineRasterizationFeatures.stippledBresenhamLines )
12154 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLineRasterizationFeatures.stippledSmoothLines )
12155 Возвращает seed
```

<a id="sym-1950341"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 12163 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceLineRasterizationProperties const & physicalDeviceLineRasterizationProperties) const
```

AST · строки 12163–12170

```
12165 Объявляет — std::size_t seed = 0;
12166 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLineRasterizationProperties.sType )
12167 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLineRasterizationProperties.pNext )
12168 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLineRasterizationProperties.lineSubPixelPrecisionBits )
12169 Возвращает seed
```

<a id="sym-1950342"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 12176 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceLinearColorAttachmentFeaturesNV const & physicalDeviceLinearColorAttachmentFeaturesNV) const
```

AST · строки 12176–12184

```
12179 Объявляет — std::size_t seed = 0;
12180 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLinearColorAttachmentFeaturesNV.sType )
12181 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLinearColorAttachmentFeaturesNV.pNext )
12182 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceLinearColorAttachmentFeaturesNV.linearColorAttachment )
12183 Возвращает seed
```

<a id="sym-1950343"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 12191 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceMaintenance10FeaturesKHR const & physicalDeviceMaintenance10FeaturesKHR) const
```

AST · строки 12191–12198

```
12193 Объявляет — std::size_t seed = 0;
12194 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMaintenance10FeaturesKHR.sType )
12195 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMaintenance10FeaturesKHR.pNext )
12196 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMaintenance10FeaturesKHR.maintenance10 )
12197 Возвращает seed
```

<a id="sym-1950344"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 12205 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceMaintenance10PropertiesKHR const & physicalDeviceMaintenance10PropertiesKHR) const
```

AST · строки 12205–12214

```
12207 Объявляет — std::size_t seed = 0;
12208 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMaintenance10PropertiesKHR.sType )
12209 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMaintenance10PropertiesKHR.pNext )
12210 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMaintenance10PropertiesKHR.rgba4OpaqueBlackSwizzled )
12211 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMaintenance10PropertiesKHR.resolveSrgbFormatAppliesTransferFunction )
12212 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMaintenance10PropertiesKHR.resolveSrgbFormatSupportsTransferFunctionControl )
12213 Возвращает seed
```

<a id="sym-1950345"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 12220 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceMaintenance3Properties const & physicalDeviceMaintenance3Properties) const
```

AST · строки 12220–12228

```
12222 Объявляет — std::size_t seed = 0;
12223 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMaintenance3Properties.sType )
12224 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMaintenance3Properties.pNext )
12225 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMaintenance3Properties.maxPerSetDescriptors )
12226 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMaintenance3Properties.maxMemoryAllocationSize )
12227 Возвращает seed
```

<a id="sym-1950346"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 12234 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceMaintenance4Features const & physicalDeviceMaintenance4Features) const
```

AST · строки 12234–12241

```
12236 Объявляет — std::size_t seed = 0;
12237 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMaintenance4Features.sType )
12238 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMaintenance4Features.pNext )
12239 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMaintenance4Features.maintenance4 )
12240 Возвращает seed
```

<a id="sym-1950347"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 12247 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceMaintenance4Properties const & physicalDeviceMaintenance4Properties) const
```

AST · строки 12247–12254

```
12249 Объявляет — std::size_t seed = 0;
12250 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMaintenance4Properties.sType )
12251 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMaintenance4Properties.pNext )
12252 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMaintenance4Properties.maxBufferSize )
12253 Возвращает seed
```

<a id="sym-1950348"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 12260 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceMaintenance5Features const & physicalDeviceMaintenance5Features) const
```

AST · строки 12260–12267

```
12262 Объявляет — std::size_t seed = 0;
12263 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMaintenance5Features.sType )
12264 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMaintenance5Features.pNext )
12265 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMaintenance5Features.maintenance5 )
12266 Возвращает seed
```

<a id="sym-1950349"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 12273 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceMaintenance5Properties const & physicalDeviceMaintenance5Properties) const
```

AST · строки 12273–12285

```
12275 Объявляет — std::size_t seed = 0;
12276 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMaintenance5Properties.sType )
12277 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMaintenance5Properties.pNext )
12278 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMaintenance5Properties.earlyFragmentMultisampleCoverageAfterSampleCounting )
12279 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMaintenance5Properties.earlyFragmentSampleMaskTestBeforeSampleCounting )
12280 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMaintenance5Properties.depthStencilSwizzleOneSupport )
12281 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMaintenance5Properties.polygonModePointSize )
12282 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMaintenance5Properties.nonStrictSinglePixelWideLinesUseParallelogram )
12283 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMaintenance5Properties.nonStrictWideLinesUseParallelogram )
12284 Возвращает seed
```

<a id="sym-1950350"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 12291 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceMaintenance6Features const & physicalDeviceMaintenance6Features) const
```

AST · строки 12291–12298

```
12293 Объявляет — std::size_t seed = 0;
12294 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMaintenance6Features.sType )
12295 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMaintenance6Features.pNext )
12296 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMaintenance6Features.maintenance6 )
12297 Возвращает seed
```

<a id="sym-1950351"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 12304 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceMaintenance6Properties const & physicalDeviceMaintenance6Properties) const
```

AST · строки 12304–12313

```
12306 Объявляет — std::size_t seed = 0;
12307 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMaintenance6Properties.sType )
12308 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMaintenance6Properties.pNext )
12309 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMaintenance6Properties.blockTexelViewCompatibleMultipleLayers )
12310 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMaintenance6Properties.maxCombinedImageSamplerDescriptorCount )
12311 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMaintenance6Properties.fragmentShadingRateClampCombinerInputs )
12312 Возвращает seed
```

<a id="sym-1950352"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 12320 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceMaintenance7FeaturesKHR const & physicalDeviceMaintenance7FeaturesKHR) const
```

AST · строки 12320–12327

```
12322 Объявляет — std::size_t seed = 0;
12323 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMaintenance7FeaturesKHR.sType )
12324 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMaintenance7FeaturesKHR.pNext )
12325 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMaintenance7FeaturesKHR.maintenance7 )
12326 Возвращает seed
```

<a id="sym-1950353"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 12334 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceMaintenance7PropertiesKHR const & physicalDeviceMaintenance7PropertiesKHR) const
```

AST · строки 12334–12348

```
12336 Объявляет — std::size_t seed = 0;
12337 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMaintenance7PropertiesKHR.sType )
12338 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMaintenance7PropertiesKHR.pNext )
12339 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMaintenance7PropertiesKHR.robustFragmentShadingRateAttachmentAccess )
12340 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMaintenance7PropertiesKHR.separateDepthStencilAttachmentAccess )
12341 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMaintenance7PropertiesKHR.maxDescriptorSetTotalUniformBuffersDynamic )
12342 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMaintenance7PropertiesKHR.maxDescriptorSetTotalStorageBuffersDynamic )
12343 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMaintenance7PropertiesKHR.maxDescriptorSetTotalBuffersDynamic )
12344 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMaintenance7PropertiesKHR.maxDescriptorSetUpdateAfterBindTotalUniformBuffersDynamic )
12345 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMaintenance7PropertiesKHR.maxDescriptorSetUpdateAfterBindTotalStorageBuffersDynamic )
12346 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMaintenance7PropertiesKHR.maxDescriptorSetUpdateAfterBindTotalBuffersDynamic )
12347 Возвращает seed
```

<a id="sym-1950354"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 12355 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceMaintenance8FeaturesKHR const & physicalDeviceMaintenance8FeaturesKHR) const
```

AST · строки 12355–12362

```
12357 Объявляет — std::size_t seed = 0;
12358 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMaintenance8FeaturesKHR.sType )
12359 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMaintenance8FeaturesKHR.pNext )
12360 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMaintenance8FeaturesKHR.maintenance8 )
12361 Возвращает seed
```

<a id="sym-1950355"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 12369 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceMaintenance9FeaturesKHR const & physicalDeviceMaintenance9FeaturesKHR) const
```

AST · строки 12369–12376

```
12371 Объявляет — std::size_t seed = 0;
12372 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMaintenance9FeaturesKHR.sType )
12373 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMaintenance9FeaturesKHR.pNext )
12374 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMaintenance9FeaturesKHR.maintenance9 )
12375 Возвращает seed
```

<a id="sym-1950356"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 12383 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceMaintenance9PropertiesKHR const & physicalDeviceMaintenance9PropertiesKHR) const
```

AST · строки 12383–12391

```
12385 Объявляет — std::size_t seed = 0;
12386 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMaintenance9PropertiesKHR.sType )
12387 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMaintenance9PropertiesKHR.pNext )
12388 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMaintenance9PropertiesKHR.image2DViewOf3DSparse )
12389 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMaintenance9PropertiesKHR.defaultVertexAttributeValue )
12390 Возвращает seed
```

<a id="sym-1950357"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 12398 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceMapMemoryPlacedFeaturesEXT const & physicalDeviceMapMemoryPlacedFeaturesEXT) const
```

AST · строки 12398–12407

```
12400 Объявляет — std::size_t seed = 0;
12401 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMapMemoryPlacedFeaturesEXT.sType )
12402 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMapMemoryPlacedFeaturesEXT.pNext )
12403 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMapMemoryPlacedFeaturesEXT.memoryMapPlaced )
12404 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMapMemoryPlacedFeaturesEXT.memoryMapRangePlaced )
12405 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMapMemoryPlacedFeaturesEXT.memoryUnmapReserve )
12406 Возвращает seed
```

<a id="sym-1950358"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 12413 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceMapMemoryPlacedPropertiesEXT const & physicalDeviceMapMemoryPlacedPropertiesEXT) const
```

AST · строки 12413–12421

```
12416 Объявляет — std::size_t seed = 0;
12417 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMapMemoryPlacedPropertiesEXT.sType )
12418 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMapMemoryPlacedPropertiesEXT.pNext )
12419 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMapMemoryPlacedPropertiesEXT.minPlacedMemoryMapAlignment )
12420 Возвращает seed
```

<a id="sym-1950359"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 12428 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceMemoryBudgetPropertiesEXT const & physicalDeviceMemoryBudgetPropertiesEXT) const
```

AST · строки 12428–12442

```
12430 Объявляет — std::size_t seed = 0;
12431 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMemoryBudgetPropertiesEXT.sType )
12432 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMemoryBudgetPropertiesEXT.pNext )
12433 Цикл — for ( size_t i = 0; i < VK_MAX_MEMORY_HEAPS; ++i )
12435   Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMemoryBudgetPropertiesEXT.heapBudget[i] )
12437 Цикл — for ( size_t i = 0; i < VK_MAX_MEMORY_HEAPS; ++i )
12439   Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMemoryBudgetPropertiesEXT.heapUsage[i] )
12441 Возвращает seed
```

<a id="sym-1950360"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 12448 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceMemoryDecompressionFeaturesEXT const & physicalDeviceMemoryDecompressionFeaturesEXT) const
```

AST · строки 12448–12456

```
12451 Объявляет — std::size_t seed = 0;
12452 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMemoryDecompressionFeaturesEXT.sType )
12453 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMemoryDecompressionFeaturesEXT.pNext )
12454 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMemoryDecompressionFeaturesEXT.memoryDecompression )
12455 Возвращает seed
```

<a id="sym-1950361"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 12462 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceMemoryDecompressionPropertiesEXT const & physicalDeviceMemoryDecompressionPropertiesEXT) const
```

AST · строки 12462–12471

```
12465 Объявляет — std::size_t seed = 0;
12466 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMemoryDecompressionPropertiesEXT.sType )
12467 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMemoryDecompressionPropertiesEXT.pNext )
12468 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMemoryDecompressionPropertiesEXT.decompressionMethods )
12469 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMemoryDecompressionPropertiesEXT.maxDecompressionIndirectCount )
12470 Возвращает seed
```

<a id="sym-1950362"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 12478 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceMemoryPriorityFeaturesEXT const & physicalDeviceMemoryPriorityFeaturesEXT) const
```

AST · строки 12478–12485

```
12480 Объявляет — std::size_t seed = 0;
12481 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMemoryPriorityFeaturesEXT.sType )
12482 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMemoryPriorityFeaturesEXT.pNext )
12483 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMemoryPriorityFeaturesEXT.memoryPriority )
12484 Возвращает seed
```

<a id="sym-1950363"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 12491 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceMemoryProperties const & physicalDeviceMemoryProperties) const
```

AST · строки 12491–12505

```
12493 Объявляет — std::size_t seed = 0;
12494 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMemoryProperties.memoryTypeCount )
12495 Цикл — for ( size_t i = 0; i < VK_MAX_MEMORY_TYPES; ++i )
12497   Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMemoryProperties.memoryTypes[i] )
12499 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMemoryProperties.memoryHeapCount )
12500 Цикл — for ( size_t i = 0; i < VK_MAX_MEMORY_HEAPS; ++i )
12502   Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMemoryProperties.memoryHeaps[i] )
12504 Возвращает seed
```

<a id="sym-1950364"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 12511 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceMemoryProperties2 const & physicalDeviceMemoryProperties2) const
```

AST · строки 12511–12518

```
12513 Объявляет — std::size_t seed = 0;
12514 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMemoryProperties2.sType )
12515 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMemoryProperties2.pNext )
12516 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMemoryProperties2.memoryProperties )
12517 Возвращает seed
```

<a id="sym-1950365"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 12524 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceMeshShaderFeaturesEXT const & physicalDeviceMeshShaderFeaturesEXT) const
```

AST · строки 12524–12535

```
12526 Объявляет — std::size_t seed = 0;
12527 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMeshShaderFeaturesEXT.sType )
12528 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMeshShaderFeaturesEXT.pNext )
12529 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMeshShaderFeaturesEXT.taskShader )
12530 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMeshShaderFeaturesEXT.meshShader )
12531 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMeshShaderFeaturesEXT.multiviewMeshShader )
12532 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMeshShaderFeaturesEXT.primitiveFragmentShadingRateMeshShader )
12533 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMeshShaderFeaturesEXT.meshShaderQueries )
12534 Возвращает seed
```

<a id="sym-1950366"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 12541 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceMeshShaderFeaturesNV const & physicalDeviceMeshShaderFeaturesNV) const
```

AST · строки 12541–12549

```
12543 Объявляет — std::size_t seed = 0;
12544 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMeshShaderFeaturesNV.sType )
12545 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMeshShaderFeaturesNV.pNext )
12546 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMeshShaderFeaturesNV.taskShader )
12547 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMeshShaderFeaturesNV.meshShader )
12548 Возвращает seed
```

<a id="sym-1950367"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 12556 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceMeshShaderPropertiesEXT const & physicalDeviceMeshShaderPropertiesEXT) const
```

AST · строки 12556–12602

```
12558 Объявляет — std::size_t seed = 0;
12559 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMeshShaderPropertiesEXT.sType )
12560 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMeshShaderPropertiesEXT.pNext )
12561 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMeshShaderPropertiesEXT.maxTaskWorkGroupTotalCount )
12562 Цикл — for ( size_t i = 0; i < 3; ++i )
12564   Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMeshShaderPropertiesEXT.maxTaskWorkGroupCount[i] )
12566 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMeshShaderPropertiesEXT.maxTaskWorkGroupInvocations )
12567 Цикл — for ( size_t i = 0; i < 3; ++i )
12569   Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMeshShaderPropertiesEXT.maxTaskWorkGroupSize[i] )
12571 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMeshShaderPropertiesEXT.maxTaskPayloadSize )
12572 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMeshShaderPropertiesEXT.maxTaskSharedMemorySize )
12573 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMeshShaderPropertiesEXT.maxTaskPayloadAndSharedMemorySize )
12574 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMeshShaderPropertiesEXT.maxMeshWorkGroupTotalCount )
12575 Цикл — for ( size_t i = 0; i < 3; ++i )
12577   Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMeshShaderPropertiesEXT.maxMeshWorkGroupCount[i] )
12579 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMeshShaderPropertiesEXT.maxMeshWorkGroupInvocations )
12580 Цикл — for ( size_t i = 0; i < 3; ++i )
12582   Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMeshShaderPropertiesEXT.maxMeshWorkGroupSize[i] )
12584 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMeshShaderPropertiesEXT.maxMeshSharedMemorySize )
12585 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMeshShaderPropertiesEXT.maxMeshPayloadAndSharedMemorySize )
12586 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMeshShaderPropertiesEXT.maxMeshOutputMemorySize )
12587 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMeshShaderPropertiesEXT.maxMeshPayloadAndOutputMemorySize )
12588 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMeshShaderPropertiesEXT.maxMeshOutputComponents )
12589 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMeshShaderPropertiesEXT.maxMeshOutputVertices )
12590 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMeshShaderPropertiesEXT.maxMeshOutputPrimitives )
12591 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMeshShaderPropertiesEXT.maxMeshOutputLayers )
12592 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMeshShaderPropertiesEXT.maxMeshMultiviewViewCount )
12593 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMeshShaderPropertiesEXT.meshOutputPerVertexGranularity )
12594 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMeshShaderPropertiesEXT.meshOutputPerPrimitiveGranularity )
12595 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMeshShaderPropertiesEXT.maxPreferredTaskWorkGroupInvocations )
12596 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMeshShaderPropertiesEXT.maxPreferredMeshWorkGroupInvocations )
12597 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMeshShaderPropertiesEXT.prefersLocalInvocationVertexOutput )
12598 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMeshShaderPropertiesEXT.prefersLocalInvocationPrimitiveOutput )
12599 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMeshShaderPropertiesEXT.prefersCompactVertexOutput )
12600 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMeshShaderPropertiesEXT.prefersCompactPrimitiveOutput )
12601 Возвращает seed
```

<a id="sym-1950368"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 12608 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceMeshShaderPropertiesNV const & physicalDeviceMeshShaderPropertiesNV) const
```

AST · строки 12608–12633

```
12610 Объявляет — std::size_t seed = 0;
12611 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMeshShaderPropertiesNV.sType )
12612 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMeshShaderPropertiesNV.pNext )
12613 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMeshShaderPropertiesNV.maxDrawMeshTasksCount )
12614 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMeshShaderPropertiesNV.maxTaskWorkGroupInvocations )
12615 Цикл — for ( size_t i = 0; i < 3; ++i )
12617   Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMeshShaderPropertiesNV.maxTaskWorkGroupSize[i] )
12619 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMeshShaderPropertiesNV.maxTaskTotalMemorySize )
12620 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMeshShaderPropertiesNV.maxTaskOutputCount )
12621 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMeshShaderPropertiesNV.maxMeshWorkGroupInvocations )
12622 Цикл — for ( size_t i = 0; i < 3; ++i )
12624   Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMeshShaderPropertiesNV.maxMeshWorkGroupSize[i] )
12626 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMeshShaderPropertiesNV.maxMeshTotalMemorySize )
12627 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMeshShaderPropertiesNV.maxMeshOutputVertices )
12628 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMeshShaderPropertiesNV.maxMeshOutputPrimitives )
12629 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMeshShaderPropertiesNV.maxMeshMultiviewViewCount )
12630 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMeshShaderPropertiesNV.meshOutputPerVertexGranularity )
12631 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMeshShaderPropertiesNV.meshOutputPerPrimitiveGranularity )
12632 Возвращает seed
```

<a id="sym-1950369"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 12639 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceMultiDrawFeaturesEXT const & physicalDeviceMultiDrawFeaturesEXT) const
```

AST · строки 12639–12646

```
12641 Объявляет — std::size_t seed = 0;
12642 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMultiDrawFeaturesEXT.sType )
12643 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMultiDrawFeaturesEXT.pNext )
12644 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMultiDrawFeaturesEXT.multiDraw )
12645 Возвращает seed
```

<a id="sym-1950370"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 12652 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceMultiDrawPropertiesEXT const & physicalDeviceMultiDrawPropertiesEXT) const
```

AST · строки 12652–12659

```
12654 Объявляет — std::size_t seed = 0;
12655 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMultiDrawPropertiesEXT.sType )
12656 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMultiDrawPropertiesEXT.pNext )
12657 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMultiDrawPropertiesEXT.maxMultiDrawCount )
12658 Возвращает seed
```

<a id="sym-1950371"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 12665 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceMultisampledRenderToSingleSampledFeaturesEXT const & physicalDeviceMultisampledRenderToSingleSampledFeaturesEXT) const
```

AST · строки 12665–12673

```
12668 Объявляет — std::size_t seed = 0;
12669 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMultisampledRenderToSingleSampledFeaturesEXT.sType )
12670 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMultisampledRenderToSingleSampledFeaturesEXT.pNext )
12671 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMultisampledRenderToSingleSampledFeaturesEXT.multisampledRenderToSingleSampled )
12672 Возвращает seed
```

<a id="sym-1950372"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 12679 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceMultiviewFeatures const & physicalDeviceMultiviewFeatures) const
```

AST · строки 12679–12688

```
12681 Объявляет — std::size_t seed = 0;
12682 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMultiviewFeatures.sType )
12683 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMultiviewFeatures.pNext )
12684 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMultiviewFeatures.multiview )
12685 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMultiviewFeatures.multiviewGeometryShader )
12686 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMultiviewFeatures.multiviewTessellationShader )
12687 Возвращает seed
```

<a id="sym-1950373"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 12694 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceMultiviewPerViewAttributesPropertiesNVX const & physicalDeviceMultiviewPerViewAttributesPropertiesNVX) const
```

AST · строки 12694–12702

```
12697 Объявляет — std::size_t seed = 0;
12698 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMultiviewPerViewAttributesPropertiesNVX.sType )
12699 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMultiviewPerViewAttributesPropertiesNVX.pNext )
12700 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMultiviewPerViewAttributesPropertiesNVX.perViewPositionAllComponents )
12701 Возвращает seed
```

<a id="sym-1950374"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 12708 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceMultiviewPerViewRenderAreasFeaturesQCOM const & physicalDeviceMultiviewPerViewRenderAreasFeaturesQCOM) const
```

AST · строки 12708–12716

```
12711 Объявляет — std::size_t seed = 0;
12712 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMultiviewPerViewRenderAreasFeaturesQCOM.sType )
12713 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMultiviewPerViewRenderAreasFeaturesQCOM.pNext )
12714 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMultiviewPerViewRenderAreasFeaturesQCOM.multiviewPerViewRenderAreas )
12715 Возвращает seed
```

<a id="sym-1950375"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 12723 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceMultiviewPerViewViewportsFeaturesQCOM const & physicalDeviceMultiviewPerViewViewportsFeaturesQCOM) const
```

AST · строки 12723–12731

```
12726 Объявляет — std::size_t seed = 0;
12727 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMultiviewPerViewViewportsFeaturesQCOM.sType )
12728 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMultiviewPerViewViewportsFeaturesQCOM.pNext )
12729 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMultiviewPerViewViewportsFeaturesQCOM.multiviewPerViewViewports )
12730 Возвращает seed
```

<a id="sym-1950376"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 12737 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceMultiviewProperties const & physicalDeviceMultiviewProperties) const
```

AST · строки 12737–12745

```
12739 Объявляет — std::size_t seed = 0;
12740 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMultiviewProperties.sType )
12741 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMultiviewProperties.pNext )
12742 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMultiviewProperties.maxMultiviewViewCount )
12743 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMultiviewProperties.maxMultiviewInstanceIndex )
12744 Возвращает seed
```

<a id="sym-1950377"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 12751 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceMutableDescriptorTypeFeaturesEXT const & physicalDeviceMutableDescriptorTypeFeaturesEXT) const
```

AST · строки 12751–12759

```
12754 Объявляет — std::size_t seed = 0;
12755 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMutableDescriptorTypeFeaturesEXT.sType )
12756 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMutableDescriptorTypeFeaturesEXT.pNext )
12757 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceMutableDescriptorTypeFeaturesEXT.mutableDescriptorType )
12758 Возвращает seed
```

<a id="sym-1950378"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 12765 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceNestedCommandBufferFeaturesEXT const & physicalDeviceNestedCommandBufferFeaturesEXT) const
```

AST · строки 12765–12775

```
12768 Объявляет — std::size_t seed = 0;
12769 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceNestedCommandBufferFeaturesEXT.sType )
12770 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceNestedCommandBufferFeaturesEXT.pNext )
12771 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceNestedCommandBufferFeaturesEXT.nestedCommandBuffer )
12772 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceNestedCommandBufferFeaturesEXT.nestedCommandBufferRendering )
12773 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceNestedCommandBufferFeaturesEXT.nestedCommandBufferSimultaneousUse )
12774 Возвращает seed
```

<a id="sym-1950379"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 12781 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceNestedCommandBufferPropertiesEXT const & physicalDeviceNestedCommandBufferPropertiesEXT) const
```

AST · строки 12781–12789

```
12784 Объявляет — std::size_t seed = 0;
12785 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceNestedCommandBufferPropertiesEXT.sType )
12786 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceNestedCommandBufferPropertiesEXT.pNext )
12787 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceNestedCommandBufferPropertiesEXT.maxCommandBufferNestingLevel )
12788 Возвращает seed
```

<a id="sym-1950380"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 12795 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceNonSeamlessCubeMapFeaturesEXT const & physicalDeviceNonSeamlessCubeMapFeaturesEXT) const
```

AST · строки 12795–12803

```
12798 Объявляет — std::size_t seed = 0;
12799 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceNonSeamlessCubeMapFeaturesEXT.sType )
12800 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceNonSeamlessCubeMapFeaturesEXT.pNext )
12801 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceNonSeamlessCubeMapFeaturesEXT.nonSeamlessCubeMap )
12802 Возвращает seed
```

<a id="sym-1950381"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 12810 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceOpacityMicromapFeaturesEXT const & physicalDeviceOpacityMicromapFeaturesEXT) const
```

AST · строки 12810–12819

```
12812 Объявляет — std::size_t seed = 0;
12813 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceOpacityMicromapFeaturesEXT.sType )
12814 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceOpacityMicromapFeaturesEXT.pNext )
12815 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceOpacityMicromapFeaturesEXT.micromap )
12816 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceOpacityMicromapFeaturesEXT.micromapCaptureReplay )
12817 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceOpacityMicromapFeaturesEXT.micromapHostCommands )
12818 Возвращает seed
```

<a id="sym-1950382"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 12825 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceOpacityMicromapPropertiesEXT const & physicalDeviceOpacityMicromapPropertiesEXT) const
```

AST · строки 12825–12834

```
12828 Объявляет — std::size_t seed = 0;
12829 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceOpacityMicromapPropertiesEXT.sType )
12830 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceOpacityMicromapPropertiesEXT.pNext )
12831 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceOpacityMicromapPropertiesEXT.maxOpacity2StateSubdivisionLevel )
12832 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceOpacityMicromapPropertiesEXT.maxOpacity4StateSubdivisionLevel )
12833 Возвращает seed
```

<a id="sym-1950383"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 12840 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceOpticalFlowFeaturesNV const & physicalDeviceOpticalFlowFeaturesNV) const
```

AST · строки 12840–12847

```
12842 Объявляет — std::size_t seed = 0;
12843 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceOpticalFlowFeaturesNV.sType )
12844 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceOpticalFlowFeaturesNV.pNext )
12845 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceOpticalFlowFeaturesNV.opticalFlow )
12846 Возвращает seed
```

<a id="sym-1950384"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 12854 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceOpticalFlowPropertiesNV const & physicalDeviceOpticalFlowPropertiesNV) const
```

AST · строки 12854–12871

```
12856 Объявляет — std::size_t seed = 0;
12857 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceOpticalFlowPropertiesNV.sType )
12858 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceOpticalFlowPropertiesNV.pNext )
12859 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceOpticalFlowPropertiesNV.supportedOutputGridSizes )
12860 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceOpticalFlowPropertiesNV.supportedHintGridSizes )
12861 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceOpticalFlowPropertiesNV.hintSupported )
12862 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceOpticalFlowPropertiesNV.costSupported )
12863 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceOpticalFlowPropertiesNV.bidirectionalFlowSupported )
12864 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceOpticalFlowPropertiesNV.globalFlowSupported )
12865 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceOpticalFlowPropertiesNV.minWidth )
12866 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceOpticalFlowPropertiesNV.minHeight )
12867 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceOpticalFlowPropertiesNV.maxWidth )
12868 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceOpticalFlowPropertiesNV.maxHeight )
12869 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceOpticalFlowPropertiesNV.maxNumRegionsOfInterest )
12870 Возвращает seed
```

<a id="sym-1950385"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 12878 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDevicePCIBusInfoPropertiesEXT const & physicalDevicePCIBusInfoPropertiesEXT) const
```

AST · строки 12878–12888

```
12880 Объявляет — std::size_t seed = 0;
12881 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePCIBusInfoPropertiesEXT.sType )
12882 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePCIBusInfoPropertiesEXT.pNext )
12883 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePCIBusInfoPropertiesEXT.pciDomain )
12884 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePCIBusInfoPropertiesEXT.pciBus )
12885 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePCIBusInfoPropertiesEXT.pciDevice )
12886 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePCIBusInfoPropertiesEXT.pciFunction )
12887 Возвращает seed
```

<a id="sym-1950386"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 12895 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDevicePageableDeviceLocalMemoryFeaturesEXT const & physicalDevicePageableDeviceLocalMemoryFeaturesEXT) const
```

AST · строки 12895–12903

```
12898 Объявляет — std::size_t seed = 0;
12899 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePageableDeviceLocalMemoryFeaturesEXT.sType )
12900 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePageableDeviceLocalMemoryFeaturesEXT.pNext )
12901 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePageableDeviceLocalMemoryFeaturesEXT.pageableDeviceLocalMemory )
12902 Возвращает seed
```

<a id="sym-1950387"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 12909 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDevicePartitionedAccelerationStructureFeaturesNV const & physicalDevicePartitionedAccelerationStructureFeaturesNV) const
```

AST · строки 12909–12917

```
12912 Объявляет — std::size_t seed = 0;
12913 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePartitionedAccelerationStructureFeaturesNV.sType )
12914 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePartitionedAccelerationStructureFeaturesNV.pNext )
12915 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePartitionedAccelerationStructureFeaturesNV.partitionedAccelerationStructure )
12916 Возвращает seed
```

<a id="sym-1950388"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 12923 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDevicePartitionedAccelerationStructurePropertiesNV const & physicalDevicePartitionedAccelerationStructurePropertiesNV) const
```

AST · строки 12923–12931

```
12926 Объявляет — std::size_t seed = 0;
12927 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePartitionedAccelerationStructurePropertiesNV.sType )
12928 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePartitionedAccelerationStructurePropertiesNV.pNext )
12929 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePartitionedAccelerationStructurePropertiesNV.maxPartitionCount )
12930 Возвращает seed
```

<a id="sym-1950389"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 12937 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDevicePerStageDescriptorSetFeaturesNV const & physicalDevicePerStageDescriptorSetFeaturesNV) const
```

AST · строки 12937–12946

```
12940 Объявляет — std::size_t seed = 0;
12941 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePerStageDescriptorSetFeaturesNV.sType )
12942 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePerStageDescriptorSetFeaturesNV.pNext )
12943 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePerStageDescriptorSetFeaturesNV.perStageDescriptorSet )
12944 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePerStageDescriptorSetFeaturesNV.dynamicPipelineLayout )
12945 Возвращает seed
```

<a id="sym-1950390"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 12952 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDevicePerformanceCountersByRegionFeaturesARM const & physicalDevicePerformanceCountersByRegionFeaturesARM) const
```

AST · строки 12952–12960

```
12955 Объявляет — std::size_t seed = 0;
12956 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePerformanceCountersByRegionFeaturesARM.sType )
12957 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePerformanceCountersByRegionFeaturesARM.pNext )
12958 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePerformanceCountersByRegionFeaturesARM.performanceCountersByRegion )
12959 Возвращает seed
```

<a id="sym-1950391"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 12966 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDevicePerformanceCountersByRegionPropertiesARM const & physicalDevicePerformanceCountersByRegionPropertiesARM) const
```

AST · строки 12966–12978

```
12969 Объявляет — std::size_t seed = 0;
12970 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePerformanceCountersByRegionPropertiesARM.sType )
12971 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePerformanceCountersByRegionPropertiesARM.pNext )
12972 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePerformanceCountersByRegionPropertiesARM.maxPerRegionPerformanceCounters )
12973 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePerformanceCountersByRegionPropertiesARM.performanceCounterRegionSize )
12974 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePerformanceCountersByRegionPropertiesARM.rowStrideAlignment )
12975 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePerformanceCountersByRegionPropertiesARM.regionAlignment )
12976 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePerformanceCountersByRegionPropertiesARM.identityTransformOrder )
12977 Возвращает seed
```

<a id="sym-1950392"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 12985 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDevicePerformanceQueryFeaturesKHR const & physicalDevicePerformanceQueryFeaturesKHR) const
```

AST · строки 12985–12993

```
12987 Объявляет — std::size_t seed = 0;
12988 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePerformanceQueryFeaturesKHR.sType )
12989 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePerformanceQueryFeaturesKHR.pNext )
12990 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePerformanceQueryFeaturesKHR.performanceCounterQueryPools )
12991 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePerformanceQueryFeaturesKHR.performanceCounterMultipleQueryPools )
12992 Возвращает seed
```

<a id="sym-1950393"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 12999 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDevicePerformanceQueryPropertiesKHR const & physicalDevicePerformanceQueryPropertiesKHR) const
```

AST · строки 12999–13007

```
13002 Объявляет — std::size_t seed = 0;
13003 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePerformanceQueryPropertiesKHR.sType )
13004 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePerformanceQueryPropertiesKHR.pNext )
13005 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePerformanceQueryPropertiesKHR.allowCommandBufferQueryCopies )
13006 Возвращает seed
```

<a id="sym-1950394"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 13014 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDevicePipelineBinaryFeaturesKHR const & physicalDevicePipelineBinaryFeaturesKHR) const
```

AST · строки 13014–13021

```
13016 Объявляет — std::size_t seed = 0;
13017 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePipelineBinaryFeaturesKHR.sType )
13018 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePipelineBinaryFeaturesKHR.pNext )
13019 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePipelineBinaryFeaturesKHR.pipelineBinaries )
13020 Возвращает seed
```

<a id="sym-1950395"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 13028 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDevicePipelineBinaryPropertiesKHR const & physicalDevicePipelineBinaryPropertiesKHR) const
```

AST · строки 13028–13039

```
13030 Объявляет — std::size_t seed = 0;
13031 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePipelineBinaryPropertiesKHR.sType )
13032 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePipelineBinaryPropertiesKHR.pNext )
13033 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePipelineBinaryPropertiesKHR.pipelineBinaryInternalCache )
13034 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePipelineBinaryPropertiesKHR.pipelineBinaryInternalCacheControl )
13035 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePipelineBinaryPropertiesKHR.pipelineBinaryPrefersInternalCache )
13036 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePipelineBinaryPropertiesKHR.pipelineBinaryPrecompiledInternalCache )
13037 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePipelineBinaryPropertiesKHR.pipelineBinaryCompressedData )
13038 Возвращает seed
```

<a id="sym-1950396"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 13045 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDevicePipelineCacheIncrementalModeFeaturesSEC const & physicalDevicePipelineCacheIncrementalModeFeaturesSEC) const
```

AST · строки 13045–13053

```
13048 Объявляет — std::size_t seed = 0;
13049 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePipelineCacheIncrementalModeFeaturesSEC.sType )
13050 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePipelineCacheIncrementalModeFeaturesSEC.pNext )
13051 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePipelineCacheIncrementalModeFeaturesSEC.pipelineCacheIncrementalMode )
13052 Возвращает seed
```

<a id="sym-1950397"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 13060 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDevicePipelineCreationCacheControlFeatures const & physicalDevicePipelineCreationCacheControlFeatures) const
```

AST · строки 13060–13068

```
13063 Объявляет — std::size_t seed = 0;
13064 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePipelineCreationCacheControlFeatures.sType )
13065 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePipelineCreationCacheControlFeatures.pNext )
13066 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePipelineCreationCacheControlFeatures.pipelineCreationCacheControl )
13067 Возвращает seed
```

<a id="sym-1950398"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 13074 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDevicePipelineExecutablePropertiesFeaturesKHR const & physicalDevicePipelineExecutablePropertiesFeaturesKHR) const
```

AST · строки 13074–13082

```
13077 Объявляет — std::size_t seed = 0;
13078 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePipelineExecutablePropertiesFeaturesKHR.sType )
13079 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePipelineExecutablePropertiesFeaturesKHR.pNext )
13080 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePipelineExecutablePropertiesFeaturesKHR.pipelineExecutableInfo )
13081 Возвращает seed
```

<a id="sym-1950399"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 13088 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDevicePipelineLibraryGroupHandlesFeaturesEXT const & physicalDevicePipelineLibraryGroupHandlesFeaturesEXT) const
```

AST · строки 13088–13096

```
13091 Объявляет — std::size_t seed = 0;
13092 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePipelineLibraryGroupHandlesFeaturesEXT.sType )
13093 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePipelineLibraryGroupHandlesFeaturesEXT.pNext )
13094 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePipelineLibraryGroupHandlesFeaturesEXT.pipelineLibraryGroupHandles )
13095 Возвращает seed
```

<a id="sym-1950400"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 13102 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDevicePipelineOpacityMicromapFeaturesARM const & physicalDevicePipelineOpacityMicromapFeaturesARM) const
```

AST · строки 13102–13110

```
13105 Объявляет — std::size_t seed = 0;
13106 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePipelineOpacityMicromapFeaturesARM.sType )
13107 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePipelineOpacityMicromapFeaturesARM.pNext )
13108 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePipelineOpacityMicromapFeaturesARM.pipelineOpacityMicromap )
13109 Возвращает seed
```

<a id="sym-1950401"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 13116 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDevicePipelinePropertiesFeaturesEXT const & physicalDevicePipelinePropertiesFeaturesEXT) const
```

AST · строки 13116–13124

```
13119 Объявляет — std::size_t seed = 0;
13120 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePipelinePropertiesFeaturesEXT.sType )
13121 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePipelinePropertiesFeaturesEXT.pNext )
13122 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePipelinePropertiesFeaturesEXT.pipelinePropertiesIdentifier )
13123 Возвращает seed
```

<a id="sym-1950402"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 13130 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDevicePipelineProtectedAccessFeatures const & physicalDevicePipelineProtectedAccessFeatures) const
```

AST · строки 13130–13138

```
13133 Объявляет — std::size_t seed = 0;
13134 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePipelineProtectedAccessFeatures.sType )
13135 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePipelineProtectedAccessFeatures.pNext )
13136 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePipelineProtectedAccessFeatures.pipelineProtectedAccess )
13137 Возвращает seed
```

<a id="sym-1950403"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 13145 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDevicePipelineRobustnessFeatures const & physicalDevicePipelineRobustnessFeatures) const
```

AST · строки 13145–13152

```
13147 Объявляет — std::size_t seed = 0;
13148 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePipelineRobustnessFeatures.sType )
13149 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePipelineRobustnessFeatures.pNext )
13150 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePipelineRobustnessFeatures.pipelineRobustness )
13151 Возвращает seed
```

<a id="sym-1950404"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 13158 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDevicePipelineRobustnessProperties const & physicalDevicePipelineRobustnessProperties) const
```

AST · строки 13158–13169

```
13161 Объявляет — std::size_t seed = 0;
13162 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePipelineRobustnessProperties.sType )
13163 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePipelineRobustnessProperties.pNext )
13164 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePipelineRobustnessProperties.defaultRobustnessStorageBuffers )
13165 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePipelineRobustnessProperties.defaultRobustnessUniformBuffers )
13166 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePipelineRobustnessProperties.defaultRobustnessVertexInputs )
13167 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePipelineRobustnessProperties.defaultRobustnessImages )
13168 Возвращает seed
```

<a id="sym-1950405"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 13176 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDevicePointClippingProperties const & physicalDevicePointClippingProperties) const
```

AST · строки 13176–13183

```
13178 Объявляет — std::size_t seed = 0;
13179 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePointClippingProperties.sType )
13180 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePointClippingProperties.pNext )
13181 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePointClippingProperties.pointClippingBehavior )
13182 Возвращает seed
```

<a id="sym-1950406"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 13190 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDevicePortabilitySubsetFeaturesKHR const & physicalDevicePortabilitySubsetFeaturesKHR) const
```

AST · строки 13190–13212

```
13193 Объявляет — std::size_t seed = 0;
13194 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePortabilitySubsetFeaturesKHR.sType )
13195 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePortabilitySubsetFeaturesKHR.pNext )
13196 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePortabilitySubsetFeaturesKHR.constantAlphaColorBlendFactors )
13197 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePortabilitySubsetFeaturesKHR.events )
13198 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePortabilitySubsetFeaturesKHR.imageViewFormatReinterpretation )
13199 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePortabilitySubsetFeaturesKHR.imageViewFormatSwizzle )
13200 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePortabilitySubsetFeaturesKHR.imageView2DOn3DImage )
13201 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePortabilitySubsetFeaturesKHR.multisampleArrayImage )
13202 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePortabilitySubsetFeaturesKHR.mutableComparisonSamplers )
13203 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePortabilitySubsetFeaturesKHR.pointPolygons )
13204 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePortabilitySubsetFeaturesKHR.samplerMipLodBias )
13205 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePortabilitySubsetFeaturesKHR.separateStencilMaskRef )
13206 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePortabilitySubsetFeaturesKHR.shaderSampleRateInterpolationFunctions )
13207 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePortabilitySubsetFeaturesKHR.tessellationIsolines )
13208 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePortabilitySubsetFeaturesKHR.tessellationPointMode )
13209 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePortabilitySubsetFeaturesKHR.triangleFans )
13210 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePortabilitySubsetFeaturesKHR.vertexAttributeAccessBeyondStride )
13211 Возвращает seed
```

<a id="sym-1950407"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 13220 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDevicePortabilitySubsetPropertiesKHR const & physicalDevicePortabilitySubsetPropertiesKHR) const
```

AST · строки 13220–13228

```
13223 Объявляет — std::size_t seed = 0;
13224 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePortabilitySubsetPropertiesKHR.sType )
13225 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePortabilitySubsetPropertiesKHR.pNext )
13226 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePortabilitySubsetPropertiesKHR.minVertexInputBindingStrideAlignment )
13227 Возвращает seed
```

<a id="sym-1950408"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 13236 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDevicePresentBarrierFeaturesNV const & physicalDevicePresentBarrierFeaturesNV) const
```

AST · строки 13236–13243

```
13238 Объявляет — std::size_t seed = 0;
13239 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePresentBarrierFeaturesNV.sType )
13240 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePresentBarrierFeaturesNV.pNext )
13241 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePresentBarrierFeaturesNV.presentBarrier )
13242 Возвращает seed
```

<a id="sym-1950409"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 13249 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDevicePresentId2FeaturesKHR const & physicalDevicePresentId2FeaturesKHR) const
```

AST · строки 13249–13256

```
13251 Объявляет — std::size_t seed = 0;
13252 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePresentId2FeaturesKHR.sType )
13253 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePresentId2FeaturesKHR.pNext )
13254 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePresentId2FeaturesKHR.presentId2 )
13255 Возвращает seed
```

<a id="sym-1950410"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 13262 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDevicePresentIdFeaturesKHR const & physicalDevicePresentIdFeaturesKHR) const
```

AST · строки 13262–13269

```
13264 Объявляет — std::size_t seed = 0;
13265 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePresentIdFeaturesKHR.sType )
13266 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePresentIdFeaturesKHR.pNext )
13267 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePresentIdFeaturesKHR.presentId )
13268 Возвращает seed
```

<a id="sym-1950411"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 13277 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDevicePresentMeteringFeaturesNV const & physicalDevicePresentMeteringFeaturesNV) const
```

AST · строки 13277–13284

```
13279 Объявляет — std::size_t seed = 0;
13280 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePresentMeteringFeaturesNV.sType )
13281 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePresentMeteringFeaturesNV.pNext )
13282 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePresentMeteringFeaturesNV.presentMetering )
13283 Возвращает seed
```

<a id="sym-1950412"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 13292 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDevicePresentModeFifoLatestReadyFeaturesKHR const & physicalDevicePresentModeFifoLatestReadyFeaturesKHR) const
```

AST · строки 13292–13300

```
13295 Объявляет — std::size_t seed = 0;
13296 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePresentModeFifoLatestReadyFeaturesKHR.sType )
13297 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePresentModeFifoLatestReadyFeaturesKHR.pNext )
13298 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePresentModeFifoLatestReadyFeaturesKHR.presentModeFifoLatestReady )
13299 Возвращает seed
```

<a id="sym-1950413"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 13307 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDevicePresentTimingFeaturesEXT const & physicalDevicePresentTimingFeaturesEXT) const
```

AST · строки 13307–13316

```
13309 Объявляет — std::size_t seed = 0;
13310 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePresentTimingFeaturesEXT.sType )
13311 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePresentTimingFeaturesEXT.pNext )
13312 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePresentTimingFeaturesEXT.presentTiming )
13313 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePresentTimingFeaturesEXT.presentAtAbsoluteTime )
13314 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePresentTimingFeaturesEXT.presentAtRelativeTime )
13315 Возвращает seed
```

<a id="sym-1950414"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 13323 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDevicePresentWait2FeaturesKHR const & physicalDevicePresentWait2FeaturesKHR) const
```

AST · строки 13323–13330

```
13325 Объявляет — std::size_t seed = 0;
13326 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePresentWait2FeaturesKHR.sType )
13327 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePresentWait2FeaturesKHR.pNext )
13328 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePresentWait2FeaturesKHR.presentWait2 )
13329 Возвращает seed
```

<a id="sym-1950415"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 13336 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDevicePresentWaitFeaturesKHR const & physicalDevicePresentWaitFeaturesKHR) const
```

AST · строки 13336–13343

```
13338 Объявляет — std::size_t seed = 0;
13339 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePresentWaitFeaturesKHR.sType )
13340 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePresentWaitFeaturesKHR.pNext )
13341 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePresentWaitFeaturesKHR.presentWait )
13342 Возвращает seed
```

<a id="sym-1950416"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 13349 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDevicePrimitiveTopologyListRestartFeaturesEXT const & physicalDevicePrimitiveTopologyListRestartFeaturesEXT) const
```

AST · строки 13349–13358

```
13352 Объявляет — std::size_t seed = 0;
13353 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePrimitiveTopologyListRestartFeaturesEXT.sType )
13354 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePrimitiveTopologyListRestartFeaturesEXT.pNext )
13355 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePrimitiveTopologyListRestartFeaturesEXT.primitiveTopologyListRestart )
13356 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePrimitiveTopologyListRestartFeaturesEXT.primitiveTopologyPatchListRestart )
13357 Возвращает seed
```

<a id="sym-1950417"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 13364 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDevicePrimitivesGeneratedQueryFeaturesEXT const & physicalDevicePrimitivesGeneratedQueryFeaturesEXT) const
```

AST · строки 13364–13374

```
13367 Объявляет — std::size_t seed = 0;
13368 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePrimitivesGeneratedQueryFeaturesEXT.sType )
13369 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePrimitivesGeneratedQueryFeaturesEXT.pNext )
13370 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePrimitivesGeneratedQueryFeaturesEXT.primitivesGeneratedQuery )
13371 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePrimitivesGeneratedQueryFeaturesEXT.primitivesGeneratedQueryWithRasterizerDiscard )
13372 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePrimitivesGeneratedQueryFeaturesEXT.primitivesGeneratedQueryWithNonZeroStreams )
13373 Возвращает seed
```

<a id="sym-1950418"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 13380 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDevicePrivateDataFeatures const & physicalDevicePrivateDataFeatures) const
```

AST · строки 13380–13387

```
13382 Объявляет — std::size_t seed = 0;
13383 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePrivateDataFeatures.sType )
13384 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePrivateDataFeatures.pNext )
13385 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePrivateDataFeatures.privateData )
13386 Возвращает seed
```

<a id="sym-1950419"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 13394 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceProtectedMemoryFeatures const & physicalDeviceProtectedMemoryFeatures) const
```

AST · строки 13394–13401

```
13396 Объявляет — std::size_t seed = 0;
13397 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceProtectedMemoryFeatures.sType )
13398 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceProtectedMemoryFeatures.pNext )
13399 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceProtectedMemoryFeatures.protectedMemory )
13400 Возвращает seed
```

<a id="sym-1950420"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 13408 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceProtectedMemoryProperties const & physicalDeviceProtectedMemoryProperties) const
```

AST · строки 13408–13415

```
13410 Объявляет — std::size_t seed = 0;
13411 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceProtectedMemoryProperties.sType )
13412 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceProtectedMemoryProperties.pNext )
13413 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceProtectedMemoryProperties.protectedNoFault )
13414 Возвращает seed
```

<a id="sym-1950421"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 13422 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceProvokingVertexFeaturesEXT const & physicalDeviceProvokingVertexFeaturesEXT) const
```

AST · строки 13422–13430

```
13424 Объявляет — std::size_t seed = 0;
13425 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceProvokingVertexFeaturesEXT.sType )
13426 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceProvokingVertexFeaturesEXT.pNext )
13427 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceProvokingVertexFeaturesEXT.provokingVertexLast )
13428 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceProvokingVertexFeaturesEXT.transformFeedbackPreservesProvokingVertex )
13429 Возвращает seed
```

<a id="sym-1950422"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 13436 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceProvokingVertexPropertiesEXT const & physicalDeviceProvokingVertexPropertiesEXT) const
```

AST · строки 13436–13445

```
13439 Объявляет — std::size_t seed = 0;
13440 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceProvokingVertexPropertiesEXT.sType )
13441 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceProvokingVertexPropertiesEXT.pNext )
13442 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceProvokingVertexPropertiesEXT.provokingVertexModePerPipeline )
13443 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceProvokingVertexPropertiesEXT.transformFeedbackPreservesTriangleFanProvokingVertex )
13444 Возвращает seed
```

<a id="sym-1950423"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 13452 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDevicePushConstantBankFeaturesNV const & physicalDevicePushConstantBankFeaturesNV) const
```

AST · строки 13452–13459

```
13454 Объявляет — std::size_t seed = 0;
13455 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePushConstantBankFeaturesNV.sType )
13456 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePushConstantBankFeaturesNV.pNext )
13457 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePushConstantBankFeaturesNV.pushConstantBank )
13458 Возвращает seed
```

<a id="sym-1950424"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 13465 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDevicePushConstantBankPropertiesNV const & physicalDevicePushConstantBankPropertiesNV) const
```

AST · строки 13465–13476

```
13468 Объявляет — std::size_t seed = 0;
13469 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePushConstantBankPropertiesNV.sType )
13470 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePushConstantBankPropertiesNV.pNext )
13471 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePushConstantBankPropertiesNV.maxGraphicsPushConstantBanks )
13472 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePushConstantBankPropertiesNV.maxComputePushConstantBanks )
13473 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePushConstantBankPropertiesNV.maxGraphicsPushDataBanks )
13474 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePushConstantBankPropertiesNV.maxComputePushDataBanks )
13475 Возвращает seed
```

<a id="sym-1950425"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 13483 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDevicePushDescriptorProperties const & physicalDevicePushDescriptorProperties) const
```

AST · строки 13483–13490

```
13485 Объявляет — std::size_t seed = 0;
13486 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePushDescriptorProperties.sType )
13487 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePushDescriptorProperties.pNext )
13488 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDevicePushDescriptorProperties.maxPushDescriptors )
13489 Возвращает seed
```

<a id="sym-1950426"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 13496 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceQueueFamilyDataGraphProcessingEngineInfoARM const & physicalDeviceQueueFamilyDataGraphProcessingEngineInfoARM) const
```

AST · строки 13496–13505

```
13499 Объявляет — std::size_t seed = 0;
13500 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceQueueFamilyDataGraphProcessingEngineInfoARM.sType )
13501 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceQueueFamilyDataGraphProcessingEngineInfoARM.pNext )
13502 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceQueueFamilyDataGraphProcessingEngineInfoARM.queueFamilyIndex )
13503 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceQueueFamilyDataGraphProcessingEngineInfoARM.engineType )
13504 Возвращает seed
```

<a id="sym-1950427"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 13512 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceRGBA10X6FormatsFeaturesEXT const & physicalDeviceRGBA10X6FormatsFeaturesEXT) const
```

AST · строки 13512–13519

```
13514 Объявляет — std::size_t seed = 0;
13515 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceRGBA10X6FormatsFeaturesEXT.sType )
13516 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceRGBA10X6FormatsFeaturesEXT.pNext )
13517 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceRGBA10X6FormatsFeaturesEXT.formatRgba10x6WithoutYCbCrSampler )
13518 Возвращает seed
```

<a id="sym-1950428"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 13525 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceRasterizationOrderAttachmentAccessFeaturesEXT const & physicalDeviceRasterizationOrderAttachmentAccessFeaturesEXT) const
```

AST · строки 13525–13535

```
13528 Объявляет — std::size_t seed = 0;
13529 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceRasterizationOrderAttachmentAccessFeaturesEXT.sType )
13530 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceRasterizationOrderAttachmentAccessFeaturesEXT.pNext )
13531 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceRasterizationOrderAttachmentAccessFeaturesEXT.rasterizationOrderColorAttachmentAccess )
13532 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceRasterizationOrderAttachmentAccessFeaturesEXT.rasterizationOrderDepthAttachmentAccess )
13533 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceRasterizationOrderAttachmentAccessFeaturesEXT.rasterizationOrderStencilAttachmentAccess )
13534 Возвращает seed
```

<a id="sym-1950429"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 13542 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceRawAccessChainsFeaturesNV const & physicalDeviceRawAccessChainsFeaturesNV) const
```

AST · строки 13542–13549

```
13544 Объявляет — std::size_t seed = 0;
13545 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceRawAccessChainsFeaturesNV.sType )
13546 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceRawAccessChainsFeaturesNV.pNext )
13547 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceRawAccessChainsFeaturesNV.shaderRawAccessChains )
13548 Возвращает seed
```

<a id="sym-1950430"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 13555 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceRayQueryFeaturesKHR const & physicalDeviceRayQueryFeaturesKHR) const
```

AST · строки 13555–13562

```
13557 Объявляет — std::size_t seed = 0;
13558 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceRayQueryFeaturesKHR.sType )
13559 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceRayQueryFeaturesKHR.pNext )
13560 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceRayQueryFeaturesKHR.rayQuery )
13561 Возвращает seed
```

<a id="sym-1950431"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 13568 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceRayTracingInvocationReorderFeaturesEXT const & physicalDeviceRayTracingInvocationReorderFeaturesEXT) const
```

AST · строки 13568–13576

```
13571 Объявляет — std::size_t seed = 0;
13572 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceRayTracingInvocationReorderFeaturesEXT.sType )
13573 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceRayTracingInvocationReorderFeaturesEXT.pNext )
13574 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceRayTracingInvocationReorderFeaturesEXT.rayTracingInvocationReorder )
13575 Возвращает seed
```

<a id="sym-1950432"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 13583 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceRayTracingInvocationReorderFeaturesNV const & physicalDeviceRayTracingInvocationReorderFeaturesNV) const
```

AST · строки 13583–13591

```
13586 Объявляет — std::size_t seed = 0;
13587 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceRayTracingInvocationReorderFeaturesNV.sType )
13588 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceRayTracingInvocationReorderFeaturesNV.pNext )
13589 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceRayTracingInvocationReorderFeaturesNV.rayTracingInvocationReorder )
13590 Возвращает seed
```

<a id="sym-1950433"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 13597 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceRayTracingInvocationReorderPropertiesEXT const & physicalDeviceRayTracingInvocationReorderPropertiesEXT) const
```

AST · строки 13597–13606

```
13600 Объявляет — std::size_t seed = 0;
13601 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceRayTracingInvocationReorderPropertiesEXT.sType )
13602 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceRayTracingInvocationReorderPropertiesEXT.pNext )
13603 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceRayTracingInvocationReorderPropertiesEXT.rayTracingInvocationReorderReorderingHint )
13604 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceRayTracingInvocationReorderPropertiesEXT.maxShaderBindingTableRecordIndex )
13605 Возвращает seed
```

<a id="sym-1950434"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 13612 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceRayTracingInvocationReorderPropertiesNV const & physicalDeviceRayTracingInvocationReorderPropertiesNV) const
```

AST · строки 13612–13620

```
13615 Объявляет — std::size_t seed = 0;
13616 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceRayTracingInvocationReorderPropertiesNV.sType )
13617 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceRayTracingInvocationReorderPropertiesNV.pNext )
13618 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceRayTracingInvocationReorderPropertiesNV.rayTracingInvocationReorderReorderingHint )
13619 Возвращает seed
```

<a id="sym-1950435"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 13626 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceRayTracingLinearSweptSpheresFeaturesNV const & physicalDeviceRayTracingLinearSweptSpheresFeaturesNV) const
```

AST · строки 13626–13635

```
13629 Объявляет — std::size_t seed = 0;
13630 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceRayTracingLinearSweptSpheresFeaturesNV.sType )
13631 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceRayTracingLinearSweptSpheresFeaturesNV.pNext )
13632 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceRayTracingLinearSweptSpheresFeaturesNV.spheres )
13633 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceRayTracingLinearSweptSpheresFeaturesNV.linearSweptSpheres )
13634 Возвращает seed
```

<a id="sym-1950436"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 13641 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceRayTracingMaintenance1FeaturesKHR const & physicalDeviceRayTracingMaintenance1FeaturesKHR) const
```

AST · строки 13641–13650

```
13644 Объявляет — std::size_t seed = 0;
13645 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceRayTracingMaintenance1FeaturesKHR.sType )
13646 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceRayTracingMaintenance1FeaturesKHR.pNext )
13647 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceRayTracingMaintenance1FeaturesKHR.rayTracingMaintenance1 )
13648 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceRayTracingMaintenance1FeaturesKHR.rayTracingPipelineTraceRaysIndirect2 )
13649 Возвращает seed
```

<a id="sym-1950437"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 13656 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceRayTracingMotionBlurFeaturesNV const & physicalDeviceRayTracingMotionBlurFeaturesNV) const
```

AST · строки 13656–13665

```
13659 Объявляет — std::size_t seed = 0;
13660 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceRayTracingMotionBlurFeaturesNV.sType )
13661 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceRayTracingMotionBlurFeaturesNV.pNext )
13662 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceRayTracingMotionBlurFeaturesNV.rayTracingMotionBlur )
13663 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceRayTracingMotionBlurFeaturesNV.rayTracingMotionBlurPipelineTraceRaysIndirect )
13664 Возвращает seed
```

<a id="sym-1950438"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 13671 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceRayTracingPipelineFeaturesKHR const & physicalDeviceRayTracingPipelineFeaturesKHR) const
```

AST · строки 13671–13683

```
13674 Объявляет — std::size_t seed = 0;
13675 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceRayTracingPipelineFeaturesKHR.sType )
13676 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceRayTracingPipelineFeaturesKHR.pNext )
13677 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceRayTracingPipelineFeaturesKHR.rayTracingPipeline )
13678 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceRayTracingPipelineFeaturesKHR.rayTracingPipelineShaderGroupHandleCaptureReplay )
13679 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceRayTracingPipelineFeaturesKHR.rayTracingPipelineShaderGroupHandleCaptureReplayMixed )
13680 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceRayTracingPipelineFeaturesKHR.rayTracingPipelineTraceRaysIndirect )
13681 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceRayTracingPipelineFeaturesKHR.rayTraversalPrimitiveCulling )
13682 Возвращает seed
```

<a id="sym-1950439"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 13689 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceRayTracingPipelinePropertiesKHR const & physicalDeviceRayTracingPipelinePropertiesKHR) const
```

AST · строки 13689–13704

```
13692 Объявляет — std::size_t seed = 0;
13693 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceRayTracingPipelinePropertiesKHR.sType )
13694 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceRayTracingPipelinePropertiesKHR.pNext )
13695 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceRayTracingPipelinePropertiesKHR.shaderGroupHandleSize )
13696 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceRayTracingPipelinePropertiesKHR.maxRayRecursionDepth )
13697 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceRayTracingPipelinePropertiesKHR.maxShaderGroupStride )
13698 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceRayTracingPipelinePropertiesKHR.shaderGroupBaseAlignment )
13699 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceRayTracingPipelinePropertiesKHR.shaderGroupHandleCaptureReplaySize )
13700 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceRayTracingPipelinePropertiesKHR.maxRayDispatchInvocationCount )
13701 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceRayTracingPipelinePropertiesKHR.shaderGroupHandleAlignment )
13702 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceRayTracingPipelinePropertiesKHR.maxRayHitAttributeSize )
13703 Возвращает seed
```

<a id="sym-1950440"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 13710 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceRayTracingPositionFetchFeaturesKHR const & physicalDeviceRayTracingPositionFetchFeaturesKHR) const
```

AST · строки 13710–13718

```
13713 Объявляет — std::size_t seed = 0;
13714 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceRayTracingPositionFetchFeaturesKHR.sType )
13715 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceRayTracingPositionFetchFeaturesKHR.pNext )
13716 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceRayTracingPositionFetchFeaturesKHR.rayTracingPositionFetch )
13717 Возвращает seed
```

<a id="sym-1950441"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 13724 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceRayTracingPropertiesNV const & physicalDeviceRayTracingPropertiesNV) const
```

AST · строки 13724–13738

```
13726 Объявляет — std::size_t seed = 0;
13727 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceRayTracingPropertiesNV.sType )
13728 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceRayTracingPropertiesNV.pNext )
13729 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceRayTracingPropertiesNV.shaderGroupHandleSize )
13730 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceRayTracingPropertiesNV.maxRecursionDepth )
13731 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceRayTracingPropertiesNV.maxShaderGroupStride )
13732 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceRayTracingPropertiesNV.shaderGroupBaseAlignment )
13733 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceRayTracingPropertiesNV.maxGeometryCount )
13734 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceRayTracingPropertiesNV.maxInstanceCount )
13735 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceRayTracingPropertiesNV.maxTriangleCount )
13736 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceRayTracingPropertiesNV.maxDescriptorSetAccelerationStructures )
13737 Возвращает seed
```

<a id="sym-1950442"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 13744 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceRayTracingValidationFeaturesNV const & physicalDeviceRayTracingValidationFeaturesNV) const
```

AST · строки 13744–13752

```
13747 Объявляет — std::size_t seed = 0;
13748 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceRayTracingValidationFeaturesNV.sType )
13749 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceRayTracingValidationFeaturesNV.pNext )
13750 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceRayTracingValidationFeaturesNV.rayTracingValidation )
13751 Возвращает seed
```

<a id="sym-1950443"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 13758 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceRelaxedLineRasterizationFeaturesIMG const & physicalDeviceRelaxedLineRasterizationFeaturesIMG) const
```

AST · строки 13758–13766

```
13761 Объявляет — std::size_t seed = 0;
13762 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceRelaxedLineRasterizationFeaturesIMG.sType )
13763 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceRelaxedLineRasterizationFeaturesIMG.pNext )
13764 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceRelaxedLineRasterizationFeaturesIMG.relaxedLineRasterization )
13765 Возвращает seed
```

<a id="sym-1950444"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 13772 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceRenderPassStripedFeaturesARM const & physicalDeviceRenderPassStripedFeaturesARM) const
```

AST · строки 13772–13780

```
13775 Объявляет — std::size_t seed = 0;
13776 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceRenderPassStripedFeaturesARM.sType )
13777 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceRenderPassStripedFeaturesARM.pNext )
13778 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceRenderPassStripedFeaturesARM.renderPassStriped )
13779 Возвращает seed
```

<a id="sym-1950445"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 13786 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceRenderPassStripedPropertiesARM const & physicalDeviceRenderPassStripedPropertiesARM) const
```

AST · строки 13786–13795

```
13789 Объявляет — std::size_t seed = 0;
13790 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceRenderPassStripedPropertiesARM.sType )
13791 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceRenderPassStripedPropertiesARM.pNext )
13792 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceRenderPassStripedPropertiesARM.renderPassStripeGranularity )
13793 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceRenderPassStripedPropertiesARM.maxRenderPassStripes )
13794 Возвращает seed
```

<a id="sym-1950446"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 13802 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceRepresentativeFragmentTestFeaturesNV const & physicalDeviceRepresentativeFragmentTestFeaturesNV) const
```

AST · строки 13802–13810

```
13805 Объявляет — std::size_t seed = 0;
13806 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceRepresentativeFragmentTestFeaturesNV.sType )
13807 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceRepresentativeFragmentTestFeaturesNV.pNext )
13808 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceRepresentativeFragmentTestFeaturesNV.representativeFragmentTest )
13809 Возвращает seed
```

<a id="sym-1950447"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 13816 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceRobustness2FeaturesKHR const & physicalDeviceRobustness2FeaturesKHR) const
```

AST · строки 13816–13825

```
13818 Объявляет — std::size_t seed = 0;
13819 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceRobustness2FeaturesKHR.sType )
13820 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceRobustness2FeaturesKHR.pNext )
13821 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceRobustness2FeaturesKHR.robustBufferAccess2 )
13822 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceRobustness2FeaturesKHR.robustImageAccess2 )
13823 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceRobustness2FeaturesKHR.nullDescriptor )
13824 Возвращает seed
```

<a id="sym-1950448"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 13832 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceRobustness2PropertiesKHR const & physicalDeviceRobustness2PropertiesKHR) const
```

AST · строки 13832–13840

```
13834 Объявляет — std::size_t seed = 0;
13835 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceRobustness2PropertiesKHR.sType )
13836 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceRobustness2PropertiesKHR.pNext )
13837 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceRobustness2PropertiesKHR.robustStorageBufferAccessSizeAlignment )
13838 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceRobustness2PropertiesKHR.robustUniformBufferAccessSizeAlignment )
13839 Возвращает seed
```

<a id="sym-1950449"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 13846 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceSampleLocationsPropertiesEXT const & physicalDeviceSampleLocationsPropertiesEXT) const
```

AST · строки 13846–13861

```
13849 Объявляет — std::size_t seed = 0;
13850 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceSampleLocationsPropertiesEXT.sType )
13851 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceSampleLocationsPropertiesEXT.pNext )
13852 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceSampleLocationsPropertiesEXT.sampleLocationSampleCounts )
13853 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceSampleLocationsPropertiesEXT.maxSampleLocationGridSize )
13854 Цикл — for ( size_t i = 0; i < 2; ++i )
13856   Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceSampleLocationsPropertiesEXT.sampleLocationCoordinateRange[i] )
13858 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceSampleLocationsPropertiesEXT.sampleLocationSubPixelBits )
13859 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceSampleLocationsPropertiesEXT.variableSampleLocations )
13860 Возвращает seed
```

<a id="sym-1950450"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 13867 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceSamplerFilterMinmaxProperties const & physicalDeviceSamplerFilterMinmaxProperties) const
```

AST · строки 13867–13876

```
13870 Объявляет — std::size_t seed = 0;
13871 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceSamplerFilterMinmaxProperties.sType )
13872 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceSamplerFilterMinmaxProperties.pNext )
13873 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceSamplerFilterMinmaxProperties.filterMinmaxSingleComponentFormats )
13874 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceSamplerFilterMinmaxProperties.filterMinmaxImageComponentMapping )
13875 Возвращает seed
```

<a id="sym-1950451"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 13882 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceSamplerYcbcrConversionFeatures const & physicalDeviceSamplerYcbcrConversionFeatures) const
```

AST · строки 13882–13890

```
13885 Объявляет — std::size_t seed = 0;
13886 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceSamplerYcbcrConversionFeatures.sType )
13887 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceSamplerYcbcrConversionFeatures.pNext )
13888 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceSamplerYcbcrConversionFeatures.samplerYcbcrConversion )
13889 Возвращает seed
```

<a id="sym-1950452"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 13897 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceScalarBlockLayoutFeatures const & physicalDeviceScalarBlockLayoutFeatures) const
```

AST · строки 13897–13904

```
13899 Объявляет — std::size_t seed = 0;
13900 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceScalarBlockLayoutFeatures.sType )
13901 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceScalarBlockLayoutFeatures.pNext )
13902 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceScalarBlockLayoutFeatures.scalarBlockLayout )
13903 Возвращает seed
```

<a id="sym-1950453"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 13910 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceSchedulingControlsFeaturesARM const & physicalDeviceSchedulingControlsFeaturesARM) const
```

AST · строки 13910–13918

```
13913 Объявляет — std::size_t seed = 0;
13914 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceSchedulingControlsFeaturesARM.sType )
13915 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceSchedulingControlsFeaturesARM.pNext )
13916 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceSchedulingControlsFeaturesARM.schedulingControls )
13917 Возвращает seed
```

<a id="sym-1950454"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 13924 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceSchedulingControlsPropertiesARM const & physicalDeviceSchedulingControlsPropertiesARM) const
```

AST · строки 13924–13932

```
13927 Объявляет — std::size_t seed = 0;
13928 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceSchedulingControlsPropertiesARM.sType )
13929 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceSchedulingControlsPropertiesARM.pNext )
13930 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceSchedulingControlsPropertiesARM.schedulingControlsFlags )
13931 Возвращает seed
```

<a id="sym-1950455"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 13938 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceSeparateDepthStencilLayoutsFeatures const & physicalDeviceSeparateDepthStencilLayoutsFeatures) const
```

AST · строки 13938–13946

```
13941 Объявляет — std::size_t seed = 0;
13942 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceSeparateDepthStencilLayoutsFeatures.sType )
13943 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceSeparateDepthStencilLayoutsFeatures.pNext )
13944 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceSeparateDepthStencilLayoutsFeatures.separateDepthStencilLayouts )
13945 Возвращает seed
```

<a id="sym-1950456"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 13952 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceShader64BitIndexingFeaturesEXT const & physicalDeviceShader64BitIndexingFeaturesEXT) const
```

AST · строки 13952–13960

```
13955 Объявляет — std::size_t seed = 0;
13956 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShader64BitIndexingFeaturesEXT.sType )
13957 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShader64BitIndexingFeaturesEXT.pNext )
13958 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShader64BitIndexingFeaturesEXT.shader64BitIndexing )
13959 Возвращает seed
```

<a id="sym-1950457"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 13966 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceShaderAtomicFloat16VectorFeaturesNV const & physicalDeviceShaderAtomicFloat16VectorFeaturesNV) const
```

AST · строки 13966–13974

```
13969 Объявляет — std::size_t seed = 0;
13970 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderAtomicFloat16VectorFeaturesNV.sType )
13971 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderAtomicFloat16VectorFeaturesNV.pNext )
13972 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderAtomicFloat16VectorFeaturesNV.shaderFloat16VectorAtomics )
13973 Возвращает seed
```

<a id="sym-1950458"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 13980 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceShaderAtomicFloat2FeaturesEXT const & physicalDeviceShaderAtomicFloat2FeaturesEXT) const
```

AST · строки 13980–13999

```
13983 Объявляет — std::size_t seed = 0;
13984 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderAtomicFloat2FeaturesEXT.sType )
13985 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderAtomicFloat2FeaturesEXT.pNext )
13986 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderAtomicFloat2FeaturesEXT.shaderBufferFloat16Atomics )
13987 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderAtomicFloat2FeaturesEXT.shaderBufferFloat16AtomicAdd )
13988 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderAtomicFloat2FeaturesEXT.shaderBufferFloat16AtomicMinMax )
13989 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderAtomicFloat2FeaturesEXT.shaderBufferFloat32AtomicMinMax )
13990 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderAtomicFloat2FeaturesEXT.shaderBufferFloat64AtomicMinMax )
13991 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderAtomicFloat2FeaturesEXT.shaderSharedFloat16Atomics )
13992 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderAtomicFloat2FeaturesEXT.shaderSharedFloat16AtomicAdd )
13993 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderAtomicFloat2FeaturesEXT.shaderSharedFloat16AtomicMinMax )
13994 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderAtomicFloat2FeaturesEXT.shaderSharedFloat32AtomicMinMax )
13995 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderAtomicFloat2FeaturesEXT.shaderSharedFloat64AtomicMinMax )
13996 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderAtomicFloat2FeaturesEXT.shaderImageFloat32AtomicMinMax )
13997 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderAtomicFloat2FeaturesEXT.sparseImageFloat32AtomicMinMax )
13998 Возвращает seed
```

<a id="sym-1950459"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 14005 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceShaderAtomicFloatFeaturesEXT const & physicalDeviceShaderAtomicFloatFeaturesEXT) const
```

AST · строки 14005–14024

```
14008 Объявляет — std::size_t seed = 0;
14009 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderAtomicFloatFeaturesEXT.sType )
14010 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderAtomicFloatFeaturesEXT.pNext )
14011 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderAtomicFloatFeaturesEXT.shaderBufferFloat32Atomics )
14012 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderAtomicFloatFeaturesEXT.shaderBufferFloat32AtomicAdd )
14013 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderAtomicFloatFeaturesEXT.shaderBufferFloat64Atomics )
14014 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderAtomicFloatFeaturesEXT.shaderBufferFloat64AtomicAdd )
14015 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderAtomicFloatFeaturesEXT.shaderSharedFloat32Atomics )
14016 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderAtomicFloatFeaturesEXT.shaderSharedFloat32AtomicAdd )
14017 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderAtomicFloatFeaturesEXT.shaderSharedFloat64Atomics )
14018 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderAtomicFloatFeaturesEXT.shaderSharedFloat64AtomicAdd )
14019 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderAtomicFloatFeaturesEXT.shaderImageFloat32Atomics )
14020 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderAtomicFloatFeaturesEXT.shaderImageFloat32AtomicAdd )
14021 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderAtomicFloatFeaturesEXT.sparseImageFloat32Atomics )
14022 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderAtomicFloatFeaturesEXT.sparseImageFloat32AtomicAdd )
14023 Возвращает seed
```

<a id="sym-1950460"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 14031 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceShaderAtomicInt64Features const & physicalDeviceShaderAtomicInt64Features) const
```

AST · строки 14031–14039

```
14033 Объявляет — std::size_t seed = 0;
14034 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderAtomicInt64Features.sType )
14035 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderAtomicInt64Features.pNext )
14036 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderAtomicInt64Features.shaderBufferInt64Atomics )
14037 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderAtomicInt64Features.shaderSharedInt64Atomics )
14038 Возвращает seed
```

<a id="sym-1950461"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 14046 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceShaderBfloat16FeaturesKHR const & physicalDeviceShaderBfloat16FeaturesKHR) const
```

AST · строки 14046–14055

```
14048 Объявляет — std::size_t seed = 0;
14049 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderBfloat16FeaturesKHR.sType )
14050 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderBfloat16FeaturesKHR.pNext )
14051 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderBfloat16FeaturesKHR.shaderBFloat16Type )
14052 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderBfloat16FeaturesKHR.shaderBFloat16DotProduct )
14053 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderBfloat16FeaturesKHR.shaderBFloat16CooperativeMatrix )
14054 Возвращает seed
```

<a id="sym-1950462"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 14061 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceShaderClockFeaturesKHR const & physicalDeviceShaderClockFeaturesKHR) const
```

AST · строки 14061–14069

```
14063 Объявляет — std::size_t seed = 0;
14064 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderClockFeaturesKHR.sType )
14065 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderClockFeaturesKHR.pNext )
14066 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderClockFeaturesKHR.shaderSubgroupClock )
14067 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderClockFeaturesKHR.shaderDeviceClock )
14068 Возвращает seed
```

<a id="sym-1950463"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 14075 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceShaderCoreBuiltinsFeaturesARM const & physicalDeviceShaderCoreBuiltinsFeaturesARM) const
```

AST · строки 14075–14083

```
14078 Объявляет — std::size_t seed = 0;
14079 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderCoreBuiltinsFeaturesARM.sType )
14080 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderCoreBuiltinsFeaturesARM.pNext )
14081 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderCoreBuiltinsFeaturesARM.shaderCoreBuiltins )
14082 Возвращает seed
```

<a id="sym-1950464"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 14089 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceShaderCoreBuiltinsPropertiesARM const & physicalDeviceShaderCoreBuiltinsPropertiesARM) const
```

AST · строки 14089–14099

```
14092 Объявляет — std::size_t seed = 0;
14093 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderCoreBuiltinsPropertiesARM.sType )
14094 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderCoreBuiltinsPropertiesARM.pNext )
14095 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderCoreBuiltinsPropertiesARM.shaderCoreMask )
14096 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderCoreBuiltinsPropertiesARM.shaderCoreCount )
14097 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderCoreBuiltinsPropertiesARM.shaderWarpsPerCore )
14098 Возвращает seed
```

<a id="sym-1950465"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 14106 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceShaderCoreProperties2AMD const & physicalDeviceShaderCoreProperties2AMD) const
```

AST · строки 14106–14114

```
14108 Объявляет — std::size_t seed = 0;
14109 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderCoreProperties2AMD.sType )
14110 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderCoreProperties2AMD.pNext )
14111 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderCoreProperties2AMD.shaderCoreFeatures )
14112 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderCoreProperties2AMD.activeComputeUnitCount )
14113 Возвращает seed
```

<a id="sym-1950466"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 14121 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceShaderCorePropertiesAMD const & physicalDeviceShaderCorePropertiesAMD) const
```

AST · строки 14121–14141

```
14123 Объявляет — std::size_t seed = 0;
14124 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderCorePropertiesAMD.sType )
14125 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderCorePropertiesAMD.pNext )
14126 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderCorePropertiesAMD.shaderEngineCount )
14127 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderCorePropertiesAMD.shaderArraysPerEngineCount )
14128 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderCorePropertiesAMD.computeUnitsPerShaderArray )
14129 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderCorePropertiesAMD.simdPerComputeUnit )
14130 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderCorePropertiesAMD.wavefrontsPerSimd )
14131 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderCorePropertiesAMD.wavefrontSize )
14132 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderCorePropertiesAMD.sgprsPerSimd )
14133 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderCorePropertiesAMD.minSgprAllocation )
14134 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderCorePropertiesAMD.maxSgprAllocation )
14135 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderCorePropertiesAMD.sgprAllocationGranularity )
14136 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderCorePropertiesAMD.vgprsPerSimd )
14137 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderCorePropertiesAMD.minVgprAllocation )
14138 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderCorePropertiesAMD.maxVgprAllocation )
14139 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderCorePropertiesAMD.vgprAllocationGranularity )
14140 Возвращает seed
```

<a id="sym-1950467"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 14148 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceShaderCorePropertiesARM const & physicalDeviceShaderCorePropertiesARM) const
```

AST · строки 14148–14157

```
14150 Объявляет — std::size_t seed = 0;
14151 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderCorePropertiesARM.sType )
14152 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderCorePropertiesARM.pNext )
14153 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderCorePropertiesARM.pixelRate )
14154 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderCorePropertiesARM.texelRate )
14155 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderCorePropertiesARM.fmaRate )
14156 Возвращает seed
```

<a id="sym-1950468"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 14163 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceShaderDemoteToHelperInvocationFeatures const & physicalDeviceShaderDemoteToHelperInvocationFeatures) const
```

AST · строки 14163–14171

```
14166 Объявляет — std::size_t seed = 0;
14167 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderDemoteToHelperInvocationFeatures.sType )
14168 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderDemoteToHelperInvocationFeatures.pNext )
14169 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderDemoteToHelperInvocationFeatures.shaderDemoteToHelperInvocation )
14170 Возвращает seed
```

<a id="sym-1950469"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 14177 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceShaderDrawParametersFeatures const & physicalDeviceShaderDrawParametersFeatures) const
```

AST · строки 14177–14185

```
14180 Объявляет — std::size_t seed = 0;
14181 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderDrawParametersFeatures.sType )
14182 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderDrawParametersFeatures.pNext )
14183 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderDrawParametersFeatures.shaderDrawParameters )
14184 Возвращает seed
```

<a id="sym-1950470"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 14191 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceShaderEarlyAndLateFragmentTestsFeaturesAMD const & physicalDeviceShaderEarlyAndLateFragmentTestsFeaturesAMD) const
```

AST · строки 14191–14199

```
14194 Объявляет — std::size_t seed = 0;
14195 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderEarlyAndLateFragmentTestsFeaturesAMD.sType )
14196 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderEarlyAndLateFragmentTestsFeaturesAMD.pNext )
14197 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderEarlyAndLateFragmentTestsFeaturesAMD.shaderEarlyAndLateFragmentTests )
14198 Возвращает seed
```

<a id="sym-1950471"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 14207 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceShaderEnqueueFeaturesAMDX const & physicalDeviceShaderEnqueueFeaturesAMDX) const
```

AST · строки 14207–14215

```
14209 Объявляет — std::size_t seed = 0;
14210 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderEnqueueFeaturesAMDX.sType )
14211 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderEnqueueFeaturesAMDX.pNext )
14212 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderEnqueueFeaturesAMDX.shaderEnqueue )
14213 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderEnqueueFeaturesAMDX.shaderMeshEnqueue )
14214 Возвращает seed
```

<a id="sym-1950472"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 14224 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceShaderEnqueuePropertiesAMDX const & physicalDeviceShaderEnqueuePropertiesAMDX) const
```

AST · строки 14224–14240

```
14226 Объявляет — std::size_t seed = 0;
14227 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderEnqueuePropertiesAMDX.sType )
14228 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderEnqueuePropertiesAMDX.pNext )
14229 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderEnqueuePropertiesAMDX.maxExecutionGraphDepth )
14230 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderEnqueuePropertiesAMDX.maxExecutionGraphShaderOutputNodes )
14231 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderEnqueuePropertiesAMDX.maxExecutionGraphShaderPayloadSize )
14232 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderEnqueuePropertiesAMDX.maxExecutionGraphShaderPayloadCount )
14233 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderEnqueuePropertiesAMDX.executionGraphDispatchAddressAlignment )
14234 Цикл — for ( size_t i = 0; i < 3; ++i )
14236   Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderEnqueuePropertiesAMDX.maxExecutionGraphWorkgroupCount[i] )
14238 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderEnqueuePropertiesAMDX.maxExecutionGraphWorkgroups )
14239 Возвращает seed
```

<a id="sym-1950473"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 14248 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceShaderExpectAssumeFeatures const & physicalDeviceShaderExpectAssumeFeatures) const
```

AST · строки 14248–14255

```
14250 Объявляет — std::size_t seed = 0;
14251 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderExpectAssumeFeatures.sType )
14252 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderExpectAssumeFeatures.pNext )
14253 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderExpectAssumeFeatures.shaderExpectAssume )
14254 Возвращает seed
```

<a id="sym-1950474"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 14262 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceShaderFloat16Int8Features const & physicalDeviceShaderFloat16Int8Features) const
```

AST · строки 14262–14270

```
14264 Объявляет — std::size_t seed = 0;
14265 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderFloat16Int8Features.sType )
14266 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderFloat16Int8Features.pNext )
14267 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderFloat16Int8Features.shaderFloat16 )
14268 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderFloat16Int8Features.shaderInt8 )
14269 Возвращает seed
```

<a id="sym-1950475"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 14277 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceShaderFloat8FeaturesEXT const & physicalDeviceShaderFloat8FeaturesEXT) const
```

AST · строки 14277–14285

```
14279 Объявляет — std::size_t seed = 0;
14280 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderFloat8FeaturesEXT.sType )
14281 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderFloat8FeaturesEXT.pNext )
14282 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderFloat8FeaturesEXT.shaderFloat8 )
14283 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderFloat8FeaturesEXT.shaderFloat8CooperativeMatrix )
14284 Возвращает seed
```

<a id="sym-1950476"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 14291 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceShaderFloatControls2Features const & physicalDeviceShaderFloatControls2Features) const
```

AST · строки 14291–14299

```
14294 Объявляет — std::size_t seed = 0;
14295 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderFloatControls2Features.sType )
14296 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderFloatControls2Features.pNext )
14297 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderFloatControls2Features.shaderFloatControls2 )
14298 Возвращает seed
```

<a id="sym-1950477"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 14305 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceShaderFmaFeaturesKHR const & physicalDeviceShaderFmaFeaturesKHR) const
```

AST · строки 14305–14314

```
14307 Объявляет — std::size_t seed = 0;
14308 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderFmaFeaturesKHR.sType )
14309 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderFmaFeaturesKHR.pNext )
14310 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderFmaFeaturesKHR.shaderFmaFloat16 )
14311 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderFmaFeaturesKHR.shaderFmaFloat32 )
14312 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderFmaFeaturesKHR.shaderFmaFloat64 )
14313 Возвращает seed
```

<a id="sym-1950478"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 14320 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceShaderImageAtomicInt64FeaturesEXT const & physicalDeviceShaderImageAtomicInt64FeaturesEXT) const
```

AST · строки 14320–14329

```
14323 Объявляет — std::size_t seed = 0;
14324 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderImageAtomicInt64FeaturesEXT.sType )
14325 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderImageAtomicInt64FeaturesEXT.pNext )
14326 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderImageAtomicInt64FeaturesEXT.shaderImageInt64Atomics )
14327 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderImageAtomicInt64FeaturesEXT.sparseImageInt64Atomics )
14328 Возвращает seed
```

<a id="sym-1950479"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 14335 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceShaderImageFootprintFeaturesNV const & physicalDeviceShaderImageFootprintFeaturesNV) const
```

AST · строки 14335–14343

```
14338 Объявляет — std::size_t seed = 0;
14339 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderImageFootprintFeaturesNV.sType )
14340 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderImageFootprintFeaturesNV.pNext )
14341 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderImageFootprintFeaturesNV.imageFootprint )
14342 Возвращает seed
```

<a id="sym-1950480"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 14349 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceShaderIntegerDotProductFeatures const & physicalDeviceShaderIntegerDotProductFeatures) const
```

AST · строки 14349–14357

```
14352 Объявляет — std::size_t seed = 0;
14353 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderIntegerDotProductFeatures.sType )
14354 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderIntegerDotProductFeatures.pNext )
14355 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderIntegerDotProductFeatures.shaderIntegerDotProduct )
14356 Возвращает seed
```

<a id="sym-1950481"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 14363 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceShaderIntegerDotProductProperties const & physicalDeviceShaderIntegerDotProductProperties) const
```

AST · строки 14363–14401

```
14366 Объявляет — std::size_t seed = 0;
14367 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderIntegerDotProductProperties.sType )
14368 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderIntegerDotProductProperties.pNext )
14369 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderIntegerDotProductProperties.integerDotProduct8BitUnsignedAccelerated )
14370 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderIntegerDotProductProperties.integerDotProduct8BitSignedAccelerated )
14371 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderIntegerDotProductProperties.integerDotProduct8BitMixedSignednessAccelerated )
14372 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderIntegerDotProductProperties.integerDotProduct4x8BitPackedUnsignedAccelerated )
14373 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderIntegerDotProductProperties.integerDotProduct4x8BitPackedSignedAccelerated )
14374 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderIntegerDotProductProperties.integerDotProduct4x8BitPackedMixedSignednessAccelerated )
14375 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderIntegerDotProductProperties.integerDotProduct16BitUnsignedAccelerated )
14376 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderIntegerDotProductProperties.integerDotProduct16BitSignedAccelerated )
14377 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderIntegerDotProductProperties.integerDotProduct16BitMixedSignednessAccelerated )
14378 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderIntegerDotProductProperties.integerDotProduct32BitUnsignedAccelerated )
14379 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderIntegerDotProductProperties.integerDotProduct32BitSignedAccelerated )
14380 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderIntegerDotProductProperties.integerDotProduct32BitMixedSignednessAccelerated )
14381 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderIntegerDotProductProperties.integerDotProduct64BitUnsignedAccelerated )
14382 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderIntegerDotProductProperties.integerDotProduct64BitSignedAccelerated )
14383 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderIntegerDotProductProperties.integerDotProduct64BitMixedSignednessAccelerated )
14384 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderIntegerDotProductProperties.integerDotProductAccumulatingSaturating8BitUnsignedAccelerated )
14385 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderIntegerDotProductProperties.integerDotProductAccumulatingSaturating8BitSignedAccelerated )
14386 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderIntegerDotProductProperties.integerDotProductAccumulatingSaturating8BitMixedSignednessAccelerated )
14387 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderIntegerDotProductProperties.integerDotProductAccumulatingSaturating4x8BitPackedUnsignedAccelerated )
14388 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderIntegerDotProductProperties.integerDotProductAccumulatingSaturating4x8BitPackedSignedAccelerated )
14389 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderIntegerDotProductProperties.integerDotProductAccumulatingSaturating4x8BitPackedMixedSignednessAccelerated )
14391 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderIntegerDotProductProperties.integerDotProductAccumulatingSaturating16BitUnsignedAccelerated )
14392 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderIntegerDotProductProperties.integerDotProductAccumulatingSaturating16BitSignedAccelerated )
14393 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderIntegerDotProductProperties.integerDotProductAccumulatingSaturating16BitMixedSignednessAccelerated )
14394 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderIntegerDotProductProperties.integerDotProductAccumulatingSaturating32BitUnsignedAccelerated )
14395 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderIntegerDotProductProperties.integerDotProductAccumulatingSaturating32BitSignedAccelerated )
14396 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderIntegerDotProductProperties.integerDotProductAccumulatingSaturating32BitMixedSignednessAccelerated )
14397 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderIntegerDotProductProperties.integerDotProductAccumulatingSaturating64BitUnsignedAccelerated )
14398 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderIntegerDotProductProperties.integerDotProductAccumulatingSaturating64BitSignedAccelerated )
14399 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderIntegerDotProductProperties.integerDotProductAccumulatingSaturating64BitMixedSignednessAccelerated )
14400 Возвращает seed
```

<a id="sym-1950482"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 14408 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceShaderIntegerFunctions2FeaturesINTEL const & physicalDeviceShaderIntegerFunctions2FeaturesINTEL) const
```

AST · строки 14408–14416

```
14411 Объявляет — std::size_t seed = 0;
14412 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderIntegerFunctions2FeaturesINTEL.sType )
14413 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderIntegerFunctions2FeaturesINTEL.pNext )
14414 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderIntegerFunctions2FeaturesINTEL.shaderIntegerFunctions2 )
14415 Возвращает seed
```

<a id="sym-1950483"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 14423 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceShaderLongVectorFeaturesEXT const & physicalDeviceShaderLongVectorFeaturesEXT) const
```

AST · строки 14423–14430

```
14425 Объявляет — std::size_t seed = 0;
14426 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderLongVectorFeaturesEXT.sType )
14427 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderLongVectorFeaturesEXT.pNext )
14428 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderLongVectorFeaturesEXT.longVector )
14429 Возвращает seed
```

<a id="sym-1950484"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 14436 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceShaderLongVectorPropertiesEXT const & physicalDeviceShaderLongVectorPropertiesEXT) const
```

AST · строки 14436–14444

```
14439 Объявляет — std::size_t seed = 0;
14440 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderLongVectorPropertiesEXT.sType )
14441 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderLongVectorPropertiesEXT.pNext )
14442 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderLongVectorPropertiesEXT.maxVectorComponents )
14443 Возвращает seed
```

<a id="sym-1950485"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 14451 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceShaderMaximalReconvergenceFeaturesKHR const & physicalDeviceShaderMaximalReconvergenceFeaturesKHR) const
```

AST · строки 14451–14459

```
14454 Объявляет — std::size_t seed = 0;
14455 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderMaximalReconvergenceFeaturesKHR.sType )
14456 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderMaximalReconvergenceFeaturesKHR.pNext )
14457 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderMaximalReconvergenceFeaturesKHR.shaderMaximalReconvergence )
14458 Возвращает seed
```

<a id="sym-1950486"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 14465 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceShaderModuleIdentifierFeaturesEXT const & physicalDeviceShaderModuleIdentifierFeaturesEXT) const
```

AST · строки 14465–14473

```
14468 Объявляет — std::size_t seed = 0;
14469 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderModuleIdentifierFeaturesEXT.sType )
14470 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderModuleIdentifierFeaturesEXT.pNext )
14471 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderModuleIdentifierFeaturesEXT.shaderModuleIdentifier )
14472 Возвращает seed
```

<a id="sym-1950487"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 14479 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceShaderModuleIdentifierPropertiesEXT const & physicalDeviceShaderModuleIdentifierPropertiesEXT) const
```

AST · строки 14479–14490

```
14482 Объявляет — std::size_t seed = 0;
14483 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderModuleIdentifierPropertiesEXT.sType )
14484 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderModuleIdentifierPropertiesEXT.pNext )
14485 Цикл — for ( size_t i = 0; i < VK_UUID_SIZE; ++i )
14487   Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderModuleIdentifierPropertiesEXT.shaderModuleIdentifierAlgorithmUUID[i] )
14489 Возвращает seed
```

<a id="sym-1950488"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 14497 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceShaderObjectFeaturesEXT const & physicalDeviceShaderObjectFeaturesEXT) const
```

AST · строки 14497–14504

```
14499 Объявляет — std::size_t seed = 0;
14500 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderObjectFeaturesEXT.sType )
14501 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderObjectFeaturesEXT.pNext )
14502 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderObjectFeaturesEXT.shaderObject )
14503 Возвращает seed
```

<a id="sym-1950489"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 14511 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceShaderObjectPropertiesEXT const & physicalDeviceShaderObjectPropertiesEXT) const
```

AST · строки 14511–14522

```
14513 Объявляет — std::size_t seed = 0;
14514 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderObjectPropertiesEXT.sType )
14515 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderObjectPropertiesEXT.pNext )
14516 Цикл — for ( size_t i = 0; i < VK_UUID_SIZE; ++i )
14518   Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderObjectPropertiesEXT.shaderBinaryUUID[i] )
14520 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderObjectPropertiesEXT.shaderBinaryVersion )
14521 Возвращает seed
```

<a id="sym-1950490"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 14528 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceShaderQuadControlFeaturesKHR const & physicalDeviceShaderQuadControlFeaturesKHR) const
```

AST · строки 14528–14536

```
14531 Объявляет — std::size_t seed = 0;
14532 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderQuadControlFeaturesKHR.sType )
14533 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderQuadControlFeaturesKHR.pNext )
14534 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderQuadControlFeaturesKHR.shaderQuadControl )
14535 Возвращает seed
```

<a id="sym-1950491"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 14542 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceShaderRelaxedExtendedInstructionFeaturesKHR const & physicalDeviceShaderRelaxedExtendedInstructionFeaturesKHR) const
```

AST · строки 14542–14550

```
14545 Объявляет — std::size_t seed = 0;
14546 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderRelaxedExtendedInstructionFeaturesKHR.sType )
14547 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderRelaxedExtendedInstructionFeaturesKHR.pNext )
14548 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderRelaxedExtendedInstructionFeaturesKHR.shaderRelaxedExtendedInstruction )
14549 Возвращает seed
```

<a id="sym-1950492"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 14557 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceShaderReplicatedCompositesFeaturesEXT const & physicalDeviceShaderReplicatedCompositesFeaturesEXT) const
```

AST · строки 14557–14565

```
14560 Объявляет — std::size_t seed = 0;
14561 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderReplicatedCompositesFeaturesEXT.sType )
14562 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderReplicatedCompositesFeaturesEXT.pNext )
14563 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderReplicatedCompositesFeaturesEXT.shaderReplicatedComposites )
14564 Возвращает seed
```

<a id="sym-1950493"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 14572 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceShaderSMBuiltinsFeaturesNV const & physicalDeviceShaderSMBuiltinsFeaturesNV) const
```

AST · строки 14572–14579

```
14574 Объявляет — std::size_t seed = 0;
14575 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderSMBuiltinsFeaturesNV.sType )
14576 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderSMBuiltinsFeaturesNV.pNext )
14577 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderSMBuiltinsFeaturesNV.shaderSMBuiltins )
14578 Возвращает seed
```

<a id="sym-1950494"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 14585 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceShaderSMBuiltinsPropertiesNV const & physicalDeviceShaderSMBuiltinsPropertiesNV) const
```

AST · строки 14585–14594

```
14588 Объявляет — std::size_t seed = 0;
14589 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderSMBuiltinsPropertiesNV.sType )
14590 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderSMBuiltinsPropertiesNV.pNext )
14591 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderSMBuiltinsPropertiesNV.shaderSMCount )
14592 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderSMBuiltinsPropertiesNV.shaderWarpsPerSM )
14593 Возвращает seed
```

<a id="sym-1950495"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 14600 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceShaderSubgroupExtendedTypesFeatures const & physicalDeviceShaderSubgroupExtendedTypesFeatures) const
```

AST · строки 14600–14608

```
14603 Объявляет — std::size_t seed = 0;
14604 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderSubgroupExtendedTypesFeatures.sType )
14605 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderSubgroupExtendedTypesFeatures.pNext )
14606 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderSubgroupExtendedTypesFeatures.shaderSubgroupExtendedTypes )
14607 Возвращает seed
```

<a id="sym-1950496"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 14615 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceShaderSubgroupPartitionedFeaturesEXT const & physicalDeviceShaderSubgroupPartitionedFeaturesEXT) const
```

AST · строки 14615–14623

```
14618 Объявляет — std::size_t seed = 0;
14619 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderSubgroupPartitionedFeaturesEXT.sType )
14620 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderSubgroupPartitionedFeaturesEXT.pNext )
14621 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderSubgroupPartitionedFeaturesEXT.shaderSubgroupPartitioned )
14622 Возвращает seed
```

<a id="sym-1950497"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 14629 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceShaderSubgroupRotateFeatures const & physicalDeviceShaderSubgroupRotateFeatures) const
```

AST · строки 14629–14638

```
14632 Объявляет — std::size_t seed = 0;
14633 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderSubgroupRotateFeatures.sType )
14634 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderSubgroupRotateFeatures.pNext )
14635 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderSubgroupRotateFeatures.shaderSubgroupRotate )
14636 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderSubgroupRotateFeatures.shaderSubgroupRotateClustered )
14637 Возвращает seed
```

<a id="sym-1950498"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 14644 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceShaderSubgroupUniformControlFlowFeaturesKHR const & physicalDeviceShaderSubgroupUniformControlFlowFeaturesKHR) const
```

AST · строки 14644–14652

```
14647 Объявляет — std::size_t seed = 0;
14648 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderSubgroupUniformControlFlowFeaturesKHR.sType )
14649 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderSubgroupUniformControlFlowFeaturesKHR.pNext )
14650 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderSubgroupUniformControlFlowFeaturesKHR.shaderSubgroupUniformControlFlow )
14651 Возвращает seed
```

<a id="sym-1950499"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 14658 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceShaderTerminateInvocationFeatures const & physicalDeviceShaderTerminateInvocationFeatures) const
```

AST · строки 14658–14666

```
14661 Объявляет — std::size_t seed = 0;
14662 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderTerminateInvocationFeatures.sType )
14663 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderTerminateInvocationFeatures.pNext )
14664 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderTerminateInvocationFeatures.shaderTerminateInvocation )
14665 Возвращает seed
```

<a id="sym-1950500"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 14673 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceShaderTileImageFeaturesEXT const & physicalDeviceShaderTileImageFeaturesEXT) const
```

AST · строки 14673–14682

```
14675 Объявляет — std::size_t seed = 0;
14676 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderTileImageFeaturesEXT.sType )
14677 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderTileImageFeaturesEXT.pNext )
14678 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderTileImageFeaturesEXT.shaderTileImageColorReadAccess )
14679 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderTileImageFeaturesEXT.shaderTileImageDepthReadAccess )
14680 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderTileImageFeaturesEXT.shaderTileImageStencilReadAccess )
14681 Возвращает seed
```

<a id="sym-1950501"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 14688 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceShaderTileImagePropertiesEXT const & physicalDeviceShaderTileImagePropertiesEXT) const
```

AST · строки 14688–14698

```
14691 Объявляет — std::size_t seed = 0;
14692 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderTileImagePropertiesEXT.sType )
14693 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderTileImagePropertiesEXT.pNext )
14694 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderTileImagePropertiesEXT.shaderTileImageCoherentReadAccelerated )
14695 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderTileImagePropertiesEXT.shaderTileImageReadSampleFromPixelRateInvocation )
14696 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderTileImagePropertiesEXT.shaderTileImageReadFromHelperInvocation )
14697 Возвращает seed
```

<a id="sym-1950502"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 14704 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceShaderUniformBufferUnsizedArrayFeaturesEXT const & physicalDeviceShaderUniformBufferUnsizedArrayFeaturesEXT) const
```

AST · строки 14704–14712

```
14707 Объявляет — std::size_t seed = 0;
14708 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderUniformBufferUnsizedArrayFeaturesEXT.sType )
14709 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderUniformBufferUnsizedArrayFeaturesEXT.pNext )
14710 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderUniformBufferUnsizedArrayFeaturesEXT.shaderUniformBufferUnsizedArray )
14711 Возвращает seed
```

<a id="sym-1950503"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 14718 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceShaderUntypedPointersFeaturesKHR const & physicalDeviceShaderUntypedPointersFeaturesKHR) const
```

AST · строки 14718–14726

```
14721 Объявляет — std::size_t seed = 0;
14722 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderUntypedPointersFeaturesKHR.sType )
14723 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderUntypedPointersFeaturesKHR.pNext )
14724 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShaderUntypedPointersFeaturesKHR.shaderUntypedPointers )
14725 Возвращает seed
```

<a id="sym-1950504"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 14733 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceShadingRateImageFeaturesNV const & physicalDeviceShadingRateImageFeaturesNV) const
```

AST · строки 14733–14741

```
14735 Объявляет — std::size_t seed = 0;
14736 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShadingRateImageFeaturesNV.sType )
14737 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShadingRateImageFeaturesNV.pNext )
14738 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShadingRateImageFeaturesNV.shadingRateImage )
14739 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShadingRateImageFeaturesNV.shadingRateCoarseSampleOrder )
14740 Возвращает seed
```

<a id="sym-1950505"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 14747 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceShadingRateImagePropertiesNV const & physicalDeviceShadingRateImagePropertiesNV) const
```

AST · строки 14747–14757

```
14750 Объявляет — std::size_t seed = 0;
14751 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShadingRateImagePropertiesNV.sType )
14752 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShadingRateImagePropertiesNV.pNext )
14753 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShadingRateImagePropertiesNV.shadingRateTexelSize )
14754 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShadingRateImagePropertiesNV.shadingRatePaletteSize )
14755 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceShadingRateImagePropertiesNV.shadingRateMaxCoarseSamples )
14756 Возвращает seed
```

<a id="sym-1950506"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 14763 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceSparseImageFormatInfo2 const & physicalDeviceSparseImageFormatInfo2) const
```

AST · строки 14763–14774

```
14765 Объявляет — std::size_t seed = 0;
14766 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceSparseImageFormatInfo2.sType )
14767 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceSparseImageFormatInfo2.pNext )
14768 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceSparseImageFormatInfo2.format )
14769 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceSparseImageFormatInfo2.type )
14770 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceSparseImageFormatInfo2.samples )
14771 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceSparseImageFormatInfo2.usage )
14772 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceSparseImageFormatInfo2.tiling )
14773 Возвращает seed
```

<a id="sym-1950507"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 14780 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceSubgroupProperties const & physicalDeviceSubgroupProperties) const
```

AST · строки 14780–14790

```
14782 Объявляет — std::size_t seed = 0;
14783 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceSubgroupProperties.sType )
14784 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceSubgroupProperties.pNext )
14785 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceSubgroupProperties.subgroupSize )
14786 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceSubgroupProperties.supportedStages )
14787 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceSubgroupProperties.supportedOperations )
14788 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceSubgroupProperties.quadOperationsInAllStages )
14789 Возвращает seed
```

<a id="sym-1950508"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 14797 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceSubgroupSizeControlFeatures const & physicalDeviceSubgroupSizeControlFeatures) const
```

AST · строки 14797–14805

```
14799 Объявляет — std::size_t seed = 0;
14800 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceSubgroupSizeControlFeatures.sType )
14801 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceSubgroupSizeControlFeatures.pNext )
14802 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceSubgroupSizeControlFeatures.subgroupSizeControl )
14803 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceSubgroupSizeControlFeatures.computeFullSubgroups )
14804 Возвращает seed
```

<a id="sym-1950509"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 14811 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceSubgroupSizeControlProperties const & physicalDeviceSubgroupSizeControlProperties) const
```

AST · строки 14811–14822

```
14814 Объявляет — std::size_t seed = 0;
14815 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceSubgroupSizeControlProperties.sType )
14816 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceSubgroupSizeControlProperties.pNext )
14817 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceSubgroupSizeControlProperties.minSubgroupSize )
14818 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceSubgroupSizeControlProperties.maxSubgroupSize )
14819 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceSubgroupSizeControlProperties.maxComputeWorkgroupSubgroups )
14820 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceSubgroupSizeControlProperties.requiredSubgroupSizeStages )
14821 Возвращает seed
```

<a id="sym-1950510"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 14828 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceSubpassMergeFeedbackFeaturesEXT const & physicalDeviceSubpassMergeFeedbackFeaturesEXT) const
```

AST · строки 14828–14836

```
14831 Объявляет — std::size_t seed = 0;
14832 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceSubpassMergeFeedbackFeaturesEXT.sType )
14833 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceSubpassMergeFeedbackFeaturesEXT.pNext )
14834 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceSubpassMergeFeedbackFeaturesEXT.subpassMergeFeedback )
14835 Возвращает seed
```

<a id="sym-1950511"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 14842 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceSubpassShadingFeaturesHUAWEI const & physicalDeviceSubpassShadingFeaturesHUAWEI) const
```

AST · строки 14842–14850

```
14845 Объявляет — std::size_t seed = 0;
14846 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceSubpassShadingFeaturesHUAWEI.sType )
14847 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceSubpassShadingFeaturesHUAWEI.pNext )
14848 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceSubpassShadingFeaturesHUAWEI.subpassShading )
14849 Возвращает seed
```

<a id="sym-1950512"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 14856 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceSubpassShadingPropertiesHUAWEI const & physicalDeviceSubpassShadingPropertiesHUAWEI) const
```

AST · строки 14856–14864

```
14859 Объявляет — std::size_t seed = 0;
14860 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceSubpassShadingPropertiesHUAWEI.sType )
14861 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceSubpassShadingPropertiesHUAWEI.pNext )
14862 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceSubpassShadingPropertiesHUAWEI.maxSubpassShadingWorkgroupSizeAspectRatio )
14863 Возвращает seed
```

<a id="sym-1950513"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 14870 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceSurfaceInfo2KHR const & physicalDeviceSurfaceInfo2KHR) const
```

AST · строки 14870–14877

```
14872 Объявляет — std::size_t seed = 0;
14873 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceSurfaceInfo2KHR.sType )
14874 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceSurfaceInfo2KHR.pNext )
14875 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceSurfaceInfo2KHR.surface )
14876 Возвращает seed
```

<a id="sym-1950514"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 14883 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceSwapchainMaintenance1FeaturesKHR const & physicalDeviceSwapchainMaintenance1FeaturesKHR) const
```

AST · строки 14883–14891

```
14886 Объявляет — std::size_t seed = 0;
14887 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceSwapchainMaintenance1FeaturesKHR.sType )
14888 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceSwapchainMaintenance1FeaturesKHR.pNext )
14889 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceSwapchainMaintenance1FeaturesKHR.swapchainMaintenance1 )
14890 Возвращает seed
```

<a id="sym-1950515"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 14898 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceSynchronization2Features const & physicalDeviceSynchronization2Features) const
```

AST · строки 14898–14905

```
14900 Объявляет — std::size_t seed = 0;
14901 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceSynchronization2Features.sType )
14902 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceSynchronization2Features.pNext )
14903 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceSynchronization2Features.synchronization2 )
14904 Возвращает seed
```

<a id="sym-1950516"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 14911 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceTensorFeaturesARM const & physicalDeviceTensorFeaturesARM) const
```

AST · строки 14911–14923

```
14913 Объявляет — std::size_t seed = 0;
14914 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceTensorFeaturesARM.sType )
14915 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceTensorFeaturesARM.pNext )
14916 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceTensorFeaturesARM.tensorNonPacked )
14917 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceTensorFeaturesARM.shaderTensorAccess )
14918 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceTensorFeaturesARM.shaderStorageTensorArrayDynamicIndexing )
14919 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceTensorFeaturesARM.shaderStorageTensorArrayNonUniformIndexing )
14920 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceTensorFeaturesARM.descriptorBindingStorageTensorUpdateAfterBind )
14921 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceTensorFeaturesARM.tensors )
14922 Возвращает seed
```

<a id="sym-1950517"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 14929 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceTensorPropertiesARM const & physicalDeviceTensorPropertiesARM) const
```

AST · строки 14929–14948

```
14931 Объявляет — std::size_t seed = 0;
14932 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceTensorPropertiesARM.sType )
14933 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceTensorPropertiesARM.pNext )
14934 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceTensorPropertiesARM.maxTensorDimensionCount )
14935 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceTensorPropertiesARM.maxTensorElements )
14936 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceTensorPropertiesARM.maxPerDimensionTensorElements )
14937 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceTensorPropertiesARM.maxTensorStride )
14938 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceTensorPropertiesARM.maxTensorSize )
14939 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceTensorPropertiesARM.maxTensorShaderAccessArrayLength )
14940 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceTensorPropertiesARM.maxTensorShaderAccessSize )
14941 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceTensorPropertiesARM.maxDescriptorSetStorageTensors )
14942 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceTensorPropertiesARM.maxPerStageDescriptorSetStorageTensors )
14943 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceTensorPropertiesARM.maxDescriptorSetUpdateAfterBindStorageTensors )
14944 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceTensorPropertiesARM.maxPerStageDescriptorUpdateAfterBindStorageTensors )
14945 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceTensorPropertiesARM.shaderStorageTensorArrayNonUniformIndexingNative )
14946 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceTensorPropertiesARM.shaderTensorSupportedStages )
14947 Возвращает seed
```

<a id="sym-1950518"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 14954 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceTexelBufferAlignmentFeaturesEXT const & physicalDeviceTexelBufferAlignmentFeaturesEXT) const
```

AST · строки 14954–14962

```
14957 Объявляет — std::size_t seed = 0;
14958 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceTexelBufferAlignmentFeaturesEXT.sType )
14959 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceTexelBufferAlignmentFeaturesEXT.pNext )
14960 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceTexelBufferAlignmentFeaturesEXT.texelBufferAlignment )
14961 Возвращает seed
```

<a id="sym-1950519"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 14968 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceTexelBufferAlignmentProperties const & physicalDeviceTexelBufferAlignmentProperties) const
```

AST · строки 14968–14979

```
14971 Объявляет — std::size_t seed = 0;
14972 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceTexelBufferAlignmentProperties.sType )
14973 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceTexelBufferAlignmentProperties.pNext )
14974 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceTexelBufferAlignmentProperties.storageTexelBufferOffsetAlignmentBytes )
14975 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceTexelBufferAlignmentProperties.storageTexelBufferOffsetSingleTexelAlignment )
14976 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceTexelBufferAlignmentProperties.uniformTexelBufferOffsetAlignmentBytes )
14977 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceTexelBufferAlignmentProperties.uniformTexelBufferOffsetSingleTexelAlignment )
14978 Возвращает seed
```

<a id="sym-1950520"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 14985 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceTextureCompressionASTC3DFeaturesEXT const & physicalDeviceTextureCompressionASTC3DFeaturesEXT) const
```

AST · строки 14985–14993

```
14988 Объявляет — std::size_t seed = 0;
14989 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceTextureCompressionASTC3DFeaturesEXT.sType )
14990 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceTextureCompressionASTC3DFeaturesEXT.pNext )
14991 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceTextureCompressionASTC3DFeaturesEXT.textureCompressionASTC_3D )
14992 Возвращает seed
```

<a id="sym-1950521"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 14999 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceTextureCompressionASTCHDRFeatures const & physicalDeviceTextureCompressionASTCHDRFeatures) const
```

AST · строки 14999–15007

```
15002 Объявляет — std::size_t seed = 0;
15003 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceTextureCompressionASTCHDRFeatures.sType )
15004 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceTextureCompressionASTCHDRFeatures.pNext )
15005 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceTextureCompressionASTCHDRFeatures.textureCompressionASTC_HDR )
15006 Возвращает seed
```

<a id="sym-1950522"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 15014 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceTileMemoryHeapFeaturesQCOM const & physicalDeviceTileMemoryHeapFeaturesQCOM) const
```

AST · строки 15014–15021

```
15016 Объявляет — std::size_t seed = 0;
15017 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceTileMemoryHeapFeaturesQCOM.sType )
15018 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceTileMemoryHeapFeaturesQCOM.pNext )
15019 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceTileMemoryHeapFeaturesQCOM.tileMemoryHeap )
15020 Возвращает seed
```

<a id="sym-1950523"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 15027 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceTileMemoryHeapPropertiesQCOM const & physicalDeviceTileMemoryHeapPropertiesQCOM) const
```

AST · строки 15027–15036

```
15030 Объявляет — std::size_t seed = 0;
15031 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceTileMemoryHeapPropertiesQCOM.sType )
15032 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceTileMemoryHeapPropertiesQCOM.pNext )
15033 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceTileMemoryHeapPropertiesQCOM.queueSubmitBoundary )
15034 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceTileMemoryHeapPropertiesQCOM.tileBufferTransfers )
15035 Возвращает seed
```

<a id="sym-1950524"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 15043 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceTilePropertiesFeaturesQCOM const & physicalDeviceTilePropertiesFeaturesQCOM) const
```

AST · строки 15043–15050

```
15045 Объявляет — std::size_t seed = 0;
15046 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceTilePropertiesFeaturesQCOM.sType )
15047 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceTilePropertiesFeaturesQCOM.pNext )
15048 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceTilePropertiesFeaturesQCOM.tileProperties )
15049 Возвращает seed
```

<a id="sym-1950525"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 15057 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceTileShadingFeaturesQCOM const & physicalDeviceTileShadingFeaturesQCOM) const
```

AST · строки 15057–15077

```
15059 Объявляет — std::size_t seed = 0;
15060 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceTileShadingFeaturesQCOM.sType )
15061 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceTileShadingFeaturesQCOM.pNext )
15062 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceTileShadingFeaturesQCOM.tileShading )
15063 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceTileShadingFeaturesQCOM.tileShadingFragmentStage )
15064 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceTileShadingFeaturesQCOM.tileShadingColorAttachments )
15065 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceTileShadingFeaturesQCOM.tileShadingDepthAttachments )
15066 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceTileShadingFeaturesQCOM.tileShadingStencilAttachments )
15067 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceTileShadingFeaturesQCOM.tileShadingInputAttachments )
15068 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceTileShadingFeaturesQCOM.tileShadingSampledAttachments )
15069 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceTileShadingFeaturesQCOM.tileShadingPerTileDraw )
15070 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceTileShadingFeaturesQCOM.tileShadingPerTileDispatch )
15071 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceTileShadingFeaturesQCOM.tileShadingDispatchTile )
15072 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceTileShadingFeaturesQCOM.tileShadingApron )
15073 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceTileShadingFeaturesQCOM.tileShadingAnisotropicApron )
15074 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceTileShadingFeaturesQCOM.tileShadingAtomicOps )
15075 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceTileShadingFeaturesQCOM.tileShadingImageProcessing )
15076 Возвращает seed
```

<a id="sym-1950526"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 15084 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceTileShadingPropertiesQCOM const & physicalDeviceTileShadingPropertiesQCOM) const
```

AST · строки 15084–15094

```
15086 Объявляет — std::size_t seed = 0;
15087 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceTileShadingPropertiesQCOM.sType )
15088 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceTileShadingPropertiesQCOM.pNext )
15089 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceTileShadingPropertiesQCOM.maxApronSize )
15090 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceTileShadingPropertiesQCOM.preferNonCoherent )
15091 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceTileShadingPropertiesQCOM.tileGranularity )
15092 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceTileShadingPropertiesQCOM.maxTileShadingRate )
15093 Возвращает seed
```

<a id="sym-1950527"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 15101 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceTimelineSemaphoreFeatures const & physicalDeviceTimelineSemaphoreFeatures) const
```

AST · строки 15101–15108

```
15103 Объявляет — std::size_t seed = 0;
15104 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceTimelineSemaphoreFeatures.sType )
15105 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceTimelineSemaphoreFeatures.pNext )
15106 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceTimelineSemaphoreFeatures.timelineSemaphore )
15107 Возвращает seed
```

<a id="sym-1950528"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 15115 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceTimelineSemaphoreProperties const & physicalDeviceTimelineSemaphoreProperties) const
```

AST · строки 15115–15122

```
15117 Объявляет — std::size_t seed = 0;
15118 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceTimelineSemaphoreProperties.sType )
15119 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceTimelineSemaphoreProperties.pNext )
15120 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceTimelineSemaphoreProperties.maxTimelineSemaphoreValueDifference )
15121 Возвращает seed
```

<a id="sym-1950529"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 15128 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceToolProperties const & physicalDeviceToolProperties) const
```

AST · строки 15128–15151

```
15130 Объявляет — std::size_t seed = 0;
15131 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceToolProperties.sType )
15132 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceToolProperties.pNext )
15133 Цикл — for ( size_t i = 0; i < VK_MAX_EXTENSION_NAME_SIZE; ++i )
15135   Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceToolProperties.name[i] )
15137 Цикл — for ( size_t i = 0; i < VK_MAX_EXTENSION_NAME_SIZE; ++i )
15139   Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceToolProperties.version[i] )
15141 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceToolProperties.purposes )
15142 Цикл — for ( size_t i = 0; i < VK_MAX_DESCRIPTION_SIZE; ++i )
15144   Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceToolProperties.description[i] )
15146 Цикл — for ( size_t i = 0; i < VK_MAX_EXTENSION_NAME_SIZE; ++i )
15148   Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceToolProperties.layer[i] )
15150 Возвращает seed
```

<a id="sym-1950530"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 15157 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceTransformFeedbackFeaturesEXT const & physicalDeviceTransformFeedbackFeaturesEXT) const
```

AST · строки 15157–15166

```
15160 Объявляет — std::size_t seed = 0;
15161 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceTransformFeedbackFeaturesEXT.sType )
15162 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceTransformFeedbackFeaturesEXT.pNext )
15163 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceTransformFeedbackFeaturesEXT.transformFeedback )
15164 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceTransformFeedbackFeaturesEXT.geometryStreams )
15165 Возвращает seed
```

<a id="sym-1950531"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 15172 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceTransformFeedbackPropertiesEXT const & physicalDeviceTransformFeedbackPropertiesEXT) const
```

AST · строки 15172–15189

```
15175 Объявляет — std::size_t seed = 0;
15176 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceTransformFeedbackPropertiesEXT.sType )
15177 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceTransformFeedbackPropertiesEXT.pNext )
15178 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceTransformFeedbackPropertiesEXT.maxTransformFeedbackStreams )
15179 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceTransformFeedbackPropertiesEXT.maxTransformFeedbackBuffers )
15180 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceTransformFeedbackPropertiesEXT.maxTransformFeedbackBufferSize )
15181 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceTransformFeedbackPropertiesEXT.maxTransformFeedbackStreamDataSize )
15182 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceTransformFeedbackPropertiesEXT.maxTransformFeedbackBufferDataSize )
15183 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceTransformFeedbackPropertiesEXT.maxTransformFeedbackBufferDataStride )
15184 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceTransformFeedbackPropertiesEXT.transformFeedbackQueries )
15185 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceTransformFeedbackPropertiesEXT.transformFeedbackStreamsLinesTriangles )
15186 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceTransformFeedbackPropertiesEXT.transformFeedbackRasterizationStreamSelect )
15187 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceTransformFeedbackPropertiesEXT.transformFeedbackDraw )
15188 Возвращает seed
```

<a id="sym-1950532"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 15195 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceUnifiedImageLayoutsFeaturesKHR const & physicalDeviceUnifiedImageLayoutsFeaturesKHR) const
```

AST · строки 15195–15204

```
15198 Объявляет — std::size_t seed = 0;
15199 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceUnifiedImageLayoutsFeaturesKHR.sType )
15200 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceUnifiedImageLayoutsFeaturesKHR.pNext )
15201 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceUnifiedImageLayoutsFeaturesKHR.unifiedImageLayouts )
15202 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceUnifiedImageLayoutsFeaturesKHR.unifiedImageLayoutsVideo )
15203 Возвращает seed
```

<a id="sym-1950533"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 15210 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceUniformBufferStandardLayoutFeatures const & physicalDeviceUniformBufferStandardLayoutFeatures) const
```

AST · строки 15210–15218

```
15213 Объявляет — std::size_t seed = 0;
15214 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceUniformBufferStandardLayoutFeatures.sType )
15215 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceUniformBufferStandardLayoutFeatures.pNext )
15216 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceUniformBufferStandardLayoutFeatures.uniformBufferStandardLayout )
15217 Возвращает seed
```

<a id="sym-1950534"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 15225 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceVariablePointersFeatures const & physicalDeviceVariablePointersFeatures) const
```

AST · строки 15225–15233

```
15227 Объявляет — std::size_t seed = 0;
15228 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVariablePointersFeatures.sType )
15229 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVariablePointersFeatures.pNext )
15230 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVariablePointersFeatures.variablePointersStorageBuffer )
15231 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVariablePointersFeatures.variablePointers )
15232 Возвращает seed
```

<a id="sym-1950535"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 15239 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeDivisorFeatures const & physicalDeviceVertexAttributeDivisorFeatures) const
```

AST · строки 15239–15248

```
15242 Объявляет — std::size_t seed = 0;
15243 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVertexAttributeDivisorFeatures.sType )
15244 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVertexAttributeDivisorFeatures.pNext )
15245 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVertexAttributeDivisorFeatures.vertexAttributeInstanceRateDivisor )
15246 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVertexAttributeDivisorFeatures.vertexAttributeInstanceRateZeroDivisor )
15247 Возвращает seed
```

<a id="sym-1950536"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 15254 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeDivisorProperties const & physicalDeviceVertexAttributeDivisorProperties) const
```

AST · строки 15254–15263

```
15257 Объявляет — std::size_t seed = 0;
15258 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVertexAttributeDivisorProperties.sType )
15259 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVertexAttributeDivisorProperties.pNext )
15260 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVertexAttributeDivisorProperties.maxVertexAttribDivisor )
15261 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVertexAttributeDivisorProperties.supportsNonZeroFirstInstance )
15262 Возвращает seed
```

<a id="sym-1950537"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 15269 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeDivisorPropertiesEXT const & physicalDeviceVertexAttributeDivisorPropertiesEXT) const
```

AST · строки 15269–15277

```
15272 Объявляет — std::size_t seed = 0;
15273 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVertexAttributeDivisorPropertiesEXT.sType )
15274 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVertexAttributeDivisorPropertiesEXT.pNext )
15275 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVertexAttributeDivisorPropertiesEXT.maxVertexAttribDivisor )
15276 Возвращает seed
```

<a id="sym-1950538"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 15284 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexAttributeRobustnessFeaturesEXT const & physicalDeviceVertexAttributeRobustnessFeaturesEXT) const
```

AST · строки 15284–15292

```
15287 Объявляет — std::size_t seed = 0;
15288 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVertexAttributeRobustnessFeaturesEXT.sType )
15289 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVertexAttributeRobustnessFeaturesEXT.pNext )
15290 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVertexAttributeRobustnessFeaturesEXT.vertexAttributeRobustness )
15291 Возвращает seed
```

<a id="sym-1950539"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 15298 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceVertexInputDynamicStateFeaturesEXT const & physicalDeviceVertexInputDynamicStateFeaturesEXT) const
```

AST · строки 15298–15306

```
15301 Объявляет — std::size_t seed = 0;
15302 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVertexInputDynamicStateFeaturesEXT.sType )
15303 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVertexInputDynamicStateFeaturesEXT.pNext )
15304 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVertexInputDynamicStateFeaturesEXT.vertexInputDynamicState )
15305 Возвращает seed
```

<a id="sym-1950540"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 15313 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoDecodeVP9FeaturesKHR const & physicalDeviceVideoDecodeVP9FeaturesKHR) const
```

AST · строки 15313–15320

```
15315 Объявляет — std::size_t seed = 0;
15316 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVideoDecodeVP9FeaturesKHR.sType )
15317 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVideoDecodeVP9FeaturesKHR.pNext )
15318 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVideoDecodeVP9FeaturesKHR.videoDecodeVP9 )
15319 Возвращает seed
```

<a id="sym-1950541"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 15327 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeAV1FeaturesKHR const & physicalDeviceVideoEncodeAV1FeaturesKHR) const
```

AST · строки 15327–15334

```
15329 Объявляет — std::size_t seed = 0;
15330 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVideoEncodeAV1FeaturesKHR.sType )
15331 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVideoEncodeAV1FeaturesKHR.pNext )
15332 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVideoEncodeAV1FeaturesKHR.videoEncodeAV1 )
15333 Возвращает seed
```

<a id="sym-1950542"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 15340 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeIntraRefreshFeaturesKHR const & physicalDeviceVideoEncodeIntraRefreshFeaturesKHR) const
```

AST · строки 15340–15348

```
15343 Объявляет — std::size_t seed = 0;
15344 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVideoEncodeIntraRefreshFeaturesKHR.sType )
15345 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVideoEncodeIntraRefreshFeaturesKHR.pNext )
15346 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVideoEncodeIntraRefreshFeaturesKHR.videoEncodeIntraRefresh )
15347 Возвращает seed
```

<a id="sym-1950543"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 15354 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::VideoProfileInfoKHR const & videoProfileInfoKHR) const
```

AST · строки 15354–15364

```
15356 Объявляет — std::size_t seed = 0;
15357 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoProfileInfoKHR.sType )
15358 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoProfileInfoKHR.pNext )
15359 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoProfileInfoKHR.videoCodecOperation )
15360 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoProfileInfoKHR.chromaSubsampling )
15361 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoProfileInfoKHR.lumaBitDepth )
15362 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoProfileInfoKHR.chromaBitDepth )
15363 Возвращает seed
```

<a id="sym-1950544"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 15370 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeQualityLevelInfoKHR const & physicalDeviceVideoEncodeQualityLevelInfoKHR) const
```

AST · строки 15370–15379

```
15373 Объявляет — std::size_t seed = 0;
15374 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVideoEncodeQualityLevelInfoKHR.sType )
15375 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVideoEncodeQualityLevelInfoKHR.pNext )
15376 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVideoEncodeQualityLevelInfoKHR.pVideoProfile )
15377 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVideoEncodeQualityLevelInfoKHR.qualityLevel )
15378 Возвращает seed
```

<a id="sym-1950545"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 15386 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeQuantizationMapFeaturesKHR const & physicalDeviceVideoEncodeQuantizationMapFeaturesKHR) const
```

AST · строки 15386–15394

```
15389 Объявляет — std::size_t seed = 0;
15390 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVideoEncodeQuantizationMapFeaturesKHR.sType )
15391 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVideoEncodeQuantizationMapFeaturesKHR.pNext )
15392 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVideoEncodeQuantizationMapFeaturesKHR.videoEncodeQuantizationMap )
15393 Возвращает seed
```

<a id="sym-1950546"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 15401 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoEncodeRgbConversionFeaturesVALVE const & physicalDeviceVideoEncodeRgbConversionFeaturesVALVE) const
```

AST · строки 15401–15409

```
15404 Объявляет — std::size_t seed = 0;
15405 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVideoEncodeRgbConversionFeaturesVALVE.sType )
15406 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVideoEncodeRgbConversionFeaturesVALVE.pNext )
15407 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVideoEncodeRgbConversionFeaturesVALVE.videoEncodeRgbConversion )
15408 Возвращает seed
```

<a id="sym-1950547"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 15415 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoFormatInfoKHR const & physicalDeviceVideoFormatInfoKHR) const
```

AST · строки 15415–15422

```
15417 Объявляет — std::size_t seed = 0;
15418 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVideoFormatInfoKHR.sType )
15419 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVideoFormatInfoKHR.pNext )
15420 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVideoFormatInfoKHR.imageUsage )
15421 Возвращает seed
```

<a id="sym-1950548"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 15428 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoMaintenance1FeaturesKHR const & physicalDeviceVideoMaintenance1FeaturesKHR) const
```

AST · строки 15428–15436

```
15431 Объявляет — std::size_t seed = 0;
15432 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVideoMaintenance1FeaturesKHR.sType )
15433 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVideoMaintenance1FeaturesKHR.pNext )
15434 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVideoMaintenance1FeaturesKHR.videoMaintenance1 )
15435 Возвращает seed
```

<a id="sym-1950549"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 15442 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceVideoMaintenance2FeaturesKHR const & physicalDeviceVideoMaintenance2FeaturesKHR) const
```

AST · строки 15442–15450

```
15445 Объявляет — std::size_t seed = 0;
15446 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVideoMaintenance2FeaturesKHR.sType )
15447 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVideoMaintenance2FeaturesKHR.pNext )
15448 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVideoMaintenance2FeaturesKHR.videoMaintenance2 )
15449 Возвращает seed
```

<a id="sym-1950550"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 15456 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan11Features const & physicalDeviceVulkan11Features) const
```

AST · строки 15456–15474

```
15458 Объявляет — std::size_t seed = 0;
15459 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan11Features.sType )
15460 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan11Features.pNext )
15461 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan11Features.storageBuffer16BitAccess )
15462 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan11Features.uniformAndStorageBuffer16BitAccess )
15463 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan11Features.storagePushConstant16 )
15464 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan11Features.storageInputOutput16 )
15465 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan11Features.multiview )
15466 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan11Features.multiviewGeometryShader )
15467 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan11Features.multiviewTessellationShader )
15468 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan11Features.variablePointersStorageBuffer )
15469 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan11Features.variablePointers )
15470 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan11Features.protectedMemory )
15471 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan11Features.samplerYcbcrConversion )
15472 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan11Features.shaderDrawParameters )
15473 Возвращает seed
```

<a id="sym-1950551"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 15480 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan11Properties const & physicalDeviceVulkan11Properties) const
```

AST · строки 15480–15510

```
15482 Объявляет — std::size_t seed = 0;
15483 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan11Properties.sType )
15484 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan11Properties.pNext )
15485 Цикл — for ( size_t i = 0; i < VK_UUID_SIZE; ++i )
15487   Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan11Properties.deviceUUID[i] )
15489 Цикл — for ( size_t i = 0; i < VK_UUID_SIZE; ++i )
15491   Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan11Properties.driverUUID[i] )
15493 Цикл — for ( size_t i = 0; i < VK_LUID_SIZE; ++i )
15495   Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan11Properties.deviceLUID[i] )
15497 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan11Properties.deviceNodeMask )
15498 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan11Properties.deviceLUIDValid )
15499 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan11Properties.subgroupSize )
15500 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan11Properties.subgroupSupportedStages )
15501 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan11Properties.subgroupSupportedOperations )
15502 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan11Properties.subgroupQuadOperationsInAllStages )
15503 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan11Properties.pointClippingBehavior )
15504 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan11Properties.maxMultiviewViewCount )
15505 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan11Properties.maxMultiviewInstanceIndex )
15506 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan11Properties.protectedNoFault )
15507 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan11Properties.maxPerSetDescriptors )
15508 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan11Properties.maxMemoryAllocationSize )
15509 Возвращает seed
```

<a id="sym-1950552"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 15516 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Features const & physicalDeviceVulkan12Features) const
```

AST · строки 15516–15569

```
15518 Объявляет — std::size_t seed = 0;
15519 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan12Features.sType )
15520 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan12Features.pNext )
15521 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan12Features.samplerMirrorClampToEdge )
15522 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan12Features.drawIndirectCount )
15523 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan12Features.storageBuffer8BitAccess )
15524 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan12Features.uniformAndStorageBuffer8BitAccess )
15525 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan12Features.storagePushConstant8 )
15526 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan12Features.shaderBufferInt64Atomics )
15527 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan12Features.shaderSharedInt64Atomics )
15528 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan12Features.shaderFloat16 )
15529 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan12Features.shaderInt8 )
15530 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan12Features.descriptorIndexing )
15531 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan12Features.shaderInputAttachmentArrayDynamicIndexing )
15532 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan12Features.shaderUniformTexelBufferArrayDynamicIndexing )
15533 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan12Features.shaderStorageTexelBufferArrayDynamicIndexing )
15534 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan12Features.shaderUniformBufferArrayNonUniformIndexing )
15535 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan12Features.shaderSampledImageArrayNonUniformIndexing )
15536 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan12Features.shaderStorageBufferArrayNonUniformIndexing )
15537 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan12Features.shaderStorageImageArrayNonUniformIndexing )
15538 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan12Features.shaderInputAttachmentArrayNonUniformIndexing )
15539 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan12Features.shaderUniformTexelBufferArrayNonUniformIndexing )
15540 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan12Features.shaderStorageTexelBufferArrayNonUniformIndexing )
15541 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan12Features.descriptorBindingUniformBufferUpdateAfterBind )
15542 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan12Features.descriptorBindingSampledImageUpdateAfterBind )
15543 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan12Features.descriptorBindingStorageImageUpdateAfterBind )
15544 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan12Features.descriptorBindingStorageBufferUpdateAfterBind )
15545 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan12Features.descriptorBindingUniformTexelBufferUpdateAfterBind )
15546 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan12Features.descriptorBindingStorageTexelBufferUpdateAfterBind )
15547 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan12Features.descriptorBindingUpdateUnusedWhilePending )
15548 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan12Features.descriptorBindingPartiallyBound )
15549 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan12Features.descriptorBindingVariableDescriptorCount )
15550 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan12Features.runtimeDescriptorArray )
15551 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan12Features.samplerFilterMinmax )
15552 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan12Features.scalarBlockLayout )
15553 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan12Features.imagelessFramebuffer )
15554 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan12Features.uniformBufferStandardLayout )
15555 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan12Features.shaderSubgroupExtendedTypes )
15556 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan12Features.separateDepthStencilLayouts )
15557 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan12Features.hostQueryReset )
15558 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan12Features.timelineSemaphore )
15559 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan12Features.bufferDeviceAddress )
15560 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan12Features.bufferDeviceAddressCaptureReplay )
15561 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan12Features.bufferDeviceAddressMultiDevice )
15562 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan12Features.vulkanMemoryModel )
15563 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan12Features.vulkanMemoryModelDeviceScope )
15564 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan12Features.vulkanMemoryModelAvailabilityVisibilityChains )
15565 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan12Features.shaderOutputViewportIndex )
15566 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan12Features.shaderOutputLayer )
15567 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan12Features.subgroupBroadcastDynamicId )
15568 Возвращает seed
```

<a id="sym-1950553"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 15575 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan12Properties const & physicalDeviceVulkan12Properties) const
```

AST · строки 15575–15639

```
15577 Объявляет — std::size_t seed = 0;
15578 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan12Properties.sType )
15579 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan12Properties.pNext )
15580 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan12Properties.driverID )
15581 Цикл — for ( size_t i = 0; i < VK_MAX_DRIVER_NAME_SIZE; ++i )
15583   Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan12Properties.driverName[i] )
15585 Цикл — for ( size_t i = 0; i < VK_MAX_DRIVER_INFO_SIZE; ++i )
15587   Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan12Properties.driverInfo[i] )
15589 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan12Properties.conformanceVersion )
15590 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan12Properties.denormBehaviorIndependence )
15591 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan12Properties.roundingModeIndependence )
15592 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan12Properties.shaderSignedZeroInfNanPreserveFloat16 )
15593 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan12Properties.shaderSignedZeroInfNanPreserveFloat32 )
15594 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan12Properties.shaderSignedZeroInfNanPreserveFloat64 )
15595 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan12Properties.shaderDenormPreserveFloat16 )
15596 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan12Properties.shaderDenormPreserveFloat32 )
15597 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan12Properties.shaderDenormPreserveFloat64 )
15598 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan12Properties.shaderDenormFlushToZeroFloat16 )
15599 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan12Properties.shaderDenormFlushToZeroFloat32 )
15600 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan12Properties.shaderDenormFlushToZeroFloat64 )
15601 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan12Properties.shaderRoundingModeRTEFloat16 )
15602 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan12Properties.shaderRoundingModeRTEFloat32 )
15603 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan12Properties.shaderRoundingModeRTEFloat64 )
15604 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan12Properties.shaderRoundingModeRTZFloat16 )
15605 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan12Properties.shaderRoundingModeRTZFloat32 )
15606 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan12Properties.shaderRoundingModeRTZFloat64 )
15607 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan12Properties.maxUpdateAfterBindDescriptorsInAllPools )
15608 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan12Properties.shaderUniformBufferArrayNonUniformIndexingNative )
15609 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan12Properties.shaderSampledImageArrayNonUniformIndexingNative )
15610 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan12Properties.shaderStorageBufferArrayNonUniformIndexingNative )
15611 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan12Properties.shaderStorageImageArrayNonUniformIndexingNative )
15612 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan12Properties.shaderInputAttachmentArrayNonUniformIndexingNative )
15613 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan12Properties.robustBufferAccessUpdateAfterBind )
15614 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan12Properties.quadDivergentImplicitLod )
15615 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan12Properties.maxPerStageDescriptorUpdateAfterBindSamplers )
15616 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan12Properties.maxPerStageDescriptorUpdateAfterBindUniformBuffers )
15617 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan12Properties.maxPerStageDescriptorUpdateAfterBindStorageBuffers )
15618 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan12Properties.maxPerStageDescriptorUpdateAfterBindSampledImages )
15619 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan12Properties.maxPerStageDescriptorUpdateAfterBindStorageImages )
15620 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan12Properties.maxPerStageDescriptorUpdateAfterBindInputAttachments )
15621 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan12Properties.maxPerStageUpdateAfterBindResources )
15622 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan12Properties.maxDescriptorSetUpdateAfterBindSamplers )
15623 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan12Properties.maxDescriptorSetUpdateAfterBindUniformBuffers )
15624 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan12Properties.maxDescriptorSetUpdateAfterBindUniformBuffersDynamic )
15625 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan12Properties.maxDescriptorSetUpdateAfterBindStorageBuffers )
15626 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan12Properties.maxDescriptorSetUpdateAfterBindStorageBuffersDynamic )
15627 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan12Properties.maxDescriptorSetUpdateAfterBindSampledImages )
15628 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan12Properties.maxDescriptorSetUpdateAfterBindStorageImages )
15629 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan12Properties.maxDescriptorSetUpdateAfterBindInputAttachments )
15630 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan12Properties.supportedDepthResolveModes )
15631 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan12Properties.supportedStencilResolveModes )
15632 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan12Properties.independentResolveNone )
15633 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan12Properties.independentResolve )
15634 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan12Properties.filterMinmaxSingleComponentFormats )
15635 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan12Properties.filterMinmaxImageComponentMapping )
15636 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan12Properties.maxTimelineSemaphoreValueDifference )
15637 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan12Properties.framebufferIntegerColorSampleCounts )
15638 Возвращает seed
```

<a id="sym-1950554"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 15645 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Features const & physicalDeviceVulkan13Features) const
```

AST · строки 15645–15666

```
15647 Объявляет — std::size_t seed = 0;
15648 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan13Features.sType )
15649 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan13Features.pNext )
15650 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan13Features.robustImageAccess )
15651 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan13Features.inlineUniformBlock )
15652 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan13Features.descriptorBindingInlineUniformBlockUpdateAfterBind )
15653 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan13Features.pipelineCreationCacheControl )
15654 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan13Features.privateData )
15655 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan13Features.shaderDemoteToHelperInvocation )
15656 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan13Features.shaderTerminateInvocation )
15657 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan13Features.subgroupSizeControl )
15658 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan13Features.computeFullSubgroups )
15659 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan13Features.synchronization2 )
15660 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan13Features.textureCompressionASTC_HDR )
15661 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan13Features.shaderZeroInitializeWorkgroupMemory )
15662 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan13Features.dynamicRendering )
15663 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan13Features.shaderIntegerDotProduct )
15664 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan13Features.maintenance4 )
15665 Возвращает seed
```

<a id="sym-1950555"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 15672 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan13Properties const & physicalDeviceVulkan13Properties) const
```

AST · строки 15672–15723

```
15674 Объявляет — std::size_t seed = 0;
15675 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan13Properties.sType )
15676 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan13Properties.pNext )
15677 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan13Properties.minSubgroupSize )
15678 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan13Properties.maxSubgroupSize )
15679 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan13Properties.maxComputeWorkgroupSubgroups )
15680 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan13Properties.requiredSubgroupSizeStages )
15681 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan13Properties.maxInlineUniformBlockSize )
15682 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan13Properties.maxPerStageDescriptorInlineUniformBlocks )
15683 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan13Properties.maxPerStageDescriptorUpdateAfterBindInlineUniformBlocks )
15684 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan13Properties.maxDescriptorSetInlineUniformBlocks )
15685 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan13Properties.maxDescriptorSetUpdateAfterBindInlineUniformBlocks )
15686 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan13Properties.maxInlineUniformTotalSize )
15687 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan13Properties.integerDotProduct8BitUnsignedAccelerated )
15688 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan13Properties.integerDotProduct8BitSignedAccelerated )
15689 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan13Properties.integerDotProduct8BitMixedSignednessAccelerated )
15690 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan13Properties.integerDotProduct4x8BitPackedUnsignedAccelerated )
15691 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan13Properties.integerDotProduct4x8BitPackedSignedAccelerated )
15692 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan13Properties.integerDotProduct4x8BitPackedMixedSignednessAccelerated )
15693 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan13Properties.integerDotProduct16BitUnsignedAccelerated )
15694 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan13Properties.integerDotProduct16BitSignedAccelerated )
15695 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan13Properties.integerDotProduct16BitMixedSignednessAccelerated )
15696 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan13Properties.integerDotProduct32BitUnsignedAccelerated )
15697 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan13Properties.integerDotProduct32BitSignedAccelerated )
15698 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan13Properties.integerDotProduct32BitMixedSignednessAccelerated )
15699 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan13Properties.integerDotProduct64BitUnsignedAccelerated )
15700 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan13Properties.integerDotProduct64BitSignedAccelerated )
15701 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan13Properties.integerDotProduct64BitMixedSignednessAccelerated )
15702 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan13Properties.integerDotProductAccumulatingSaturating8BitUnsignedAccelerated )
15703 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan13Properties.integerDotProductAccumulatingSaturating8BitSignedAccelerated )
15704 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan13Properties.integerDotProductAccumulatingSaturating8BitMixedSignednessAccelerated )
15705 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan13Properties.integerDotProductAccumulatingSaturating4x8BitPackedUnsignedAccelerated )
15706 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan13Properties.integerDotProductAccumulatingSaturating4x8BitPackedSignedAccelerated )
15707 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan13Properties.integerDotProductAccumulatingSaturating4x8BitPackedMixedSignednessAccelerated )
15708 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan13Properties.integerDotProductAccumulatingSaturating16BitUnsignedAccelerated )
15709 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan13Properties.integerDotProductAccumulatingSaturating16BitSignedAccelerated )
15710 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan13Properties.integerDotProductAccumulatingSaturating16BitMixedSignednessAccelerated )
15711 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan13Properties.integerDotProductAccumulatingSaturating32BitUnsignedAccelerated )
15712 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan13Properties.integerDotProductAccumulatingSaturating32BitSignedAccelerated )
15713 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan13Properties.integerDotProductAccumulatingSaturating32BitMixedSignednessAccelerated )
15714 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan13Properties.integerDotProductAccumulatingSaturating64BitUnsignedAccelerated )
15715 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan13Properties.integerDotProductAccumulatingSaturating64BitSignedAccelerated )
15716 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan13Properties.integerDotProductAccumulatingSaturating64BitMixedSignednessAccelerated )
15717 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan13Properties.storageTexelBufferOffsetAlignmentBytes )
15718 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan13Properties.storageTexelBufferOffsetSingleTexelAlignment )
15719 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan13Properties.uniformTexelBufferOffsetAlignmentBytes )
15720 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan13Properties.uniformTexelBufferOffsetSingleTexelAlignment )
15721 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan13Properties.maxBufferSize )
15722 Возвращает seed
```

<a id="sym-1950556"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 15729 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Features const & physicalDeviceVulkan14Features) const
```

AST · строки 15729–15756

```
15731 Объявляет — std::size_t seed = 0;
15732 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan14Features.sType )
15733 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan14Features.pNext )
15734 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan14Features.globalPriorityQuery )
15735 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan14Features.shaderSubgroupRotate )
15736 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan14Features.shaderSubgroupRotateClustered )
15737 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan14Features.shaderFloatControls2 )
15738 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan14Features.shaderExpectAssume )
15739 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan14Features.rectangularLines )
15740 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan14Features.bresenhamLines )
15741 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan14Features.smoothLines )
15742 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan14Features.stippledRectangularLines )
15743 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan14Features.stippledBresenhamLines )
15744 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan14Features.stippledSmoothLines )
15745 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan14Features.vertexAttributeInstanceRateDivisor )
15746 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan14Features.vertexAttributeInstanceRateZeroDivisor )
15747 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan14Features.indexTypeUint8 )
15748 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan14Features.dynamicRenderingLocalRead )
15749 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan14Features.maintenance5 )
15750 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan14Features.maintenance6 )
15751 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan14Features.pipelineProtectedAccess )
15752 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan14Features.pipelineRobustness )
15753 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan14Features.hostImageCopy )
15754 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan14Features.pushDescriptor )
15755 Возвращает seed
```

<a id="sym-1950557"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 15762 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkan14Properties const & physicalDeviceVulkan14Properties) const
```

AST · строки 15762–15796

```
15764 Объявляет — std::size_t seed = 0;
15765 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan14Properties.sType )
15766 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan14Properties.pNext )
15767 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan14Properties.lineSubPixelPrecisionBits )
15768 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan14Properties.maxVertexAttribDivisor )
15769 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan14Properties.supportsNonZeroFirstInstance )
15770 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan14Properties.maxPushDescriptors )
15771 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan14Properties.dynamicRenderingLocalReadDepthStencilAttachments )
15772 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan14Properties.dynamicRenderingLocalReadMultisampledAttachments )
15773 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan14Properties.earlyFragmentMultisampleCoverageAfterSampleCounting )
15774 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan14Properties.earlyFragmentSampleMaskTestBeforeSampleCounting )
15775 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan14Properties.depthStencilSwizzleOneSupport )
15776 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan14Properties.polygonModePointSize )
15777 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan14Properties.nonStrictSinglePixelWideLinesUseParallelogram )
15778 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan14Properties.nonStrictWideLinesUseParallelogram )
15779 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan14Properties.blockTexelViewCompatibleMultipleLayers )
15780 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan14Properties.maxCombinedImageSamplerDescriptorCount )
15781 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan14Properties.fragmentShadingRateClampCombinerInputs )
15782 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan14Properties.defaultRobustnessStorageBuffers )
15783 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan14Properties.defaultRobustnessUniformBuffers )
15784 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan14Properties.defaultRobustnessVertexInputs )
15785 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan14Properties.defaultRobustnessImages )
15786 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan14Properties.copySrcLayoutCount )
15787 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan14Properties.pCopySrcLayouts )
15788 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan14Properties.copyDstLayoutCount )
15789 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan14Properties.pCopyDstLayouts )
15790 Цикл — for ( size_t i = 0; i < VK_UUID_SIZE; ++i )
15792   Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan14Properties.optimalTilingLayoutUUID[i] )
15794 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkan14Properties.identicalMemoryTypeRequirements )
15795 Возвращает seed
```

<a id="sym-1950558"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 15803 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceVulkanMemoryModelFeatures const & physicalDeviceVulkanMemoryModelFeatures) const
```

AST · строки 15803–15812

```
15805 Объявляет — std::size_t seed = 0;
15806 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkanMemoryModelFeatures.sType )
15807 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkanMemoryModelFeatures.pNext )
15808 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkanMemoryModelFeatures.vulkanMemoryModel )
15809 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkanMemoryModelFeatures.vulkanMemoryModelDeviceScope )
15810 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceVulkanMemoryModelFeatures.vulkanMemoryModelAvailabilityVisibilityChains )
15811 Возвращает seed
```

<a id="sym-1950559"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 15818 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceWorkgroupMemoryExplicitLayoutFeaturesKHR const & physicalDeviceWorkgroupMemoryExplicitLayoutFeaturesKHR) const
```

AST · строки 15818–15829

```
15821 Объявляет — std::size_t seed = 0;
15822 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceWorkgroupMemoryExplicitLayoutFeaturesKHR.sType )
15823 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceWorkgroupMemoryExplicitLayoutFeaturesKHR.pNext )
15824 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceWorkgroupMemoryExplicitLayoutFeaturesKHR.workgroupMemoryExplicitLayout )
15825 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceWorkgroupMemoryExplicitLayoutFeaturesKHR.workgroupMemoryExplicitLayoutScalarBlockLayout )
15826 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceWorkgroupMemoryExplicitLayoutFeaturesKHR.workgroupMemoryExplicitLayout8BitAccess )
15827 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceWorkgroupMemoryExplicitLayoutFeaturesKHR.workgroupMemoryExplicitLayout16BitAccess )
15828 Возвращает seed
```

<a id="sym-1950560"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 15835 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceYcbcr2Plane444FormatsFeaturesEXT const & physicalDeviceYcbcr2Plane444FormatsFeaturesEXT) const
```

AST · строки 15835–15843

```
15838 Объявляет — std::size_t seed = 0;
15839 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceYcbcr2Plane444FormatsFeaturesEXT.sType )
15840 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceYcbcr2Plane444FormatsFeaturesEXT.pNext )
15841 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceYcbcr2Plane444FormatsFeaturesEXT.ycbcr2plane444Formats )
15842 Возвращает seed
```

<a id="sym-1950561"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 15850 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceYcbcrDegammaFeaturesQCOM const & physicalDeviceYcbcrDegammaFeaturesQCOM) const
```

AST · строки 15850–15857

```
15852 Объявляет — std::size_t seed = 0;
15853 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceYcbcrDegammaFeaturesQCOM.sType )
15854 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceYcbcrDegammaFeaturesQCOM.pNext )
15855 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceYcbcrDegammaFeaturesQCOM.ycbcrDegamma )
15856 Возвращает seed
```

<a id="sym-1950562"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 15864 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceYcbcrImageArraysFeaturesEXT const & physicalDeviceYcbcrImageArraysFeaturesEXT) const
```

AST · строки 15864–15871

```
15866 Объявляет — std::size_t seed = 0;
15867 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceYcbcrImageArraysFeaturesEXT.sType )
15868 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceYcbcrImageArraysFeaturesEXT.pNext )
15869 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceYcbcrImageArraysFeaturesEXT.ycbcrImageArrays )
15870 Возвращает seed
```

<a id="sym-1950563"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 15878 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceZeroInitializeDeviceMemoryFeaturesEXT const & physicalDeviceZeroInitializeDeviceMemoryFeaturesEXT) const
```

AST · строки 15878–15886

```
15881 Объявляет — std::size_t seed = 0;
15882 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceZeroInitializeDeviceMemoryFeaturesEXT.sType )
15883 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceZeroInitializeDeviceMemoryFeaturesEXT.pNext )
15884 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceZeroInitializeDeviceMemoryFeaturesEXT.zeroInitializeDeviceMemory )
15885 Возвращает seed
```

<a id="sym-1950564"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 15893 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PhysicalDeviceZeroInitializeWorkgroupMemoryFeatures const & physicalDeviceZeroInitializeWorkgroupMemoryFeatures) const
```

AST · строки 15893–15901

```
15896 Объявляет — std::size_t seed = 0;
15897 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceZeroInitializeWorkgroupMemoryFeatures.sType )
15898 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceZeroInitializeWorkgroupMemoryFeatures.pNext )
15899 Вызывает VULKAN_HPP_HASH_COMBINE( seed, physicalDeviceZeroInitializeWorkgroupMemoryFeatures.shaderZeroInitializeWorkgroupMemory )
15900 Возвращает seed
```

<a id="sym-1950565"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 15907 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PipelineBinaryKeyKHR const & pipelineBinaryKeyKHR) const
```

AST · строки 15907–15918

```
15909 Объявляет — std::size_t seed = 0;
15910 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineBinaryKeyKHR.sType )
15911 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineBinaryKeyKHR.pNext )
15912 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineBinaryKeyKHR.keySize )
15913 Цикл — for ( size_t i = 0; i < VK_MAX_PIPELINE_BINARY_KEY_SIZE_KHR; ++i )
15915   Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineBinaryKeyKHR.key[i] )
15917 Возвращает seed
```

<a id="sym-1950566"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 15924 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PipelineBinaryDataKHR const & pipelineBinaryDataKHR) const
```

AST · строки 15924–15930

```
15926 Объявляет — std::size_t seed = 0;
15927 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineBinaryDataKHR.dataSize )
15928 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineBinaryDataKHR.pData )
15929 Возвращает seed
```

<a id="sym-1950567"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 15936 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PipelineBinaryKeysAndDataKHR const & pipelineBinaryKeysAndDataKHR) const
```

AST · строки 15936–15943

```
15938 Объявляет — std::size_t seed = 0;
15939 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineBinaryKeysAndDataKHR.binaryCount )
15940 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineBinaryKeysAndDataKHR.pPipelineBinaryKeys )
15941 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineBinaryKeysAndDataKHR.pPipelineBinaryData )
15942 Возвращает seed
```

<a id="sym-1950568"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 15949 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PipelineCreateInfoKHR const & pipelineCreateInfoKHR) const
```

AST · строки 15949–15955

```
15951 Объявляет — std::size_t seed = 0;
15952 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineCreateInfoKHR.sType )
15953 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineCreateInfoKHR.pNext )
15954 Возвращает seed
```

<a id="sym-1950569"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 15961 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PipelineBinaryCreateInfoKHR const & pipelineBinaryCreateInfoKHR) const
```

AST · строки 15961–15970

```
15963 Объявляет — std::size_t seed = 0;
15964 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineBinaryCreateInfoKHR.sType )
15965 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineBinaryCreateInfoKHR.pNext )
15966 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineBinaryCreateInfoKHR.pKeysAndDataInfo )
15967 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineBinaryCreateInfoKHR.pipeline )
15968 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineBinaryCreateInfoKHR.pPipelineCreateInfo )
15969 Возвращает seed
```

<a id="sym-1950570"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 15976 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PipelineBinaryDataInfoKHR const & pipelineBinaryDataInfoKHR) const
```

AST · строки 15976–15983

```
15978 Объявляет — std::size_t seed = 0;
15979 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineBinaryDataInfoKHR.sType )
15980 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineBinaryDataInfoKHR.pNext )
15981 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineBinaryDataInfoKHR.pipelineBinary )
15982 Возвращает seed
```

<a id="sym-1950571"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 15989 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PipelineBinaryHandlesInfoKHR const & pipelineBinaryHandlesInfoKHR) const
```

AST · строки 15989–15997

```
15991 Объявляет — std::size_t seed = 0;
15992 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineBinaryHandlesInfoKHR.sType )
15993 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineBinaryHandlesInfoKHR.pNext )
15994 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineBinaryHandlesInfoKHR.pipelineBinaryCount )
15995 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineBinaryHandlesInfoKHR.pPipelineBinaries )
15996 Возвращает seed
```

<a id="sym-1950572"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 16003 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PipelineBinaryInfoKHR const & pipelineBinaryInfoKHR) const
```

AST · строки 16003–16011

```
16005 Объявляет — std::size_t seed = 0;
16006 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineBinaryInfoKHR.sType )
16007 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineBinaryInfoKHR.pNext )
16008 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineBinaryInfoKHR.binaryCount )
16009 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineBinaryInfoKHR.pPipelineBinaries )
16010 Возвращает seed
```

<a id="sym-1950573"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 16017 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PipelineCacheCreateInfo const & pipelineCacheCreateInfo) const
```

AST · строки 16017–16026

```
16019 Объявляет — std::size_t seed = 0;
16020 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineCacheCreateInfo.sType )
16021 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineCacheCreateInfo.pNext )
16022 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineCacheCreateInfo.flags )
16023 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineCacheCreateInfo.initialDataSize )
16024 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineCacheCreateInfo.pInitialData )
16025 Возвращает seed
```

<a id="sym-1950574"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 16033 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PipelineCacheHeaderVersionDataGraphQCOM const & pipelineCacheHeaderVersionDataGraphQCOM) const
```

AST · строки 16033–16045

```
16035 Объявляет — std::size_t seed = 0;
16036 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineCacheHeaderVersionDataGraphQCOM.headerSize )
16037 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineCacheHeaderVersionDataGraphQCOM.headerVersion )
16038 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineCacheHeaderVersionDataGraphQCOM.cacheType )
16039 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineCacheHeaderVersionDataGraphQCOM.cacheVersion )
16040 Цикл — for ( size_t i = 0; i < VK_DATA_GRAPH_MODEL_TOOLCHAIN_VERSION_LENGTH_QCOM; ++i )
16042   Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineCacheHeaderVersionDataGraphQCOM.toolchainVersion[i] )
16044 Возвращает seed
```

<a id="sym-1950575"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 16051 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PipelineCacheHeaderVersionOne const & pipelineCacheHeaderVersionOne) const
```

AST · строки 16051–16063

```
16053 Объявляет — std::size_t seed = 0;
16054 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineCacheHeaderVersionOne.headerSize )
16055 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineCacheHeaderVersionOne.headerVersion )
16056 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineCacheHeaderVersionOne.vendorID )
16057 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineCacheHeaderVersionOne.deviceID )
16058 Цикл — for ( size_t i = 0; i < VK_UUID_SIZE; ++i )
16060   Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineCacheHeaderVersionOne.pipelineCacheUUID[i] )
16062 Возвращает seed
```

<a id="sym-1950576"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 16069 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PipelineColorBlendAdvancedStateCreateInfoEXT const & pipelineColorBlendAdvancedStateCreateInfoEXT) const
```

AST · строки 16069–16079

```
16072 Объявляет — std::size_t seed = 0;
16073 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineColorBlendAdvancedStateCreateInfoEXT.sType )
16074 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineColorBlendAdvancedStateCreateInfoEXT.pNext )
16075 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineColorBlendAdvancedStateCreateInfoEXT.srcPremultiplied )
16076 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineColorBlendAdvancedStateCreateInfoEXT.dstPremultiplied )
16077 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineColorBlendAdvancedStateCreateInfoEXT.blendOverlap )
16078 Возвращает seed
```

<a id="sym-1950577"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 16085 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PipelineColorWriteCreateInfoEXT const & pipelineColorWriteCreateInfoEXT) const
```

AST · строки 16085–16093

```
16087 Объявляет — std::size_t seed = 0;
16088 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineColorWriteCreateInfoEXT.sType )
16089 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineColorWriteCreateInfoEXT.pNext )
16090 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineColorWriteCreateInfoEXT.attachmentCount )
16091 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineColorWriteCreateInfoEXT.pColorWriteEnables )
16092 Возвращает seed
```

<a id="sym-1950578"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 16099 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PipelineCompilerControlCreateInfoAMD const & pipelineCompilerControlCreateInfoAMD) const
```

AST · строки 16099–16106

```
16101 Объявляет — std::size_t seed = 0;
16102 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineCompilerControlCreateInfoAMD.sType )
16103 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineCompilerControlCreateInfoAMD.pNext )
16104 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineCompilerControlCreateInfoAMD.compilerControlFlags )
16105 Возвращает seed
```

<a id="sym-1950579"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 16112 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PipelineCoverageModulationStateCreateInfoNV const & pipelineCoverageModulationStateCreateInfoNV) const
```

AST · строки 16112–16124

```
16115 Объявляет — std::size_t seed = 0;
16116 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineCoverageModulationStateCreateInfoNV.sType )
16117 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineCoverageModulationStateCreateInfoNV.pNext )
16118 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineCoverageModulationStateCreateInfoNV.flags )
16119 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineCoverageModulationStateCreateInfoNV.coverageModulationMode )
16120 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineCoverageModulationStateCreateInfoNV.coverageModulationTableEnable )
16121 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineCoverageModulationStateCreateInfoNV.coverageModulationTableCount )
16122 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineCoverageModulationStateCreateInfoNV.pCoverageModulationTable )
16123 Возвращает seed
```

<a id="sym-1950580"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 16130 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PipelineCoverageReductionStateCreateInfoNV const & pipelineCoverageReductionStateCreateInfoNV) const
```

AST · строки 16130–16139

```
16133 Объявляет — std::size_t seed = 0;
16134 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineCoverageReductionStateCreateInfoNV.sType )
16135 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineCoverageReductionStateCreateInfoNV.pNext )
16136 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineCoverageReductionStateCreateInfoNV.flags )
16137 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineCoverageReductionStateCreateInfoNV.coverageReductionMode )
16138 Возвращает seed
```

<a id="sym-1950581"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 16146 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PipelineCoverageToColorStateCreateInfoNV const & pipelineCoverageToColorStateCreateInfoNV) const
```

AST · строки 16146–16155

```
16148 Объявляет — std::size_t seed = 0;
16149 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineCoverageToColorStateCreateInfoNV.sType )
16150 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineCoverageToColorStateCreateInfoNV.pNext )
16151 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineCoverageToColorStateCreateInfoNV.flags )
16152 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineCoverageToColorStateCreateInfoNV.coverageToColorEnable )
16153 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineCoverageToColorStateCreateInfoNV.coverageToColorLocation )
16154 Возвращает seed
```

<a id="sym-1950582"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 16161 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PipelineCreateFlags2CreateInfo const & pipelineCreateFlags2CreateInfo) const
```

AST · строки 16161–16168

```
16163 Объявляет — std::size_t seed = 0;
16164 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineCreateFlags2CreateInfo.sType )
16165 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineCreateFlags2CreateInfo.pNext )
16166 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineCreateFlags2CreateInfo.flags )
16167 Возвращает seed
```

<a id="sym-1950583"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 16174 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PipelineCreationFeedback const & pipelineCreationFeedback) const
```

AST · строки 16174–16180

```
16176 Объявляет — std::size_t seed = 0;
16177 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineCreationFeedback.flags )
16178 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineCreationFeedback.duration )
16179 Возвращает seed
```

<a id="sym-1950584"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 16186 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PipelineCreationFeedbackCreateInfo const & pipelineCreationFeedbackCreateInfo) const
```

AST · строки 16186–16195

```
16188 Объявляет — std::size_t seed = 0;
16189 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineCreationFeedbackCreateInfo.sType )
16190 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineCreationFeedbackCreateInfo.pNext )
16191 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineCreationFeedbackCreateInfo.pPipelineCreationFeedback )
16192 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineCreationFeedbackCreateInfo.pipelineStageCreationFeedbackCount )
16193 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineCreationFeedbackCreateInfo.pPipelineStageCreationFeedbacks )
16194 Возвращает seed
```

<a id="sym-1950585"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 16201 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PipelineDiscardRectangleStateCreateInfoEXT const & pipelineDiscardRectangleStateCreateInfoEXT) const
```

AST · строки 16201–16212

```
16204 Объявляет — std::size_t seed = 0;
16205 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineDiscardRectangleStateCreateInfoEXT.sType )
16206 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineDiscardRectangleStateCreateInfoEXT.pNext )
16207 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineDiscardRectangleStateCreateInfoEXT.flags )
16208 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineDiscardRectangleStateCreateInfoEXT.discardRectangleMode )
16209 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineDiscardRectangleStateCreateInfoEXT.discardRectangleCount )
16210 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineDiscardRectangleStateCreateInfoEXT.pDiscardRectangles )
16211 Возвращает seed
```

<a id="sym-1950586"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 16218 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PipelineExecutableInfoKHR const & pipelineExecutableInfoKHR) const
```

AST · строки 16218–16226

```
16220 Объявляет — std::size_t seed = 0;
16221 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineExecutableInfoKHR.sType )
16222 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineExecutableInfoKHR.pNext )
16223 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineExecutableInfoKHR.pipeline )
16224 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineExecutableInfoKHR.executableIndex )
16225 Возвращает seed
```

<a id="sym-1950587"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 16232 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PipelineExecutableInternalRepresentationKHR const & pipelineExecutableInternalRepresentationKHR) const
```

AST · строки 16232–16250

```
16235 Объявляет — std::size_t seed = 0;
16236 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineExecutableInternalRepresentationKHR.sType )
16237 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineExecutableInternalRepresentationKHR.pNext )
16238 Цикл — for ( size_t i = 0; i < VK_MAX_DESCRIPTION_SIZE; ++i )
16240   Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineExecutableInternalRepresentationKHR.name[i] )
16242 Цикл — for ( size_t i = 0; i < VK_MAX_DESCRIPTION_SIZE; ++i )
16244   Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineExecutableInternalRepresentationKHR.description[i] )
16246 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineExecutableInternalRepresentationKHR.isText )
16247 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineExecutableInternalRepresentationKHR.dataSize )
16248 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineExecutableInternalRepresentationKHR.pData )
16249 Возвращает seed
```

<a id="sym-1950588"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 16256 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PipelineExecutablePropertiesKHR const & pipelineExecutablePropertiesKHR) const
```

AST · строки 16256–16272

```
16258 Объявляет — std::size_t seed = 0;
16259 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineExecutablePropertiesKHR.sType )
16260 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineExecutablePropertiesKHR.pNext )
16261 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineExecutablePropertiesKHR.stages )
16262 Цикл — for ( size_t i = 0; i < VK_MAX_DESCRIPTION_SIZE; ++i )
16264   Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineExecutablePropertiesKHR.name[i] )
16266 Цикл — for ( size_t i = 0; i < VK_MAX_DESCRIPTION_SIZE; ++i )
16268   Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineExecutablePropertiesKHR.description[i] )
16270 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineExecutablePropertiesKHR.subgroupSize )
16271 Возвращает seed
```

<a id="sym-1950589"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 16278 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PipelineFragmentDensityMapLayeredCreateInfoVALVE const & pipelineFragmentDensityMapLayeredCreateInfoVALVE) const
```

AST · строки 16278–16286

```
16281 Объявляет — std::size_t seed = 0;
16282 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineFragmentDensityMapLayeredCreateInfoVALVE.sType )
16283 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineFragmentDensityMapLayeredCreateInfoVALVE.pNext )
16284 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineFragmentDensityMapLayeredCreateInfoVALVE.maxFragmentDensityMapLayers )
16285 Возвращает seed
```

<a id="sym-1950590"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 16292 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PipelineFragmentShadingRateEnumStateCreateInfoNV const & pipelineFragmentShadingRateEnumStateCreateInfoNV) const
```

AST · строки 16292–16305

```
16295 Объявляет — std::size_t seed = 0;
16296 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineFragmentShadingRateEnumStateCreateInfoNV.sType )
16297 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineFragmentShadingRateEnumStateCreateInfoNV.pNext )
16298 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineFragmentShadingRateEnumStateCreateInfoNV.shadingRateType )
16299 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineFragmentShadingRateEnumStateCreateInfoNV.shadingRate )
16300 Цикл — for ( size_t i = 0; i < 2; ++i )
16302   Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineFragmentShadingRateEnumStateCreateInfoNV.combinerOps[i] )
16304 Возвращает seed
```

<a id="sym-1950591"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 16311 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PipelineFragmentShadingRateStateCreateInfoKHR const & pipelineFragmentShadingRateStateCreateInfoKHR) const
```

AST · строки 16311–16323

```
16314 Объявляет — std::size_t seed = 0;
16315 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineFragmentShadingRateStateCreateInfoKHR.sType )
16316 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineFragmentShadingRateStateCreateInfoKHR.pNext )
16317 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineFragmentShadingRateStateCreateInfoKHR.fragmentSize )
16318 Цикл — for ( size_t i = 0; i < 2; ++i )
16320   Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineFragmentShadingRateStateCreateInfoKHR.combinerOps[i] )
16322 Возвращает seed
```

<a id="sym-1950592"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 16329 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PipelineIndirectDeviceAddressInfoNV const & pipelineIndirectDeviceAddressInfoNV) const
```

AST · строки 16329–16337

```
16331 Объявляет — std::size_t seed = 0;
16332 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineIndirectDeviceAddressInfoNV.sType )
16333 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineIndirectDeviceAddressInfoNV.pNext )
16334 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineIndirectDeviceAddressInfoNV.pipelineBindPoint )
16335 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineIndirectDeviceAddressInfoNV.pipeline )
16336 Возвращает seed
```

<a id="sym-1950593"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 16343 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PipelineInfoKHR const & pipelineInfoKHR) const
```

AST · строки 16343–16350

```
16345 Объявляет — std::size_t seed = 0;
16346 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineInfoKHR.sType )
16347 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineInfoKHR.pNext )
16348 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineInfoKHR.pipeline )
16349 Возвращает seed
```

<a id="sym-1950594"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 16356 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PipelineLayoutCreateInfo const & pipelineLayoutCreateInfo) const
```

AST · строки 16356–16367

```
16358 Объявляет — std::size_t seed = 0;
16359 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineLayoutCreateInfo.sType )
16360 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineLayoutCreateInfo.pNext )
16361 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineLayoutCreateInfo.flags )
16362 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineLayoutCreateInfo.setLayoutCount )
16363 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineLayoutCreateInfo.pSetLayouts )
16364 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineLayoutCreateInfo.pushConstantRangeCount )
16365 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineLayoutCreateInfo.pPushConstantRanges )
16366 Возвращает seed
```

<a id="sym-1950595"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 16373 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PipelinePropertiesIdentifierEXT const & pipelinePropertiesIdentifierEXT) const
```

AST · строки 16373–16383

```
16375 Объявляет — std::size_t seed = 0;
16376 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelinePropertiesIdentifierEXT.sType )
16377 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelinePropertiesIdentifierEXT.pNext )
16378 Цикл — for ( size_t i = 0; i < VK_UUID_SIZE; ++i )
16380   Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelinePropertiesIdentifierEXT.pipelineIdentifier[i] )
16382 Возвращает seed
```

<a id="sym-1950596"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 16390 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PipelineRasterizationConservativeStateCreateInfoEXT const & pipelineRasterizationConservativeStateCreateInfoEXT) const
```

AST · строки 16390–16400

```
16393 Объявляет — std::size_t seed = 0;
16394 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineRasterizationConservativeStateCreateInfoEXT.sType )
16395 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineRasterizationConservativeStateCreateInfoEXT.pNext )
16396 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineRasterizationConservativeStateCreateInfoEXT.flags )
16397 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineRasterizationConservativeStateCreateInfoEXT.conservativeRasterizationMode )
16398 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineRasterizationConservativeStateCreateInfoEXT.extraPrimitiveOverestimationSize )
16399 Возвращает seed
```

<a id="sym-1950597"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 16406 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PipelineRasterizationDepthClipStateCreateInfoEXT const & pipelineRasterizationDepthClipStateCreateInfoEXT) const
```

AST · строки 16406–16415

```
16409 Объявляет — std::size_t seed = 0;
16410 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineRasterizationDepthClipStateCreateInfoEXT.sType )
16411 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineRasterizationDepthClipStateCreateInfoEXT.pNext )
16412 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineRasterizationDepthClipStateCreateInfoEXT.flags )
16413 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineRasterizationDepthClipStateCreateInfoEXT.depthClipEnable )
16414 Возвращает seed
```

<a id="sym-1950598"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 16422 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PipelineRasterizationLineStateCreateInfo const & pipelineRasterizationLineStateCreateInfo) const
```

AST · строки 16422–16432

```
16424 Объявляет — std::size_t seed = 0;
16425 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineRasterizationLineStateCreateInfo.sType )
16426 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineRasterizationLineStateCreateInfo.pNext )
16427 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineRasterizationLineStateCreateInfo.lineRasterizationMode )
16428 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineRasterizationLineStateCreateInfo.stippledLineEnable )
16429 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineRasterizationLineStateCreateInfo.lineStippleFactor )
16430 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineRasterizationLineStateCreateInfo.lineStipplePattern )
16431 Возвращает seed
```

<a id="sym-1950599"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 16438 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PipelineRasterizationProvokingVertexStateCreateInfoEXT const & pipelineRasterizationProvokingVertexStateCreateInfoEXT) const
```

AST · строки 16438–16446

```
16441 Объявляет — std::size_t seed = 0;
16442 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineRasterizationProvokingVertexStateCreateInfoEXT.sType )
16443 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineRasterizationProvokingVertexStateCreateInfoEXT.pNext )
16444 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineRasterizationProvokingVertexStateCreateInfoEXT.provokingVertexMode )
16445 Возвращает seed
```

<a id="sym-1950600"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 16452 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PipelineRasterizationStateRasterizationOrderAMD const & pipelineRasterizationStateRasterizationOrderAMD) const
```

AST · строки 16452–16460

```
16455 Объявляет — std::size_t seed = 0;
16456 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineRasterizationStateRasterizationOrderAMD.sType )
16457 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineRasterizationStateRasterizationOrderAMD.pNext )
16458 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineRasterizationStateRasterizationOrderAMD.rasterizationOrder )
16459 Возвращает seed
```

<a id="sym-1950601"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 16466 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PipelineRasterizationStateStreamCreateInfoEXT const & pipelineRasterizationStateStreamCreateInfoEXT) const
```

AST · строки 16466–16475

```
16469 Объявляет — std::size_t seed = 0;
16470 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineRasterizationStateStreamCreateInfoEXT.sType )
16471 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineRasterizationStateStreamCreateInfoEXT.pNext )
16472 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineRasterizationStateStreamCreateInfoEXT.flags )
16473 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineRasterizationStateStreamCreateInfoEXT.rasterizationStream )
16474 Возвращает seed
```

<a id="sym-1950602"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 16481 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PipelineRenderingCreateInfo const & pipelineRenderingCreateInfo) const
```

AST · строки 16481–16492

```
16483 Объявляет — std::size_t seed = 0;
16484 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineRenderingCreateInfo.sType )
16485 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineRenderingCreateInfo.pNext )
16486 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineRenderingCreateInfo.viewMask )
16487 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineRenderingCreateInfo.colorAttachmentCount )
16488 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineRenderingCreateInfo.pColorAttachmentFormats )
16489 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineRenderingCreateInfo.depthAttachmentFormat )
16490 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineRenderingCreateInfo.stencilAttachmentFormat )
16491 Возвращает seed
```

<a id="sym-1950603"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 16499 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PipelineRepresentativeFragmentTestStateCreateInfoNV const & pipelineRepresentativeFragmentTestStateCreateInfoNV) const
```

AST · строки 16499–16507

```
16502 Объявляет — std::size_t seed = 0;
16503 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineRepresentativeFragmentTestStateCreateInfoNV.sType )
16504 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineRepresentativeFragmentTestStateCreateInfoNV.pNext )
16505 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineRepresentativeFragmentTestStateCreateInfoNV.representativeFragmentTestEnable )
16506 Возвращает seed
```

<a id="sym-1950604"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 16513 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PipelineRobustnessCreateInfo const & pipelineRobustnessCreateInfo) const
```

AST · строки 16513–16523

```
16515 Объявляет — std::size_t seed = 0;
16516 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineRobustnessCreateInfo.sType )
16517 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineRobustnessCreateInfo.pNext )
16518 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineRobustnessCreateInfo.storageBuffers )
16519 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineRobustnessCreateInfo.uniformBuffers )
16520 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineRobustnessCreateInfo.vertexInputs )
16521 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineRobustnessCreateInfo.images )
16522 Возвращает seed
```

<a id="sym-1950605"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 16530 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PipelineSampleLocationsStateCreateInfoEXT const & pipelineSampleLocationsStateCreateInfoEXT) const
```

AST · строки 16530–16538

```
16532 Объявляет — std::size_t seed = 0;
16533 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineSampleLocationsStateCreateInfoEXT.sType )
16534 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineSampleLocationsStateCreateInfoEXT.pNext )
16535 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineSampleLocationsStateCreateInfoEXT.sampleLocationsEnable )
16536 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineSampleLocationsStateCreateInfoEXT.sampleLocationsInfo )
16537 Возвращает seed
```

<a id="sym-1950606"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 16544 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PipelineShaderStageModuleIdentifierCreateInfoEXT const & pipelineShaderStageModuleIdentifierCreateInfoEXT) const
```

AST · строки 16544–16553

```
16547 Объявляет — std::size_t seed = 0;
16548 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineShaderStageModuleIdentifierCreateInfoEXT.sType )
16549 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineShaderStageModuleIdentifierCreateInfoEXT.pNext )
16550 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineShaderStageModuleIdentifierCreateInfoEXT.identifierSize )
16551 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineShaderStageModuleIdentifierCreateInfoEXT.pIdentifier )
16552 Возвращает seed
```

<a id="sym-1950607"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 16561 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PipelineShaderStageNodeCreateInfoAMDX const & pipelineShaderStageNodeCreateInfoAMDX) const
```

AST · строки 16561–16572

```
16563 Объявляет — std::size_t seed = 0;
16564 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineShaderStageNodeCreateInfoAMDX.sType )
16565 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineShaderStageNodeCreateInfoAMDX.pNext )
16566 Цикл — for ( const char * p = pipelineShaderStageNodeCreateInfoAMDX.pName; *p != '\0'; ++p )
16568   Вызывает VULKAN_HPP_HASH_COMBINE( seed, *p )
16570 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineShaderStageNodeCreateInfoAMDX.index )
16571 Возвращает seed
```

<a id="sym-1950608"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 16579 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PipelineShaderStageRequiredSubgroupSizeCreateInfo const & pipelineShaderStageRequiredSubgroupSizeCreateInfo) const
```

AST · строки 16579–16587

```
16582 Объявляет — std::size_t seed = 0;
16583 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineShaderStageRequiredSubgroupSizeCreateInfo.sType )
16584 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineShaderStageRequiredSubgroupSizeCreateInfo.pNext )
16585 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineShaderStageRequiredSubgroupSizeCreateInfo.requiredSubgroupSize )
16586 Возвращает seed
```

<a id="sym-1950609"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 16593 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PipelineTessellationDomainOriginStateCreateInfo const & pipelineTessellationDomainOriginStateCreateInfo) const
```

AST · строки 16593–16601

```
16596 Объявляет — std::size_t seed = 0;
16597 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineTessellationDomainOriginStateCreateInfo.sType )
16598 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineTessellationDomainOriginStateCreateInfo.pNext )
16599 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineTessellationDomainOriginStateCreateInfo.domainOrigin )
16600 Возвращает seed
```

<a id="sym-1950610"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 16607 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::VertexInputBindingDivisorDescription const & vertexInputBindingDivisorDescription) const
```

AST · строки 16607–16613

```
16609 Объявляет — std::size_t seed = 0;
16610 Вызывает VULKAN_HPP_HASH_COMBINE( seed, vertexInputBindingDivisorDescription.binding )
16611 Вызывает VULKAN_HPP_HASH_COMBINE( seed, vertexInputBindingDivisorDescription.divisor )
16612 Возвращает seed
```

<a id="sym-1950611"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 16620 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PipelineVertexInputDivisorStateCreateInfo const & pipelineVertexInputDivisorStateCreateInfo) const
```

AST · строки 16620–16628

```
16622 Объявляет — std::size_t seed = 0;
16623 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineVertexInputDivisorStateCreateInfo.sType )
16624 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineVertexInputDivisorStateCreateInfo.pNext )
16625 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineVertexInputDivisorStateCreateInfo.vertexBindingDivisorCount )
16626 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineVertexInputDivisorStateCreateInfo.pVertexBindingDivisors )
16627 Возвращает seed
```

<a id="sym-1950612"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 16635 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PipelineViewportCoarseSampleOrderStateCreateInfoNV const & pipelineViewportCoarseSampleOrderStateCreateInfoNV) const
```

AST · строки 16635–16645

```
16638 Объявляет — std::size_t seed = 0;
16639 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineViewportCoarseSampleOrderStateCreateInfoNV.sType )
16640 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineViewportCoarseSampleOrderStateCreateInfoNV.pNext )
16641 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineViewportCoarseSampleOrderStateCreateInfoNV.sampleOrderType )
16642 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineViewportCoarseSampleOrderStateCreateInfoNV.customSampleOrderCount )
16643 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineViewportCoarseSampleOrderStateCreateInfoNV.pCustomSampleOrders )
16644 Возвращает seed
```

<a id="sym-1950613"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 16651 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PipelineViewportDepthClampControlCreateInfoEXT const & pipelineViewportDepthClampControlCreateInfoEXT) const
```

AST · строки 16651–16660

```
16654 Объявляет — std::size_t seed = 0;
16655 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineViewportDepthClampControlCreateInfoEXT.sType )
16656 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineViewportDepthClampControlCreateInfoEXT.pNext )
16657 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineViewportDepthClampControlCreateInfoEXT.depthClampMode )
16658 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineViewportDepthClampControlCreateInfoEXT.pDepthClampRange )
16659 Возвращает seed
```

<a id="sym-1950614"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 16666 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PipelineViewportDepthClipControlCreateInfoEXT const & pipelineViewportDepthClipControlCreateInfoEXT) const
```

AST · строки 16666–16674

```
16669 Объявляет — std::size_t seed = 0;
16670 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineViewportDepthClipControlCreateInfoEXT.sType )
16671 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineViewportDepthClipControlCreateInfoEXT.pNext )
16672 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineViewportDepthClipControlCreateInfoEXT.negativeOneToOne )
16673 Возвращает seed
```

<a id="sym-1950615"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 16680 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PipelineViewportExclusiveScissorStateCreateInfoNV const & pipelineViewportExclusiveScissorStateCreateInfoNV) const
```

AST · строки 16680–16689

```
16683 Объявляет — std::size_t seed = 0;
16684 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineViewportExclusiveScissorStateCreateInfoNV.sType )
16685 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineViewportExclusiveScissorStateCreateInfoNV.pNext )
16686 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineViewportExclusiveScissorStateCreateInfoNV.exclusiveScissorCount )
16687 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineViewportExclusiveScissorStateCreateInfoNV.pExclusiveScissors )
16688 Возвращает seed
```

<a id="sym-1950616"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 16695 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::ShadingRatePaletteNV const & shadingRatePaletteNV) const
```

AST · строки 16695–16701

```
16697 Объявляет — std::size_t seed = 0;
16698 Вызывает VULKAN_HPP_HASH_COMBINE( seed, shadingRatePaletteNV.shadingRatePaletteEntryCount )
16699 Вызывает VULKAN_HPP_HASH_COMBINE( seed, shadingRatePaletteNV.pShadingRatePaletteEntries )
16700 Возвращает seed
```

<a id="sym-1950617"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 16707 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PipelineViewportShadingRateImageStateCreateInfoNV const & pipelineViewportShadingRateImageStateCreateInfoNV) const
```

AST · строки 16707–16717

```
16710 Объявляет — std::size_t seed = 0;
16711 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineViewportShadingRateImageStateCreateInfoNV.sType )
16712 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineViewportShadingRateImageStateCreateInfoNV.pNext )
16713 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineViewportShadingRateImageStateCreateInfoNV.shadingRateImageEnable )
16714 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineViewportShadingRateImageStateCreateInfoNV.viewportCount )
16715 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineViewportShadingRateImageStateCreateInfoNV.pShadingRatePalettes )
16716 Возвращает seed
```

<a id="sym-1950618"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 16723 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::ViewportSwizzleNV const & viewportSwizzleNV) const
```

AST · строки 16723–16731

```
16725 Объявляет — std::size_t seed = 0;
16726 Вызывает VULKAN_HPP_HASH_COMBINE( seed, viewportSwizzleNV.x )
16727 Вызывает VULKAN_HPP_HASH_COMBINE( seed, viewportSwizzleNV.y )
16728 Вызывает VULKAN_HPP_HASH_COMBINE( seed, viewportSwizzleNV.z )
16729 Вызывает VULKAN_HPP_HASH_COMBINE( seed, viewportSwizzleNV.w )
16730 Возвращает seed
```

<a id="sym-1950619"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 16738 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PipelineViewportSwizzleStateCreateInfoNV const & pipelineViewportSwizzleStateCreateInfoNV) const
```

AST · строки 16738–16747

```
16740 Объявляет — std::size_t seed = 0;
16741 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineViewportSwizzleStateCreateInfoNV.sType )
16742 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineViewportSwizzleStateCreateInfoNV.pNext )
16743 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineViewportSwizzleStateCreateInfoNV.flags )
16744 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineViewportSwizzleStateCreateInfoNV.viewportCount )
16745 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineViewportSwizzleStateCreateInfoNV.pViewportSwizzles )
16746 Возвращает seed
```

<a id="sym-1950620"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 16753 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::ViewportWScalingNV const & viewportWScalingNV) const
```

AST · строки 16753–16759

```
16755 Объявляет — std::size_t seed = 0;
16756 Вызывает VULKAN_HPP_HASH_COMBINE( seed, viewportWScalingNV.xcoeff )
16757 Вызывает VULKAN_HPP_HASH_COMBINE( seed, viewportWScalingNV.ycoeff )
16758 Возвращает seed
```

<a id="sym-1950621"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 16766 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PipelineViewportWScalingStateCreateInfoNV const & pipelineViewportWScalingStateCreateInfoNV) const
```

AST · строки 16766–16775

```
16768 Объявляет — std::size_t seed = 0;
16769 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineViewportWScalingStateCreateInfoNV.sType )
16770 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineViewportWScalingStateCreateInfoNV.pNext )
16771 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineViewportWScalingStateCreateInfoNV.viewportWScalingEnable )
16772 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineViewportWScalingStateCreateInfoNV.viewportCount )
16773 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pipelineViewportWScalingStateCreateInfoNV.pViewportWScalings )
16774 Возвращает seed
```

<a id="sym-1950622"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 16782 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PresentFrameTokenGGP const & presentFrameTokenGGP) const
```

AST · строки 16782–16789

```
16784 Объявляет — std::size_t seed = 0;
16785 Вызывает VULKAN_HPP_HASH_COMBINE( seed, presentFrameTokenGGP.sType )
16786 Вызывает VULKAN_HPP_HASH_COMBINE( seed, presentFrameTokenGGP.pNext )
16787 Вызывает VULKAN_HPP_HASH_COMBINE( seed, presentFrameTokenGGP.frameToken )
16788 Возвращает seed
```

<a id="sym-1950623"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 16796 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PresentId2KHR const & presentId2KHR) const
```

AST · строки 16796–16804

```
16798 Объявляет — std::size_t seed = 0;
16799 Вызывает VULKAN_HPP_HASH_COMBINE( seed, presentId2KHR.sType )
16800 Вызывает VULKAN_HPP_HASH_COMBINE( seed, presentId2KHR.pNext )
16801 Вызывает VULKAN_HPP_HASH_COMBINE( seed, presentId2KHR.swapchainCount )
16802 Вызывает VULKAN_HPP_HASH_COMBINE( seed, presentId2KHR.pPresentIds )
16803 Возвращает seed
```

<a id="sym-1950624"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 16810 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PresentIdKHR const & presentIdKHR) const
```

AST · строки 16810–16818

```
16812 Объявляет — std::size_t seed = 0;
16813 Вызывает VULKAN_HPP_HASH_COMBINE( seed, presentIdKHR.sType )
16814 Вызывает VULKAN_HPP_HASH_COMBINE( seed, presentIdKHR.pNext )
16815 Вызывает VULKAN_HPP_HASH_COMBINE( seed, presentIdKHR.swapchainCount )
16816 Вызывает VULKAN_HPP_HASH_COMBINE( seed, presentIdKHR.pPresentIds )
16817 Возвращает seed
```

<a id="sym-1950625"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 16824 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PresentInfoKHR const & presentInfoKHR) const
```

AST · строки 16824–16836

```
16826 Объявляет — std::size_t seed = 0;
16827 Вызывает VULKAN_HPP_HASH_COMBINE( seed, presentInfoKHR.sType )
16828 Вызывает VULKAN_HPP_HASH_COMBINE( seed, presentInfoKHR.pNext )
16829 Вызывает VULKAN_HPP_HASH_COMBINE( seed, presentInfoKHR.waitSemaphoreCount )
16830 Вызывает VULKAN_HPP_HASH_COMBINE( seed, presentInfoKHR.pWaitSemaphores )
16831 Вызывает VULKAN_HPP_HASH_COMBINE( seed, presentInfoKHR.swapchainCount )
16832 Вызывает VULKAN_HPP_HASH_COMBINE( seed, presentInfoKHR.pSwapchains )
16833 Вызывает VULKAN_HPP_HASH_COMBINE( seed, presentInfoKHR.pImageIndices )
16834 Вызывает VULKAN_HPP_HASH_COMBINE( seed, presentInfoKHR.pResults )
16835 Возвращает seed
```

<a id="sym-1950626"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 16842 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::RectLayerKHR const & rectLayerKHR) const
```

AST · строки 16842–16849

```
16844 Объявляет — std::size_t seed = 0;
16845 Вызывает VULKAN_HPP_HASH_COMBINE( seed, rectLayerKHR.offset )
16846 Вызывает VULKAN_HPP_HASH_COMBINE( seed, rectLayerKHR.extent )
16847 Вызывает VULKAN_HPP_HASH_COMBINE( seed, rectLayerKHR.layer )
16848 Возвращает seed
```

<a id="sym-1950627"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 16855 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PresentRegionKHR const & presentRegionKHR) const
```

AST · строки 16855–16861

```
16857 Объявляет — std::size_t seed = 0;
16858 Вызывает VULKAN_HPP_HASH_COMBINE( seed, presentRegionKHR.rectangleCount )
16859 Вызывает VULKAN_HPP_HASH_COMBINE( seed, presentRegionKHR.pRectangles )
16860 Возвращает seed
```

<a id="sym-1950628"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 16867 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PresentRegionsKHR const & presentRegionsKHR) const
```

AST · строки 16867–16875

```
16869 Объявляет — std::size_t seed = 0;
16870 Вызывает VULKAN_HPP_HASH_COMBINE( seed, presentRegionsKHR.sType )
16871 Вызывает VULKAN_HPP_HASH_COMBINE( seed, presentRegionsKHR.pNext )
16872 Вызывает VULKAN_HPP_HASH_COMBINE( seed, presentRegionsKHR.swapchainCount )
16873 Вызывает VULKAN_HPP_HASH_COMBINE( seed, presentRegionsKHR.pRegions )
16874 Возвращает seed
```

<a id="sym-1950629"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 16881 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PresentTimeGOOGLE const & presentTimeGOOGLE) const
```

AST · строки 16881–16887

```
16883 Объявляет — std::size_t seed = 0;
16884 Вызывает VULKAN_HPP_HASH_COMBINE( seed, presentTimeGOOGLE.presentID )
16885 Вызывает VULKAN_HPP_HASH_COMBINE( seed, presentTimeGOOGLE.desiredPresentTime )
16886 Возвращает seed
```

<a id="sym-1950630"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 16893 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PresentTimesInfoGOOGLE const & presentTimesInfoGOOGLE) const
```

AST · строки 16893–16901

```
16895 Объявляет — std::size_t seed = 0;
16896 Вызывает VULKAN_HPP_HASH_COMBINE( seed, presentTimesInfoGOOGLE.sType )
16897 Вызывает VULKAN_HPP_HASH_COMBINE( seed, presentTimesInfoGOOGLE.pNext )
16898 Вызывает VULKAN_HPP_HASH_COMBINE( seed, presentTimesInfoGOOGLE.swapchainCount )
16899 Вызывает VULKAN_HPP_HASH_COMBINE( seed, presentTimesInfoGOOGLE.pTimes )
16900 Возвращает seed
```

<a id="sym-1950631"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 16907 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PresentTimingInfoEXT const & presentTimingInfoEXT) const
```

AST · строки 16907–16918

```
16909 Объявляет — std::size_t seed = 0;
16910 Вызывает VULKAN_HPP_HASH_COMBINE( seed, presentTimingInfoEXT.sType )
16911 Вызывает VULKAN_HPP_HASH_COMBINE( seed, presentTimingInfoEXT.pNext )
16912 Вызывает VULKAN_HPP_HASH_COMBINE( seed, presentTimingInfoEXT.flags )
16913 Вызывает VULKAN_HPP_HASH_COMBINE( seed, presentTimingInfoEXT.targetTime )
16914 Вызывает VULKAN_HPP_HASH_COMBINE( seed, presentTimingInfoEXT.timeDomainId )
16915 Вызывает VULKAN_HPP_HASH_COMBINE( seed, presentTimingInfoEXT.presentStageQueries )
16916 Вызывает VULKAN_HPP_HASH_COMBINE( seed, presentTimingInfoEXT.targetTimeDomainPresentStage )
16917 Возвращает seed
```

<a id="sym-1950632"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 16924 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PresentTimingSurfaceCapabilitiesEXT const & presentTimingSurfaceCapabilitiesEXT) const
```

AST · строки 16924–16934

```
16926 Объявляет — std::size_t seed = 0;
16927 Вызывает VULKAN_HPP_HASH_COMBINE( seed, presentTimingSurfaceCapabilitiesEXT.sType )
16928 Вызывает VULKAN_HPP_HASH_COMBINE( seed, presentTimingSurfaceCapabilitiesEXT.pNext )
16929 Вызывает VULKAN_HPP_HASH_COMBINE( seed, presentTimingSurfaceCapabilitiesEXT.presentTimingSupported )
16930 Вызывает VULKAN_HPP_HASH_COMBINE( seed, presentTimingSurfaceCapabilitiesEXT.presentAtAbsoluteTimeSupported )
16931 Вызывает VULKAN_HPP_HASH_COMBINE( seed, presentTimingSurfaceCapabilitiesEXT.presentAtRelativeTimeSupported )
16932 Вызывает VULKAN_HPP_HASH_COMBINE( seed, presentTimingSurfaceCapabilitiesEXT.presentStageQueries )
16933 Возвращает seed
```

<a id="sym-1950633"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 16940 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PresentTimingsInfoEXT const & presentTimingsInfoEXT) const
```

AST · строки 16940–16948

```
16942 Объявляет — std::size_t seed = 0;
16943 Вызывает VULKAN_HPP_HASH_COMBINE( seed, presentTimingsInfoEXT.sType )
16944 Вызывает VULKAN_HPP_HASH_COMBINE( seed, presentTimingsInfoEXT.pNext )
16945 Вызывает VULKAN_HPP_HASH_COMBINE( seed, presentTimingsInfoEXT.swapchainCount )
16946 Вызывает VULKAN_HPP_HASH_COMBINE( seed, presentTimingsInfoEXT.pTimingInfos )
16947 Возвращает seed
```

<a id="sym-1950634"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 16954 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PresentWait2InfoKHR const & presentWait2InfoKHR) const
```

AST · строки 16954–16962

```
16956 Объявляет — std::size_t seed = 0;
16957 Вызывает VULKAN_HPP_HASH_COMBINE( seed, presentWait2InfoKHR.sType )
16958 Вызывает VULKAN_HPP_HASH_COMBINE( seed, presentWait2InfoKHR.pNext )
16959 Вызывает VULKAN_HPP_HASH_COMBINE( seed, presentWait2InfoKHR.presentId )
16960 Вызывает VULKAN_HPP_HASH_COMBINE( seed, presentWait2InfoKHR.timeout )
16961 Возвращает seed
```

<a id="sym-1950635"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 16968 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PrivateDataSlotCreateInfo const & privateDataSlotCreateInfo) const
```

AST · строки 16968–16975

```
16970 Объявляет — std::size_t seed = 0;
16971 Вызывает VULKAN_HPP_HASH_COMBINE( seed, privateDataSlotCreateInfo.sType )
16972 Вызывает VULKAN_HPP_HASH_COMBINE( seed, privateDataSlotCreateInfo.pNext )
16973 Вызывает VULKAN_HPP_HASH_COMBINE( seed, privateDataSlotCreateInfo.flags )
16974 Возвращает seed
```

<a id="sym-1950636"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 16981 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::ProtectedSubmitInfo const & protectedSubmitInfo) const
```

AST · строки 16981–16988

```
16983 Объявляет — std::size_t seed = 0;
16984 Вызывает VULKAN_HPP_HASH_COMBINE( seed, protectedSubmitInfo.sType )
16985 Вызывает VULKAN_HPP_HASH_COMBINE( seed, protectedSubmitInfo.pNext )
16986 Вызывает VULKAN_HPP_HASH_COMBINE( seed, protectedSubmitInfo.protectedSubmit )
16987 Возвращает seed
```

<a id="sym-1950637"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 16994 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PushConstantBankInfoNV const & pushConstantBankInfoNV) const
```

AST · строки 16994–17001

```
16996 Объявляет — std::size_t seed = 0;
16997 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pushConstantBankInfoNV.sType )
16998 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pushConstantBankInfoNV.pNext )
16999 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pushConstantBankInfoNV.bank )
17000 Возвращает seed
```

<a id="sym-1950638"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 17007 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PushConstantsInfo const & pushConstantsInfo) const
```

AST · строки 17007–17018

```
17009 Объявляет — std::size_t seed = 0;
17010 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pushConstantsInfo.sType )
17011 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pushConstantsInfo.pNext )
17012 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pushConstantsInfo.layout )
17013 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pushConstantsInfo.stageFlags )
17014 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pushConstantsInfo.offset )
17015 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pushConstantsInfo.size )
17016 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pushConstantsInfo.pValues )
17017 Возвращает seed
```

<a id="sym-1950639"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 17024 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PushDataInfoEXT const & pushDataInfoEXT) const
```

AST · строки 17024–17032

```
17026 Объявляет — std::size_t seed = 0;
17027 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pushDataInfoEXT.sType )
17028 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pushDataInfoEXT.pNext )
17029 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pushDataInfoEXT.offset )
17030 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pushDataInfoEXT.data )
17031 Возвращает seed
```

<a id="sym-1950640"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 17038 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::WriteDescriptorSet const & writeDescriptorSet) const
```

AST · строки 17038–17052

```
17040 Объявляет — std::size_t seed = 0;
17041 Вызывает VULKAN_HPP_HASH_COMBINE( seed, writeDescriptorSet.sType )
17042 Вызывает VULKAN_HPP_HASH_COMBINE( seed, writeDescriptorSet.pNext )
17043 Вызывает VULKAN_HPP_HASH_COMBINE( seed, writeDescriptorSet.dstSet )
17044 Вызывает VULKAN_HPP_HASH_COMBINE( seed, writeDescriptorSet.dstBinding )
17045 Вызывает VULKAN_HPP_HASH_COMBINE( seed, writeDescriptorSet.dstArrayElement )
17046 Вызывает VULKAN_HPP_HASH_COMBINE( seed, writeDescriptorSet.descriptorCount )
17047 Вызывает VULKAN_HPP_HASH_COMBINE( seed, writeDescriptorSet.descriptorType )
17048 Вызывает VULKAN_HPP_HASH_COMBINE( seed, writeDescriptorSet.pImageInfo )
17049 Вызывает VULKAN_HPP_HASH_COMBINE( seed, writeDescriptorSet.pBufferInfo )
17050 Вызывает VULKAN_HPP_HASH_COMBINE( seed, writeDescriptorSet.pTexelBufferView )
17051 Возвращает seed
```

<a id="sym-1950641"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 17058 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PushDescriptorSetInfo const & pushDescriptorSetInfo) const
```

AST · строки 17058–17069

```
17060 Объявляет — std::size_t seed = 0;
17061 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pushDescriptorSetInfo.sType )
17062 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pushDescriptorSetInfo.pNext )
17063 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pushDescriptorSetInfo.stageFlags )
17064 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pushDescriptorSetInfo.layout )
17065 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pushDescriptorSetInfo.set )
17066 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pushDescriptorSetInfo.descriptorWriteCount )
17067 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pushDescriptorSetInfo.pDescriptorWrites )
17068 Возвращает seed
```

<a id="sym-1950642"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 17075 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::PushDescriptorSetWithTemplateInfo const & pushDescriptorSetWithTemplateInfo) const
```

AST · строки 17075–17085

```
17077 Объявляет — std::size_t seed = 0;
17078 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pushDescriptorSetWithTemplateInfo.sType )
17079 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pushDescriptorSetWithTemplateInfo.pNext )
17080 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pushDescriptorSetWithTemplateInfo.descriptorUpdateTemplate )
17081 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pushDescriptorSetWithTemplateInfo.layout )
17082 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pushDescriptorSetWithTemplateInfo.set )
17083 Вызывает VULKAN_HPP_HASH_COMBINE( seed, pushDescriptorSetWithTemplateInfo.pData )
17084 Возвращает seed
```

<a id="sym-1950643"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 17091 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::QueryLowLatencySupportNV const & queryLowLatencySupportNV) const
```

AST · строки 17091–17098

```
17093 Объявляет — std::size_t seed = 0;
17094 Вызывает VULKAN_HPP_HASH_COMBINE( seed, queryLowLatencySupportNV.sType )
17095 Вызывает VULKAN_HPP_HASH_COMBINE( seed, queryLowLatencySupportNV.pNext )
17096 Вызывает VULKAN_HPP_HASH_COMBINE( seed, queryLowLatencySupportNV.pQueriedLowLatencyData )
17097 Возвращает seed
```

<a id="sym-1950644"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 17104 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::QueryPoolCreateInfo const & queryPoolCreateInfo) const
```

AST · строки 17104–17114

```
17106 Объявляет — std::size_t seed = 0;
17107 Вызывает VULKAN_HPP_HASH_COMBINE( seed, queryPoolCreateInfo.sType )
17108 Вызывает VULKAN_HPP_HASH_COMBINE( seed, queryPoolCreateInfo.pNext )
17109 Вызывает VULKAN_HPP_HASH_COMBINE( seed, queryPoolCreateInfo.flags )
17110 Вызывает VULKAN_HPP_HASH_COMBINE( seed, queryPoolCreateInfo.queryType )
17111 Вызывает VULKAN_HPP_HASH_COMBINE( seed, queryPoolCreateInfo.queryCount )
17112 Вызывает VULKAN_HPP_HASH_COMBINE( seed, queryPoolCreateInfo.pipelineStatistics )
17113 Возвращает seed
```

<a id="sym-1950645"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 17120 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::QueryPoolPerformanceCreateInfoKHR const & queryPoolPerformanceCreateInfoKHR) const
```

AST · строки 17120–17129

```
17122 Объявляет — std::size_t seed = 0;
17123 Вызывает VULKAN_HPP_HASH_COMBINE( seed, queryPoolPerformanceCreateInfoKHR.sType )
17124 Вызывает VULKAN_HPP_HASH_COMBINE( seed, queryPoolPerformanceCreateInfoKHR.pNext )
17125 Вызывает VULKAN_HPP_HASH_COMBINE( seed, queryPoolPerformanceCreateInfoKHR.queueFamilyIndex )
17126 Вызывает VULKAN_HPP_HASH_COMBINE( seed, queryPoolPerformanceCreateInfoKHR.counterIndexCount )
17127 Вызывает VULKAN_HPP_HASH_COMBINE( seed, queryPoolPerformanceCreateInfoKHR.pCounterIndices )
17128 Возвращает seed
```

<a id="sym-1950646"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 17136 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::QueryPoolPerformanceQueryCreateInfoINTEL const & queryPoolPerformanceQueryCreateInfoINTEL) const
```

AST · строки 17136–17143

```
17138 Объявляет — std::size_t seed = 0;
17139 Вызывает VULKAN_HPP_HASH_COMBINE( seed, queryPoolPerformanceQueryCreateInfoINTEL.sType )
17140 Вызывает VULKAN_HPP_HASH_COMBINE( seed, queryPoolPerformanceQueryCreateInfoINTEL.pNext )
17141 Вызывает VULKAN_HPP_HASH_COMBINE( seed, queryPoolPerformanceQueryCreateInfoINTEL.performanceCountersSampling )
17142 Возвращает seed
```

<a id="sym-1950647"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 17150 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::QueryPoolVideoEncodeFeedbackCreateInfoKHR const & queryPoolVideoEncodeFeedbackCreateInfoKHR) const
```

AST · строки 17150–17157

```
17152 Объявляет — std::size_t seed = 0;
17153 Вызывает VULKAN_HPP_HASH_COMBINE( seed, queryPoolVideoEncodeFeedbackCreateInfoKHR.sType )
17154 Вызывает VULKAN_HPP_HASH_COMBINE( seed, queryPoolVideoEncodeFeedbackCreateInfoKHR.pNext )
17155 Вызывает VULKAN_HPP_HASH_COMBINE( seed, queryPoolVideoEncodeFeedbackCreateInfoKHR.encodeFeedbackFlags )
17156 Возвращает seed
```

<a id="sym-1950648"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 17163 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::QueueFamilyCheckpointProperties2NV const & queueFamilyCheckpointProperties2NV) const
```

AST · строки 17163–17170

```
17165 Объявляет — std::size_t seed = 0;
17166 Вызывает VULKAN_HPP_HASH_COMBINE( seed, queueFamilyCheckpointProperties2NV.sType )
17167 Вызывает VULKAN_HPP_HASH_COMBINE( seed, queueFamilyCheckpointProperties2NV.pNext )
17168 Вызывает VULKAN_HPP_HASH_COMBINE( seed, queueFamilyCheckpointProperties2NV.checkpointExecutionStageMask )
17169 Возвращает seed
```

<a id="sym-1950649"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 17176 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::QueueFamilyCheckpointPropertiesNV const & queueFamilyCheckpointPropertiesNV) const
```

AST · строки 17176–17183

```
17178 Объявляет — std::size_t seed = 0;
17179 Вызывает VULKAN_HPP_HASH_COMBINE( seed, queueFamilyCheckpointPropertiesNV.sType )
17180 Вызывает VULKAN_HPP_HASH_COMBINE( seed, queueFamilyCheckpointPropertiesNV.pNext )
17181 Вызывает VULKAN_HPP_HASH_COMBINE( seed, queueFamilyCheckpointPropertiesNV.checkpointExecutionStageMask )
17182 Возвращает seed
```

<a id="sym-1950650"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 17189 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::QueueFamilyDataGraphProcessingEnginePropertiesARM const & queueFamilyDataGraphProcessingEnginePropertiesARM) const
```

AST · строки 17189–17198

```
17192 Объявляет — std::size_t seed = 0;
17193 Вызывает VULKAN_HPP_HASH_COMBINE( seed, queueFamilyDataGraphProcessingEnginePropertiesARM.sType )
17194 Вызывает VULKAN_HPP_HASH_COMBINE( seed, queueFamilyDataGraphProcessingEnginePropertiesARM.pNext )
17195 Вызывает VULKAN_HPP_HASH_COMBINE( seed, queueFamilyDataGraphProcessingEnginePropertiesARM.foreignSemaphoreHandleTypes )
17196 Вызывает VULKAN_HPP_HASH_COMBINE( seed, queueFamilyDataGraphProcessingEnginePropertiesARM.foreignMemoryHandleTypes )
17197 Возвращает seed
```

<a id="sym-1950651"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 17204 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::QueueFamilyDataGraphPropertiesARM const & queueFamilyDataGraphPropertiesARM) const
```

AST · строки 17204–17212

```
17206 Объявляет — std::size_t seed = 0;
17207 Вызывает VULKAN_HPP_HASH_COMBINE( seed, queueFamilyDataGraphPropertiesARM.sType )
17208 Вызывает VULKAN_HPP_HASH_COMBINE( seed, queueFamilyDataGraphPropertiesARM.pNext )
17209 Вызывает VULKAN_HPP_HASH_COMBINE( seed, queueFamilyDataGraphPropertiesARM.engine )
17210 Вызывает VULKAN_HPP_HASH_COMBINE( seed, queueFamilyDataGraphPropertiesARM.operation )
17211 Возвращает seed
```

<a id="sym-1950652"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 17218 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::QueueFamilyGlobalPriorityProperties const & queueFamilyGlobalPriorityProperties) const
```

AST · строки 17218–17229

```
17220 Объявляет — std::size_t seed = 0;
17221 Вызывает VULKAN_HPP_HASH_COMBINE( seed, queueFamilyGlobalPriorityProperties.sType )
17222 Вызывает VULKAN_HPP_HASH_COMBINE( seed, queueFamilyGlobalPriorityProperties.pNext )
17223 Вызывает VULKAN_HPP_HASH_COMBINE( seed, queueFamilyGlobalPriorityProperties.priorityCount )
17224 Цикл — for ( size_t i = 0; i < VK_MAX_GLOBAL_PRIORITY_SIZE; ++i )
17226   Вызывает VULKAN_HPP_HASH_COMBINE( seed, queueFamilyGlobalPriorityProperties.priorities[i] )
17228 Возвращает seed
```

<a id="sym-1950653"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 17236 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::QueueFamilyOwnershipTransferPropertiesKHR const & queueFamilyOwnershipTransferPropertiesKHR) const
```

AST · строки 17236–17243

```
17238 Объявляет — std::size_t seed = 0;
17239 Вызывает VULKAN_HPP_HASH_COMBINE( seed, queueFamilyOwnershipTransferPropertiesKHR.sType )
17240 Вызывает VULKAN_HPP_HASH_COMBINE( seed, queueFamilyOwnershipTransferPropertiesKHR.pNext )
17241 Вызывает VULKAN_HPP_HASH_COMBINE( seed, queueFamilyOwnershipTransferPropertiesKHR.optimalImageTransferToQueueFamilies )
17242 Возвращает seed
```

<a id="sym-1950654"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 17249 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::QueueFamilyProperties const & queueFamilyProperties) const
```

AST · строки 17249–17257

```
17251 Объявляет — std::size_t seed = 0;
17252 Вызывает VULKAN_HPP_HASH_COMBINE( seed, queueFamilyProperties.queueFlags )
17253 Вызывает VULKAN_HPP_HASH_COMBINE( seed, queueFamilyProperties.queueCount )
17254 Вызывает VULKAN_HPP_HASH_COMBINE( seed, queueFamilyProperties.timestampValidBits )
17255 Вызывает VULKAN_HPP_HASH_COMBINE( seed, queueFamilyProperties.minImageTransferGranularity )
17256 Возвращает seed
```

<a id="sym-1950655"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 17263 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::QueueFamilyProperties2 const & queueFamilyProperties2) const
```

AST · строки 17263–17270

```
17265 Объявляет — std::size_t seed = 0;
17266 Вызывает VULKAN_HPP_HASH_COMBINE( seed, queueFamilyProperties2.sType )
17267 Вызывает VULKAN_HPP_HASH_COMBINE( seed, queueFamilyProperties2.pNext )
17268 Вызывает VULKAN_HPP_HASH_COMBINE( seed, queueFamilyProperties2.queueFamilyProperties )
17269 Возвращает seed
```

<a id="sym-1950656"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 17277 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::QueueFamilyQueryResultStatusPropertiesKHR const & queueFamilyQueryResultStatusPropertiesKHR) const
```

AST · строки 17277–17284

```
17279 Объявляет — std::size_t seed = 0;
17280 Вызывает VULKAN_HPP_HASH_COMBINE( seed, queueFamilyQueryResultStatusPropertiesKHR.sType )
17281 Вызывает VULKAN_HPP_HASH_COMBINE( seed, queueFamilyQueryResultStatusPropertiesKHR.pNext )
17282 Вызывает VULKAN_HPP_HASH_COMBINE( seed, queueFamilyQueryResultStatusPropertiesKHR.queryResultStatusSupport )
17283 Возвращает seed
```

<a id="sym-1950657"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 17290 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::QueueFamilyVideoPropertiesKHR const & queueFamilyVideoPropertiesKHR) const
```

AST · строки 17290–17297

```
17292 Объявляет — std::size_t seed = 0;
17293 Вызывает VULKAN_HPP_HASH_COMBINE( seed, queueFamilyVideoPropertiesKHR.sType )
17294 Вызывает VULKAN_HPP_HASH_COMBINE( seed, queueFamilyVideoPropertiesKHR.pNext )
17295 Вызывает VULKAN_HPP_HASH_COMBINE( seed, queueFamilyVideoPropertiesKHR.videoCodecOperations )
17296 Возвращает seed
```

<a id="sym-1950658"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 17303 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::RayTracingPipelineClusterAccelerationStructureCreateInfoNV const & rayTracingPipelineClusterAccelerationStructureCreateInfoNV) const
```

AST · строки 17303–17311

```
17306 Объявляет — std::size_t seed = 0;
17307 Вызывает VULKAN_HPP_HASH_COMBINE( seed, rayTracingPipelineClusterAccelerationStructureCreateInfoNV.sType )
17308 Вызывает VULKAN_HPP_HASH_COMBINE( seed, rayTracingPipelineClusterAccelerationStructureCreateInfoNV.pNext )
17309 Вызывает VULKAN_HPP_HASH_COMBINE( seed, rayTracingPipelineClusterAccelerationStructureCreateInfoNV.allowClusterAccelerationStructure )
17310 Возвращает seed
```

<a id="sym-1950659"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 17317 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::RayTracingShaderGroupCreateInfoKHR const & rayTracingShaderGroupCreateInfoKHR) const
```

AST · строки 17317–17329

```
17319 Объявляет — std::size_t seed = 0;
17320 Вызывает VULKAN_HPP_HASH_COMBINE( seed, rayTracingShaderGroupCreateInfoKHR.sType )
17321 Вызывает VULKAN_HPP_HASH_COMBINE( seed, rayTracingShaderGroupCreateInfoKHR.pNext )
17322 Вызывает VULKAN_HPP_HASH_COMBINE( seed, rayTracingShaderGroupCreateInfoKHR.type )
17323 Вызывает VULKAN_HPP_HASH_COMBINE( seed, rayTracingShaderGroupCreateInfoKHR.generalShader )
17324 Вызывает VULKAN_HPP_HASH_COMBINE( seed, rayTracingShaderGroupCreateInfoKHR.closestHitShader )
17325 Вызывает VULKAN_HPP_HASH_COMBINE( seed, rayTracingShaderGroupCreateInfoKHR.anyHitShader )
17326 Вызывает VULKAN_HPP_HASH_COMBINE( seed, rayTracingShaderGroupCreateInfoKHR.intersectionShader )
17327 Вызывает VULKAN_HPP_HASH_COMBINE( seed, rayTracingShaderGroupCreateInfoKHR.pShaderGroupCaptureReplayHandle )
17328 Возвращает seed
```

<a id="sym-1950660"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 17336 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::RayTracingPipelineInterfaceCreateInfoKHR const & rayTracingPipelineInterfaceCreateInfoKHR) const
```

AST · строки 17336–17344

```
17338 Объявляет — std::size_t seed = 0;
17339 Вызывает VULKAN_HPP_HASH_COMBINE( seed, rayTracingPipelineInterfaceCreateInfoKHR.sType )
17340 Вызывает VULKAN_HPP_HASH_COMBINE( seed, rayTracingPipelineInterfaceCreateInfoKHR.pNext )
17341 Вызывает VULKAN_HPP_HASH_COMBINE( seed, rayTracingPipelineInterfaceCreateInfoKHR.maxPipelineRayPayloadSize )
17342 Вызывает VULKAN_HPP_HASH_COMBINE( seed, rayTracingPipelineInterfaceCreateInfoKHR.maxPipelineRayHitAttributeSize )
17343 Возвращает seed
```

<a id="sym-1950661"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 17350 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoKHR const & rayTracingPipelineCreateInfoKHR) const
```

AST · строки 17350–17368

```
17352 Объявляет — std::size_t seed = 0;
17353 Вызывает VULKAN_HPP_HASH_COMBINE( seed, rayTracingPipelineCreateInfoKHR.sType )
17354 Вызывает VULKAN_HPP_HASH_COMBINE( seed, rayTracingPipelineCreateInfoKHR.pNext )
17355 Вызывает VULKAN_HPP_HASH_COMBINE( seed, rayTracingPipelineCreateInfoKHR.flags )
17356 Вызывает VULKAN_HPP_HASH_COMBINE( seed, rayTracingPipelineCreateInfoKHR.stageCount )
17357 Вызывает VULKAN_HPP_HASH_COMBINE( seed, rayTracingPipelineCreateInfoKHR.pStages )
17358 Вызывает VULKAN_HPP_HASH_COMBINE( seed, rayTracingPipelineCreateInfoKHR.groupCount )
17359 Вызывает VULKAN_HPP_HASH_COMBINE( seed, rayTracingPipelineCreateInfoKHR.pGroups )
17360 Вызывает VULKAN_HPP_HASH_COMBINE( seed, rayTracingPipelineCreateInfoKHR.maxPipelineRayRecursionDepth )
17361 Вызывает VULKAN_HPP_HASH_COMBINE( seed, rayTracingPipelineCreateInfoKHR.pLibraryInfo )
17362 Вызывает VULKAN_HPP_HASH_COMBINE( seed, rayTracingPipelineCreateInfoKHR.pLibraryInterface )
17363 Вызывает VULKAN_HPP_HASH_COMBINE( seed, rayTracingPipelineCreateInfoKHR.pDynamicState )
17364 Вызывает VULKAN_HPP_HASH_COMBINE( seed, rayTracingPipelineCreateInfoKHR.layout )
17365 Вызывает VULKAN_HPP_HASH_COMBINE( seed, rayTracingPipelineCreateInfoKHR.basePipelineHandle )
17366 Вызывает VULKAN_HPP_HASH_COMBINE( seed, rayTracingPipelineCreateInfoKHR.basePipelineIndex )
17367 Возвращает seed
```

<a id="sym-1950662"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 17374 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::RayTracingShaderGroupCreateInfoNV const & rayTracingShaderGroupCreateInfoNV) const
```

AST · строки 17374–17385

```
17376 Объявляет — std::size_t seed = 0;
17377 Вызывает VULKAN_HPP_HASH_COMBINE( seed, rayTracingShaderGroupCreateInfoNV.sType )
17378 Вызывает VULKAN_HPP_HASH_COMBINE( seed, rayTracingShaderGroupCreateInfoNV.pNext )
17379 Вызывает VULKAN_HPP_HASH_COMBINE( seed, rayTracingShaderGroupCreateInfoNV.type )
17380 Вызывает VULKAN_HPP_HASH_COMBINE( seed, rayTracingShaderGroupCreateInfoNV.generalShader )
17381 Вызывает VULKAN_HPP_HASH_COMBINE( seed, rayTracingShaderGroupCreateInfoNV.closestHitShader )
17382 Вызывает VULKAN_HPP_HASH_COMBINE( seed, rayTracingShaderGroupCreateInfoNV.anyHitShader )
17383 Вызывает VULKAN_HPP_HASH_COMBINE( seed, rayTracingShaderGroupCreateInfoNV.intersectionShader )
17384 Возвращает seed
```

<a id="sym-1950663"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 17391 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::RayTracingPipelineCreateInfoNV const & rayTracingPipelineCreateInfoNV) const
```

AST · строки 17391–17406

```
17393 Объявляет — std::size_t seed = 0;
17394 Вызывает VULKAN_HPP_HASH_COMBINE( seed, rayTracingPipelineCreateInfoNV.sType )
17395 Вызывает VULKAN_HPP_HASH_COMBINE( seed, rayTracingPipelineCreateInfoNV.pNext )
17396 Вызывает VULKAN_HPP_HASH_COMBINE( seed, rayTracingPipelineCreateInfoNV.flags )
17397 Вызывает VULKAN_HPP_HASH_COMBINE( seed, rayTracingPipelineCreateInfoNV.stageCount )
17398 Вызывает VULKAN_HPP_HASH_COMBINE( seed, rayTracingPipelineCreateInfoNV.pStages )
17399 Вызывает VULKAN_HPP_HASH_COMBINE( seed, rayTracingPipelineCreateInfoNV.groupCount )
17400 Вызывает VULKAN_HPP_HASH_COMBINE( seed, rayTracingPipelineCreateInfoNV.pGroups )
17401 Вызывает VULKAN_HPP_HASH_COMBINE( seed, rayTracingPipelineCreateInfoNV.maxRecursionDepth )
17402 Вызывает VULKAN_HPP_HASH_COMBINE( seed, rayTracingPipelineCreateInfoNV.layout )
17403 Вызывает VULKAN_HPP_HASH_COMBINE( seed, rayTracingPipelineCreateInfoNV.basePipelineHandle )
17404 Вызывает VULKAN_HPP_HASH_COMBINE( seed, rayTracingPipelineCreateInfoNV.basePipelineIndex )
17405 Возвращает seed
```

<a id="sym-1950664"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 17412 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::RefreshCycleDurationGOOGLE const & refreshCycleDurationGOOGLE) const
```

AST · строки 17412–17417

```
17414 Объявляет — std::size_t seed = 0;
17415 Вызывает VULKAN_HPP_HASH_COMBINE( seed, refreshCycleDurationGOOGLE.refreshDuration )
17416 Возвращает seed
```

<a id="sym-1950665"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 17423 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::ReleaseCapturedPipelineDataInfoKHR const & releaseCapturedPipelineDataInfoKHR) const
```

AST · строки 17423–17430

```
17425 Объявляет — std::size_t seed = 0;
17426 Вызывает VULKAN_HPP_HASH_COMBINE( seed, releaseCapturedPipelineDataInfoKHR.sType )
17427 Вызывает VULKAN_HPP_HASH_COMBINE( seed, releaseCapturedPipelineDataInfoKHR.pNext )
17428 Вызывает VULKAN_HPP_HASH_COMBINE( seed, releaseCapturedPipelineDataInfoKHR.pipeline )
17429 Возвращает seed
```

<a id="sym-1950666"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 17436 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::ReleaseSwapchainImagesInfoKHR const & releaseSwapchainImagesInfoKHR) const
```

AST · строки 17436–17445

```
17438 Объявляет — std::size_t seed = 0;
17439 Вызывает VULKAN_HPP_HASH_COMBINE( seed, releaseSwapchainImagesInfoKHR.sType )
17440 Вызывает VULKAN_HPP_HASH_COMBINE( seed, releaseSwapchainImagesInfoKHR.pNext )
17441 Вызывает VULKAN_HPP_HASH_COMBINE( seed, releaseSwapchainImagesInfoKHR.swapchain )
17442 Вызывает VULKAN_HPP_HASH_COMBINE( seed, releaseSwapchainImagesInfoKHR.imageIndexCount )
17443 Вызывает VULKAN_HPP_HASH_COMBINE( seed, releaseSwapchainImagesInfoKHR.pImageIndices )
17444 Возвращает seed
```

<a id="sym-1950667"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 17451 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::RenderPassAttachmentBeginInfo const & renderPassAttachmentBeginInfo) const
```

AST · строки 17451–17459

```
17453 Объявляет — std::size_t seed = 0;
17454 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderPassAttachmentBeginInfo.sType )
17455 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderPassAttachmentBeginInfo.pNext )
17456 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderPassAttachmentBeginInfo.attachmentCount )
17457 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderPassAttachmentBeginInfo.pAttachments )
17458 Возвращает seed
```

<a id="sym-1950668"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 17465 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::RenderPassBeginInfo const & renderPassBeginInfo) const
```

AST · строки 17465–17476

```
17467 Объявляет — std::size_t seed = 0;
17468 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderPassBeginInfo.sType )
17469 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderPassBeginInfo.pNext )
17470 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderPassBeginInfo.renderPass )
17471 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderPassBeginInfo.framebuffer )
17472 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderPassBeginInfo.renderArea )
17473 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderPassBeginInfo.clearValueCount )
17474 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderPassBeginInfo.pClearValues )
17475 Возвращает seed
```

<a id="sym-1950669"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 17482 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::SubpassDescription const & subpassDescription) const
```

AST · строки 17482–17496

```
17484 Объявляет — std::size_t seed = 0;
17485 Вызывает VULKAN_HPP_HASH_COMBINE( seed, subpassDescription.flags )
17486 Вызывает VULKAN_HPP_HASH_COMBINE( seed, subpassDescription.pipelineBindPoint )
17487 Вызывает VULKAN_HPP_HASH_COMBINE( seed, subpassDescription.inputAttachmentCount )
17488 Вызывает VULKAN_HPP_HASH_COMBINE( seed, subpassDescription.pInputAttachments )
17489 Вызывает VULKAN_HPP_HASH_COMBINE( seed, subpassDescription.colorAttachmentCount )
17490 Вызывает VULKAN_HPP_HASH_COMBINE( seed, subpassDescription.pColorAttachments )
17491 Вызывает VULKAN_HPP_HASH_COMBINE( seed, subpassDescription.pResolveAttachments )
17492 Вызывает VULKAN_HPP_HASH_COMBINE( seed, subpassDescription.pDepthStencilAttachment )
17493 Вызывает VULKAN_HPP_HASH_COMBINE( seed, subpassDescription.preserveAttachmentCount )
17494 Вызывает VULKAN_HPP_HASH_COMBINE( seed, subpassDescription.pPreserveAttachments )
17495 Возвращает seed
```

<a id="sym-1950670"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 17502 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::SubpassDependency const & subpassDependency) const
```

AST · строки 17502–17513

```
17504 Объявляет — std::size_t seed = 0;
17505 Вызывает VULKAN_HPP_HASH_COMBINE( seed, subpassDependency.srcSubpass )
17506 Вызывает VULKAN_HPP_HASH_COMBINE( seed, subpassDependency.dstSubpass )
17507 Вызывает VULKAN_HPP_HASH_COMBINE( seed, subpassDependency.srcStageMask )
17508 Вызывает VULKAN_HPP_HASH_COMBINE( seed, subpassDependency.dstStageMask )
17509 Вызывает VULKAN_HPP_HASH_COMBINE( seed, subpassDependency.srcAccessMask )
17510 Вызывает VULKAN_HPP_HASH_COMBINE( seed, subpassDependency.dstAccessMask )
17511 Вызывает VULKAN_HPP_HASH_COMBINE( seed, subpassDependency.dependencyFlags )
17512 Возвращает seed
```

<a id="sym-1950671"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 17519 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::RenderPassCreateInfo const & renderPassCreateInfo) const
```

AST · строки 17519–17532

```
17521 Объявляет — std::size_t seed = 0;
17522 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderPassCreateInfo.sType )
17523 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderPassCreateInfo.pNext )
17524 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderPassCreateInfo.flags )
17525 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderPassCreateInfo.attachmentCount )
17526 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderPassCreateInfo.pAttachments )
17527 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderPassCreateInfo.subpassCount )
17528 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderPassCreateInfo.pSubpasses )
17529 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderPassCreateInfo.dependencyCount )
17530 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderPassCreateInfo.pDependencies )
17531 Возвращает seed
```

<a id="sym-1950672"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 17538 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::SubpassDescription2 const & subpassDescription2) const
```

AST · строки 17538–17555

```
17540 Объявляет — std::size_t seed = 0;
17541 Вызывает VULKAN_HPP_HASH_COMBINE( seed, subpassDescription2.sType )
17542 Вызывает VULKAN_HPP_HASH_COMBINE( seed, subpassDescription2.pNext )
17543 Вызывает VULKAN_HPP_HASH_COMBINE( seed, subpassDescription2.flags )
17544 Вызывает VULKAN_HPP_HASH_COMBINE( seed, subpassDescription2.pipelineBindPoint )
17545 Вызывает VULKAN_HPP_HASH_COMBINE( seed, subpassDescription2.viewMask )
17546 Вызывает VULKAN_HPP_HASH_COMBINE( seed, subpassDescription2.inputAttachmentCount )
17547 Вызывает VULKAN_HPP_HASH_COMBINE( seed, subpassDescription2.pInputAttachments )
17548 Вызывает VULKAN_HPP_HASH_COMBINE( seed, subpassDescription2.colorAttachmentCount )
17549 Вызывает VULKAN_HPP_HASH_COMBINE( seed, subpassDescription2.pColorAttachments )
17550 Вызывает VULKAN_HPP_HASH_COMBINE( seed, subpassDescription2.pResolveAttachments )
17551 Вызывает VULKAN_HPP_HASH_COMBINE( seed, subpassDescription2.pDepthStencilAttachment )
17552 Вызывает VULKAN_HPP_HASH_COMBINE( seed, subpassDescription2.preserveAttachmentCount )
17553 Вызывает VULKAN_HPP_HASH_COMBINE( seed, subpassDescription2.pPreserveAttachments )
17554 Возвращает seed
```

<a id="sym-1950673"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 17561 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::SubpassDependency2 const & subpassDependency2) const
```

AST · строки 17561–17575

```
17563 Объявляет — std::size_t seed = 0;
17564 Вызывает VULKAN_HPP_HASH_COMBINE( seed, subpassDependency2.sType )
17565 Вызывает VULKAN_HPP_HASH_COMBINE( seed, subpassDependency2.pNext )
17566 Вызывает VULKAN_HPP_HASH_COMBINE( seed, subpassDependency2.srcSubpass )
17567 Вызывает VULKAN_HPP_HASH_COMBINE( seed, subpassDependency2.dstSubpass )
17568 Вызывает VULKAN_HPP_HASH_COMBINE( seed, subpassDependency2.srcStageMask )
17569 Вызывает VULKAN_HPP_HASH_COMBINE( seed, subpassDependency2.dstStageMask )
17570 Вызывает VULKAN_HPP_HASH_COMBINE( seed, subpassDependency2.srcAccessMask )
17571 Вызывает VULKAN_HPP_HASH_COMBINE( seed, subpassDependency2.dstAccessMask )
17572 Вызывает VULKAN_HPP_HASH_COMBINE( seed, subpassDependency2.dependencyFlags )
17573 Вызывает VULKAN_HPP_HASH_COMBINE( seed, subpassDependency2.viewOffset )
17574 Возвращает seed
```

<a id="sym-1950674"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 17581 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::RenderPassCreateInfo2 const & renderPassCreateInfo2) const
```

AST · строки 17581–17596

```
17583 Объявляет — std::size_t seed = 0;
17584 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderPassCreateInfo2.sType )
17585 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderPassCreateInfo2.pNext )
17586 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderPassCreateInfo2.flags )
17587 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderPassCreateInfo2.attachmentCount )
17588 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderPassCreateInfo2.pAttachments )
17589 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderPassCreateInfo2.subpassCount )
17590 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderPassCreateInfo2.pSubpasses )
17591 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderPassCreateInfo2.dependencyCount )
17592 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderPassCreateInfo2.pDependencies )
17593 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderPassCreateInfo2.correlatedViewMaskCount )
17594 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderPassCreateInfo2.pCorrelatedViewMasks )
17595 Возвращает seed
```

<a id="sym-1950675"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 17602 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::RenderPassCreationControlEXT const & renderPassCreationControlEXT) const
```

AST · строки 17602–17609

```
17604 Объявляет — std::size_t seed = 0;
17605 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderPassCreationControlEXT.sType )
17606 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderPassCreationControlEXT.pNext )
17607 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderPassCreationControlEXT.disallowMerging )
17608 Возвращает seed
```

<a id="sym-1950676"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 17615 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::RenderPassCreationFeedbackInfoEXT const & renderPassCreationFeedbackInfoEXT) const
```

AST · строки 17615–17620

```
17617 Объявляет — std::size_t seed = 0;
17618 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderPassCreationFeedbackInfoEXT.postMergeSubpassCount )
17619 Возвращает seed
```

<a id="sym-1950677"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 17627 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::RenderPassCreationFeedbackCreateInfoEXT const & renderPassCreationFeedbackCreateInfoEXT) const
```

AST · строки 17627–17634

```
17629 Объявляет — std::size_t seed = 0;
17630 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderPassCreationFeedbackCreateInfoEXT.sType )
17631 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderPassCreationFeedbackCreateInfoEXT.pNext )
17632 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderPassCreationFeedbackCreateInfoEXT.pRenderPassFeedback )
17633 Возвращает seed
```

<a id="sym-1950678"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 17641 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::RenderPassFragmentDensityMapCreateInfoEXT const & renderPassFragmentDensityMapCreateInfoEXT) const
```

AST · строки 17641–17648

```
17643 Объявляет — std::size_t seed = 0;
17644 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderPassFragmentDensityMapCreateInfoEXT.sType )
17645 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderPassFragmentDensityMapCreateInfoEXT.pNext )
17646 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderPassFragmentDensityMapCreateInfoEXT.fragmentDensityMapAttachment )
17647 Возвращает seed
```

<a id="sym-1950679"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 17654 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::RenderPassFragmentDensityMapOffsetEndInfoEXT const & renderPassFragmentDensityMapOffsetEndInfoEXT) const
```

AST · строки 17654–17663

```
17657 Объявляет — std::size_t seed = 0;
17658 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderPassFragmentDensityMapOffsetEndInfoEXT.sType )
17659 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderPassFragmentDensityMapOffsetEndInfoEXT.pNext )
17660 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderPassFragmentDensityMapOffsetEndInfoEXT.fragmentDensityOffsetCount )
17661 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderPassFragmentDensityMapOffsetEndInfoEXT.pFragmentDensityOffsets )
17662 Возвращает seed
```

<a id="sym-1950680"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 17670 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::RenderPassInputAttachmentAspectCreateInfo const & renderPassInputAttachmentAspectCreateInfo) const
```

AST · строки 17670–17678

```
17672 Объявляет — std::size_t seed = 0;
17673 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderPassInputAttachmentAspectCreateInfo.sType )
17674 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderPassInputAttachmentAspectCreateInfo.pNext )
17675 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderPassInputAttachmentAspectCreateInfo.aspectReferenceCount )
17676 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderPassInputAttachmentAspectCreateInfo.pAspectReferences )
17677 Возвращает seed
```

<a id="sym-1950681"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 17684 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::RenderPassMultiviewCreateInfo const & renderPassMultiviewCreateInfo) const
```

AST · строки 17684–17696

```
17686 Объявляет — std::size_t seed = 0;
17687 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderPassMultiviewCreateInfo.sType )
17688 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderPassMultiviewCreateInfo.pNext )
17689 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderPassMultiviewCreateInfo.subpassCount )
17690 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderPassMultiviewCreateInfo.pViewMasks )
17691 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderPassMultiviewCreateInfo.dependencyCount )
17692 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderPassMultiviewCreateInfo.pViewOffsets )
17693 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderPassMultiviewCreateInfo.correlationMaskCount )
17694 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderPassMultiviewCreateInfo.pCorrelationMasks )
17695 Возвращает seed
```

<a id="sym-1950682"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 17702 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::RenderPassPerformanceCountersByRegionBeginInfoARM const & renderPassPerformanceCountersByRegionBeginInfoARM) const
```

AST · строки 17702–17714

```
17705 Объявляет — std::size_t seed = 0;
17706 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderPassPerformanceCountersByRegionBeginInfoARM.sType )
17707 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderPassPerformanceCountersByRegionBeginInfoARM.pNext )
17708 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderPassPerformanceCountersByRegionBeginInfoARM.counterAddressCount )
17709 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderPassPerformanceCountersByRegionBeginInfoARM.pCounterAddresses )
17710 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderPassPerformanceCountersByRegionBeginInfoARM.serializeRegions )
17711 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderPassPerformanceCountersByRegionBeginInfoARM.counterIndexCount )
17712 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderPassPerformanceCountersByRegionBeginInfoARM.pCounterIndices )
17713 Возвращает seed
```

<a id="sym-1950683"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 17720 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::SubpassSampleLocationsEXT const & subpassSampleLocationsEXT) const
```

AST · строки 17720–17726

```
17722 Объявляет — std::size_t seed = 0;
17723 Вызывает VULKAN_HPP_HASH_COMBINE( seed, subpassSampleLocationsEXT.subpassIndex )
17724 Вызывает VULKAN_HPP_HASH_COMBINE( seed, subpassSampleLocationsEXT.sampleLocationsInfo )
17725 Возвращает seed
```

<a id="sym-1950684"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 17733 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::RenderPassSampleLocationsBeginInfoEXT const & renderPassSampleLocationsBeginInfoEXT) const
```

AST · строки 17733–17743

```
17735 Объявляет — std::size_t seed = 0;
17736 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderPassSampleLocationsBeginInfoEXT.sType )
17737 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderPassSampleLocationsBeginInfoEXT.pNext )
17738 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderPassSampleLocationsBeginInfoEXT.attachmentInitialSampleLocationsCount )
17739 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderPassSampleLocationsBeginInfoEXT.pAttachmentInitialSampleLocations )
17740 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderPassSampleLocationsBeginInfoEXT.postSubpassSampleLocationsCount )
17741 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderPassSampleLocationsBeginInfoEXT.pPostSubpassSampleLocations )
17742 Возвращает seed
```

<a id="sym-1950685"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 17749 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::RenderPassStripeInfoARM const & renderPassStripeInfoARM) const
```

AST · строки 17749–17756

```
17751 Объявляет — std::size_t seed = 0;
17752 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderPassStripeInfoARM.sType )
17753 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderPassStripeInfoARM.pNext )
17754 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderPassStripeInfoARM.stripeArea )
17755 Возвращает seed
```

<a id="sym-1950686"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 17762 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::RenderPassStripeBeginInfoARM const & renderPassStripeBeginInfoARM) const
```

AST · строки 17762–17770

```
17764 Объявляет — std::size_t seed = 0;
17765 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderPassStripeBeginInfoARM.sType )
17766 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderPassStripeBeginInfoARM.pNext )
17767 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderPassStripeBeginInfoARM.stripeInfoCount )
17768 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderPassStripeBeginInfoARM.pStripeInfos )
17769 Возвращает seed
```

<a id="sym-1950687"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 17776 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::SemaphoreSubmitInfo const & semaphoreSubmitInfo) const
```

AST · строки 17776–17786

```
17778 Объявляет — std::size_t seed = 0;
17779 Вызывает VULKAN_HPP_HASH_COMBINE( seed, semaphoreSubmitInfo.sType )
17780 Вызывает VULKAN_HPP_HASH_COMBINE( seed, semaphoreSubmitInfo.pNext )
17781 Вызывает VULKAN_HPP_HASH_COMBINE( seed, semaphoreSubmitInfo.semaphore )
17782 Вызывает VULKAN_HPP_HASH_COMBINE( seed, semaphoreSubmitInfo.value )
17783 Вызывает VULKAN_HPP_HASH_COMBINE( seed, semaphoreSubmitInfo.stageMask )
17784 Вызывает VULKAN_HPP_HASH_COMBINE( seed, semaphoreSubmitInfo.deviceIndex )
17785 Возвращает seed
```

<a id="sym-1950688"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 17792 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::RenderPassStripeSubmitInfoARM const & renderPassStripeSubmitInfoARM) const
```

AST · строки 17792–17800

```
17794 Объявляет — std::size_t seed = 0;
17795 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderPassStripeSubmitInfoARM.sType )
17796 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderPassStripeSubmitInfoARM.pNext )
17797 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderPassStripeSubmitInfoARM.stripeSemaphoreInfoCount )
17798 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderPassStripeSubmitInfoARM.pStripeSemaphoreInfos )
17799 Возвращает seed
```

<a id="sym-1950689"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 17806 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::RenderPassSubpassFeedbackInfoEXT const & renderPassSubpassFeedbackInfoEXT) const
```

AST · строки 17806–17816

```
17808 Объявляет — std::size_t seed = 0;
17809 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderPassSubpassFeedbackInfoEXT.subpassMergeStatus )
17810 Цикл — for ( size_t i = 0; i < VK_MAX_DESCRIPTION_SIZE; ++i )
17812   Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderPassSubpassFeedbackInfoEXT.description[i] )
17814 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderPassSubpassFeedbackInfoEXT.postMergeIndex )
17815 Возвращает seed
```

<a id="sym-1950690"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 17823 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::RenderPassSubpassFeedbackCreateInfoEXT const & renderPassSubpassFeedbackCreateInfoEXT) const
```

AST · строки 17823–17830

```
17825 Объявляет — std::size_t seed = 0;
17826 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderPassSubpassFeedbackCreateInfoEXT.sType )
17827 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderPassSubpassFeedbackCreateInfoEXT.pNext )
17828 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderPassSubpassFeedbackCreateInfoEXT.pSubpassFeedback )
17829 Возвращает seed
```

<a id="sym-1950691"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 17836 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::RenderPassTileShadingCreateInfoQCOM const & renderPassTileShadingCreateInfoQCOM) const
```

AST · строки 17836–17844

```
17838 Объявляет — std::size_t seed = 0;
17839 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderPassTileShadingCreateInfoQCOM.sType )
17840 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderPassTileShadingCreateInfoQCOM.pNext )
17841 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderPassTileShadingCreateInfoQCOM.flags )
17842 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderPassTileShadingCreateInfoQCOM.tileApronSize )
17843 Возвращает seed
```

<a id="sym-1950692"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 17850 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::RenderPassTransformBeginInfoQCOM const & renderPassTransformBeginInfoQCOM) const
```

AST · строки 17850–17857

```
17852 Объявляет — std::size_t seed = 0;
17853 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderPassTransformBeginInfoQCOM.sType )
17854 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderPassTransformBeginInfoQCOM.pNext )
17855 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderPassTransformBeginInfoQCOM.transform )
17856 Возвращает seed
```

<a id="sym-1950693"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 17863 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::RenderingAreaInfo const & renderingAreaInfo) const
```

AST · строки 17863–17874

```
17865 Объявляет — std::size_t seed = 0;
17866 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderingAreaInfo.sType )
17867 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderingAreaInfo.pNext )
17868 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderingAreaInfo.viewMask )
17869 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderingAreaInfo.colorAttachmentCount )
17870 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderingAreaInfo.pColorAttachmentFormats )
17871 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderingAreaInfo.depthAttachmentFormat )
17872 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderingAreaInfo.stencilAttachmentFormat )
17873 Возвращает seed
```

<a id="sym-1950694"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 17880 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::RenderingAttachmentFlagsInfoKHR const & renderingAttachmentFlagsInfoKHR) const
```

AST · строки 17880–17887

```
17882 Объявляет — std::size_t seed = 0;
17883 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderingAttachmentFlagsInfoKHR.sType )
17884 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderingAttachmentFlagsInfoKHR.pNext )
17885 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderingAttachmentFlagsInfoKHR.flags )
17886 Возвращает seed
```

<a id="sym-1950695"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 17893 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::RenderingAttachmentLocationInfo const & renderingAttachmentLocationInfo) const
```

AST · строки 17893–17901

```
17895 Объявляет — std::size_t seed = 0;
17896 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderingAttachmentLocationInfo.sType )
17897 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderingAttachmentLocationInfo.pNext )
17898 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderingAttachmentLocationInfo.colorAttachmentCount )
17899 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderingAttachmentLocationInfo.pColorAttachmentLocations )
17900 Возвращает seed
```

<a id="sym-1950696"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 17907 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::RenderingEndInfoKHR const & renderingEndInfoKHR) const
```

AST · строки 17907–17913

```
17909 Объявляет — std::size_t seed = 0;
17910 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderingEndInfoKHR.sType )
17911 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderingEndInfoKHR.pNext )
17912 Возвращает seed
```

<a id="sym-1950697"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 17919 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::RenderingFragmentDensityMapAttachmentInfoEXT const & renderingFragmentDensityMapAttachmentInfoEXT) const
```

AST · строки 17919–17928

```
17922 Объявляет — std::size_t seed = 0;
17923 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderingFragmentDensityMapAttachmentInfoEXT.sType )
17924 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderingFragmentDensityMapAttachmentInfoEXT.pNext )
17925 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderingFragmentDensityMapAttachmentInfoEXT.imageView )
17926 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderingFragmentDensityMapAttachmentInfoEXT.imageLayout )
17927 Возвращает seed
```

<a id="sym-1950698"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 17934 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::RenderingFragmentShadingRateAttachmentInfoKHR const & renderingFragmentShadingRateAttachmentInfoKHR) const
```

AST · строки 17934–17944

```
17937 Объявляет — std::size_t seed = 0;
17938 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderingFragmentShadingRateAttachmentInfoKHR.sType )
17939 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderingFragmentShadingRateAttachmentInfoKHR.pNext )
17940 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderingFragmentShadingRateAttachmentInfoKHR.imageView )
17941 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderingFragmentShadingRateAttachmentInfoKHR.imageLayout )
17942 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderingFragmentShadingRateAttachmentInfoKHR.shadingRateAttachmentTexelSize )
17943 Возвращает seed
```

<a id="sym-1950699"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 17950 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::RenderingInfo const & renderingInfo) const
```

AST · строки 17950–17964

```
17952 Объявляет — std::size_t seed = 0;
17953 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderingInfo.sType )
17954 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderingInfo.pNext )
17955 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderingInfo.flags )
17956 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderingInfo.renderArea )
17957 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderingInfo.layerCount )
17958 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderingInfo.viewMask )
17959 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderingInfo.colorAttachmentCount )
17960 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderingInfo.pColorAttachments )
17961 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderingInfo.pDepthAttachment )
17962 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderingInfo.pStencilAttachment )
17963 Возвращает seed
```

<a id="sym-1950700"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 17970 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::RenderingInputAttachmentIndexInfo const & renderingInputAttachmentIndexInfo) const
```

AST · строки 17970–17980

```
17972 Объявляет — std::size_t seed = 0;
17973 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderingInputAttachmentIndexInfo.sType )
17974 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderingInputAttachmentIndexInfo.pNext )
17975 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderingInputAttachmentIndexInfo.colorAttachmentCount )
17976 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderingInputAttachmentIndexInfo.pColorAttachmentInputIndices )
17977 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderingInputAttachmentIndexInfo.pDepthInputAttachmentIndex )
17978 Вызывает VULKAN_HPP_HASH_COMBINE( seed, renderingInputAttachmentIndexInfo.pStencilInputAttachmentIndex )
17979 Возвращает seed
```

<a id="sym-1950701"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 17986 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::ResolveImageInfo2 const & resolveImageInfo2) const
```

AST · строки 17986–17998

```
17988 Объявляет — std::size_t seed = 0;
17989 Вызывает VULKAN_HPP_HASH_COMBINE( seed, resolveImageInfo2.sType )
17990 Вызывает VULKAN_HPP_HASH_COMBINE( seed, resolveImageInfo2.pNext )
17991 Вызывает VULKAN_HPP_HASH_COMBINE( seed, resolveImageInfo2.srcImage )
17992 Вызывает VULKAN_HPP_HASH_COMBINE( seed, resolveImageInfo2.srcImageLayout )
17993 Вызывает VULKAN_HPP_HASH_COMBINE( seed, resolveImageInfo2.dstImage )
17994 Вызывает VULKAN_HPP_HASH_COMBINE( seed, resolveImageInfo2.dstImageLayout )
17995 Вызывает VULKAN_HPP_HASH_COMBINE( seed, resolveImageInfo2.regionCount )
17996 Вызывает VULKAN_HPP_HASH_COMBINE( seed, resolveImageInfo2.pRegions )
17997 Возвращает seed
```

<a id="sym-1950702"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 18004 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::ResolveImageModeInfoKHR const & resolveImageModeInfoKHR) const
```

AST · строки 18004–18013

```
18006 Объявляет — std::size_t seed = 0;
18007 Вызывает VULKAN_HPP_HASH_COMBINE( seed, resolveImageModeInfoKHR.sType )
18008 Вызывает VULKAN_HPP_HASH_COMBINE( seed, resolveImageModeInfoKHR.pNext )
18009 Вызывает VULKAN_HPP_HASH_COMBINE( seed, resolveImageModeInfoKHR.flags )
18010 Вызывает VULKAN_HPP_HASH_COMBINE( seed, resolveImageModeInfoKHR.resolveMode )
18011 Вызывает VULKAN_HPP_HASH_COMBINE( seed, resolveImageModeInfoKHR.stencilResolveMode )
18012 Возвращает seed
```

<a id="sym-1950703"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 18019 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::TexelBufferDescriptorInfoEXT const & texelBufferDescriptorInfoEXT) const
```

AST · строки 18019–18027

```
18021 Объявляет — std::size_t seed = 0;
18022 Вызывает VULKAN_HPP_HASH_COMBINE( seed, texelBufferDescriptorInfoEXT.sType )
18023 Вызывает VULKAN_HPP_HASH_COMBINE( seed, texelBufferDescriptorInfoEXT.pNext )
18024 Вызывает VULKAN_HPP_HASH_COMBINE( seed, texelBufferDescriptorInfoEXT.format )
18025 Вызывает VULKAN_HPP_HASH_COMBINE( seed, texelBufferDescriptorInfoEXT.addressRange )
18026 Возвращает seed
```

<a id="sym-1950704"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 18033 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::TensorViewCreateInfoARM const & tensorViewCreateInfoARM) const
```

AST · строки 18033–18042

```
18035 Объявляет — std::size_t seed = 0;
18036 Вызывает VULKAN_HPP_HASH_COMBINE( seed, tensorViewCreateInfoARM.sType )
18037 Вызывает VULKAN_HPP_HASH_COMBINE( seed, tensorViewCreateInfoARM.pNext )
18038 Вызывает VULKAN_HPP_HASH_COMBINE( seed, tensorViewCreateInfoARM.flags )
18039 Вызывает VULKAN_HPP_HASH_COMBINE( seed, tensorViewCreateInfoARM.tensor )
18040 Вызывает VULKAN_HPP_HASH_COMBINE( seed, tensorViewCreateInfoARM.format )
18041 Возвращает seed
```

<a id="sym-1950705"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 18049 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::SamplerBlockMatchWindowCreateInfoQCOM const & samplerBlockMatchWindowCreateInfoQCOM) const
```

AST · строки 18049–18057

```
18051 Объявляет — std::size_t seed = 0;
18052 Вызывает VULKAN_HPP_HASH_COMBINE( seed, samplerBlockMatchWindowCreateInfoQCOM.sType )
18053 Вызывает VULKAN_HPP_HASH_COMBINE( seed, samplerBlockMatchWindowCreateInfoQCOM.pNext )
18054 Вызывает VULKAN_HPP_HASH_COMBINE( seed, samplerBlockMatchWindowCreateInfoQCOM.windowExtent )
18055 Вызывает VULKAN_HPP_HASH_COMBINE( seed, samplerBlockMatchWindowCreateInfoQCOM.windowCompareMode )
18056 Возвращает seed
```

<a id="sym-1950706"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 18063 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::SamplerBorderColorComponentMappingCreateInfoEXT const & samplerBorderColorComponentMappingCreateInfoEXT) const
```

AST · строки 18063–18072

```
18066 Объявляет — std::size_t seed = 0;
18067 Вызывает VULKAN_HPP_HASH_COMBINE( seed, samplerBorderColorComponentMappingCreateInfoEXT.sType )
18068 Вызывает VULKAN_HPP_HASH_COMBINE( seed, samplerBorderColorComponentMappingCreateInfoEXT.pNext )
18069 Вызывает VULKAN_HPP_HASH_COMBINE( seed, samplerBorderColorComponentMappingCreateInfoEXT.components )
18070 Вызывает VULKAN_HPP_HASH_COMBINE( seed, samplerBorderColorComponentMappingCreateInfoEXT.srgb )
18071 Возвращает seed
```

<a id="sym-1950707"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 18078 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::SamplerCaptureDescriptorDataInfoEXT const & samplerCaptureDescriptorDataInfoEXT) const
```

AST · строки 18078–18085

```
18080 Объявляет — std::size_t seed = 0;
18081 Вызывает VULKAN_HPP_HASH_COMBINE( seed, samplerCaptureDescriptorDataInfoEXT.sType )
18082 Вызывает VULKAN_HPP_HASH_COMBINE( seed, samplerCaptureDescriptorDataInfoEXT.pNext )
18083 Вызывает VULKAN_HPP_HASH_COMBINE( seed, samplerCaptureDescriptorDataInfoEXT.sampler )
18084 Возвращает seed
```

<a id="sym-1950708"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 18091 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::SamplerCubicWeightsCreateInfoQCOM const & samplerCubicWeightsCreateInfoQCOM) const
```

AST · строки 18091–18098

```
18093 Объявляет — std::size_t seed = 0;
18094 Вызывает VULKAN_HPP_HASH_COMBINE( seed, samplerCubicWeightsCreateInfoQCOM.sType )
18095 Вызывает VULKAN_HPP_HASH_COMBINE( seed, samplerCubicWeightsCreateInfoQCOM.pNext )
18096 Вызывает VULKAN_HPP_HASH_COMBINE( seed, samplerCubicWeightsCreateInfoQCOM.cubicWeights )
18097 Возвращает seed
```

<a id="sym-1950709"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 18104 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::SamplerCustomBorderColorIndexCreateInfoEXT const & samplerCustomBorderColorIndexCreateInfoEXT) const
```

AST · строки 18104–18112

```
18107 Объявляет — std::size_t seed = 0;
18108 Вызывает VULKAN_HPP_HASH_COMBINE( seed, samplerCustomBorderColorIndexCreateInfoEXT.sType )
18109 Вызывает VULKAN_HPP_HASH_COMBINE( seed, samplerCustomBorderColorIndexCreateInfoEXT.pNext )
18110 Вызывает VULKAN_HPP_HASH_COMBINE( seed, samplerCustomBorderColorIndexCreateInfoEXT.index )
18111 Возвращает seed
```

<a id="sym-1950710"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 18118 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::SamplerReductionModeCreateInfo const & samplerReductionModeCreateInfo) const
```

AST · строки 18118–18125

```
18120 Объявляет — std::size_t seed = 0;
18121 Вызывает VULKAN_HPP_HASH_COMBINE( seed, samplerReductionModeCreateInfo.sType )
18122 Вызывает VULKAN_HPP_HASH_COMBINE( seed, samplerReductionModeCreateInfo.pNext )
18123 Вызывает VULKAN_HPP_HASH_COMBINE( seed, samplerReductionModeCreateInfo.reductionMode )
18124 Возвращает seed
```

<a id="sym-1950711"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 18131 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionCreateInfo const & samplerYcbcrConversionCreateInfo) const
```

AST · строки 18131–18145

```
18133 Объявляет — std::size_t seed = 0;
18134 Вызывает VULKAN_HPP_HASH_COMBINE( seed, samplerYcbcrConversionCreateInfo.sType )
18135 Вызывает VULKAN_HPP_HASH_COMBINE( seed, samplerYcbcrConversionCreateInfo.pNext )
18136 Вызывает VULKAN_HPP_HASH_COMBINE( seed, samplerYcbcrConversionCreateInfo.format )
18137 Вызывает VULKAN_HPP_HASH_COMBINE( seed, samplerYcbcrConversionCreateInfo.ycbcrModel )
18138 Вызывает VULKAN_HPP_HASH_COMBINE( seed, samplerYcbcrConversionCreateInfo.ycbcrRange )
18139 Вызывает VULKAN_HPP_HASH_COMBINE( seed, samplerYcbcrConversionCreateInfo.components )
18140 Вызывает VULKAN_HPP_HASH_COMBINE( seed, samplerYcbcrConversionCreateInfo.xChromaOffset )
18141 Вызывает VULKAN_HPP_HASH_COMBINE( seed, samplerYcbcrConversionCreateInfo.yChromaOffset )
18142 Вызывает VULKAN_HPP_HASH_COMBINE( seed, samplerYcbcrConversionCreateInfo.chromaFilter )
18143 Вызывает VULKAN_HPP_HASH_COMBINE( seed, samplerYcbcrConversionCreateInfo.forceExplicitReconstruction )
18144 Возвращает seed
```

<a id="sym-1950712"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 18151 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionImageFormatProperties const & samplerYcbcrConversionImageFormatProperties) const
```

AST · строки 18151–18159

```
18154 Объявляет — std::size_t seed = 0;
18155 Вызывает VULKAN_HPP_HASH_COMBINE( seed, samplerYcbcrConversionImageFormatProperties.sType )
18156 Вызывает VULKAN_HPP_HASH_COMBINE( seed, samplerYcbcrConversionImageFormatProperties.pNext )
18157 Вызывает VULKAN_HPP_HASH_COMBINE( seed, samplerYcbcrConversionImageFormatProperties.combinedImageSamplerDescriptorCount )
18158 Возвращает seed
```

<a id="sym-1950713"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 18165 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionInfo const & samplerYcbcrConversionInfo) const
```

AST · строки 18165–18172

```
18167 Объявляет — std::size_t seed = 0;
18168 Вызывает VULKAN_HPP_HASH_COMBINE( seed, samplerYcbcrConversionInfo.sType )
18169 Вызывает VULKAN_HPP_HASH_COMBINE( seed, samplerYcbcrConversionInfo.pNext )
18170 Вызывает VULKAN_HPP_HASH_COMBINE( seed, samplerYcbcrConversionInfo.conversion )
18171 Возвращает seed
```

<a id="sym-1950714"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 18178 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::SamplerYcbcrConversionYcbcrDegammaCreateInfoQCOM const & samplerYcbcrConversionYcbcrDegammaCreateInfoQCOM) const
```

AST · строки 18178–18187

```
18181 Объявляет — std::size_t seed = 0;
18182 Вызывает VULKAN_HPP_HASH_COMBINE( seed, samplerYcbcrConversionYcbcrDegammaCreateInfoQCOM.sType )
18183 Вызывает VULKAN_HPP_HASH_COMBINE( seed, samplerYcbcrConversionYcbcrDegammaCreateInfoQCOM.pNext )
18184 Вызывает VULKAN_HPP_HASH_COMBINE( seed, samplerYcbcrConversionYcbcrDegammaCreateInfoQCOM.enableYDegamma )
18185 Вызывает VULKAN_HPP_HASH_COMBINE( seed, samplerYcbcrConversionYcbcrDegammaCreateInfoQCOM.enableCbCrDegamma )
18186 Возвращает seed
```

<a id="sym-1950715"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 18194 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::ScreenBufferFormatPropertiesQNX const & screenBufferFormatPropertiesQNX) const
```

AST · строки 18194–18209

```
18196 Объявляет — std::size_t seed = 0;
18197 Вызывает VULKAN_HPP_HASH_COMBINE( seed, screenBufferFormatPropertiesQNX.sType )
18198 Вызывает VULKAN_HPP_HASH_COMBINE( seed, screenBufferFormatPropertiesQNX.pNext )
18199 Вызывает VULKAN_HPP_HASH_COMBINE( seed, screenBufferFormatPropertiesQNX.format )
18200 Вызывает VULKAN_HPP_HASH_COMBINE( seed, screenBufferFormatPropertiesQNX.externalFormat )
18201 Вызывает VULKAN_HPP_HASH_COMBINE( seed, screenBufferFormatPropertiesQNX.screenUsage )
18202 Вызывает VULKAN_HPP_HASH_COMBINE( seed, screenBufferFormatPropertiesQNX.formatFeatures )
18203 Вызывает VULKAN_HPP_HASH_COMBINE( seed, screenBufferFormatPropertiesQNX.samplerYcbcrConversionComponents )
18204 Вызывает VULKAN_HPP_HASH_COMBINE( seed, screenBufferFormatPropertiesQNX.suggestedYcbcrModel )
18205 Вызывает VULKAN_HPP_HASH_COMBINE( seed, screenBufferFormatPropertiesQNX.suggestedYcbcrRange )
18206 Вызывает VULKAN_HPP_HASH_COMBINE( seed, screenBufferFormatPropertiesQNX.suggestedXChromaOffset )
18207 Вызывает VULKAN_HPP_HASH_COMBINE( seed, screenBufferFormatPropertiesQNX.suggestedYChromaOffset )
18208 Возвращает seed
```

<a id="sym-1950716"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 18217 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::ScreenBufferPropertiesQNX const & screenBufferPropertiesQNX) const
```

AST · строки 18217–18225

```
18219 Объявляет — std::size_t seed = 0;
18220 Вызывает VULKAN_HPP_HASH_COMBINE( seed, screenBufferPropertiesQNX.sType )
18221 Вызывает VULKAN_HPP_HASH_COMBINE( seed, screenBufferPropertiesQNX.pNext )
18222 Вызывает VULKAN_HPP_HASH_COMBINE( seed, screenBufferPropertiesQNX.allocationSize )
18223 Вызывает VULKAN_HPP_HASH_COMBINE( seed, screenBufferPropertiesQNX.memoryTypeBits )
18224 Возвращает seed
```

<a id="sym-1950717"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 18233 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::ScreenSurfaceCreateInfoQNX const & screenSurfaceCreateInfoQNX) const
```

AST · строки 18233–18242

```
18235 Объявляет — std::size_t seed = 0;
18236 Вызывает VULKAN_HPP_HASH_COMBINE( seed, screenSurfaceCreateInfoQNX.sType )
18237 Вызывает VULKAN_HPP_HASH_COMBINE( seed, screenSurfaceCreateInfoQNX.pNext )
18238 Вызывает VULKAN_HPP_HASH_COMBINE( seed, screenSurfaceCreateInfoQNX.flags )
18239 Вызывает VULKAN_HPP_HASH_COMBINE( seed, screenSurfaceCreateInfoQNX.context )
18240 Вызывает VULKAN_HPP_HASH_COMBINE( seed, screenSurfaceCreateInfoQNX.window )
18241 Возвращает seed
```

<a id="sym-1950718"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 18249 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::SemaphoreCreateInfo const & semaphoreCreateInfo) const
```

AST · строки 18249–18256

```
18251 Объявляет — std::size_t seed = 0;
18252 Вызывает VULKAN_HPP_HASH_COMBINE( seed, semaphoreCreateInfo.sType )
18253 Вызывает VULKAN_HPP_HASH_COMBINE( seed, semaphoreCreateInfo.pNext )
18254 Вызывает VULKAN_HPP_HASH_COMBINE( seed, semaphoreCreateInfo.flags )
18255 Возвращает seed
```

<a id="sym-1950719"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 18262 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::SemaphoreGetFdInfoKHR const & semaphoreGetFdInfoKHR) const
```

AST · строки 18262–18270

```
18264 Объявляет — std::size_t seed = 0;
18265 Вызывает VULKAN_HPP_HASH_COMBINE( seed, semaphoreGetFdInfoKHR.sType )
18266 Вызывает VULKAN_HPP_HASH_COMBINE( seed, semaphoreGetFdInfoKHR.pNext )
18267 Вызывает VULKAN_HPP_HASH_COMBINE( seed, semaphoreGetFdInfoKHR.semaphore )
18268 Вызывает VULKAN_HPP_HASH_COMBINE( seed, semaphoreGetFdInfoKHR.handleType )
18269 Возвращает seed
```

<a id="sym-1950720"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 18277 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::SemaphoreGetWin32HandleInfoKHR const & semaphoreGetWin32HandleInfoKHR) const
```

AST · строки 18277–18285

```
18279 Объявляет — std::size_t seed = 0;
18280 Вызывает VULKAN_HPP_HASH_COMBINE( seed, semaphoreGetWin32HandleInfoKHR.sType )
18281 Вызывает VULKAN_HPP_HASH_COMBINE( seed, semaphoreGetWin32HandleInfoKHR.pNext )
18282 Вызывает VULKAN_HPP_HASH_COMBINE( seed, semaphoreGetWin32HandleInfoKHR.semaphore )
18283 Вызывает VULKAN_HPP_HASH_COMBINE( seed, semaphoreGetWin32HandleInfoKHR.handleType )
18284 Возвращает seed
```

<a id="sym-1950721"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 18293 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::SemaphoreGetZirconHandleInfoFUCHSIA const & semaphoreGetZirconHandleInfoFUCHSIA) const
```

AST · строки 18293–18301

```
18295 Объявляет — std::size_t seed = 0;
18296 Вызывает VULKAN_HPP_HASH_COMBINE( seed, semaphoreGetZirconHandleInfoFUCHSIA.sType )
18297 Вызывает VULKAN_HPP_HASH_COMBINE( seed, semaphoreGetZirconHandleInfoFUCHSIA.pNext )
18298 Вызывает VULKAN_HPP_HASH_COMBINE( seed, semaphoreGetZirconHandleInfoFUCHSIA.semaphore )
18299 Вызывает VULKAN_HPP_HASH_COMBINE( seed, semaphoreGetZirconHandleInfoFUCHSIA.handleType )
18300 Возвращает seed
```

<a id="sym-1950722"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 18308 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::SemaphoreSignalInfo const & semaphoreSignalInfo) const
```

AST · строки 18308–18316

```
18310 Объявляет — std::size_t seed = 0;
18311 Вызывает VULKAN_HPP_HASH_COMBINE( seed, semaphoreSignalInfo.sType )
18312 Вызывает VULKAN_HPP_HASH_COMBINE( seed, semaphoreSignalInfo.pNext )
18313 Вызывает VULKAN_HPP_HASH_COMBINE( seed, semaphoreSignalInfo.semaphore )
18314 Вызывает VULKAN_HPP_HASH_COMBINE( seed, semaphoreSignalInfo.value )
18315 Возвращает seed
```

<a id="sym-1950723"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 18322 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::SemaphoreTypeCreateInfo const & semaphoreTypeCreateInfo) const
```

AST · строки 18322–18330

```
18324 Объявляет — std::size_t seed = 0;
18325 Вызывает VULKAN_HPP_HASH_COMBINE( seed, semaphoreTypeCreateInfo.sType )
18326 Вызывает VULKAN_HPP_HASH_COMBINE( seed, semaphoreTypeCreateInfo.pNext )
18327 Вызывает VULKAN_HPP_HASH_COMBINE( seed, semaphoreTypeCreateInfo.semaphoreType )
18328 Вызывает VULKAN_HPP_HASH_COMBINE( seed, semaphoreTypeCreateInfo.initialValue )
18329 Возвращает seed
```

<a id="sym-1950724"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 18336 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::SemaphoreWaitInfo const & semaphoreWaitInfo) const
```

AST · строки 18336–18346

```
18338 Объявляет — std::size_t seed = 0;
18339 Вызывает VULKAN_HPP_HASH_COMBINE( seed, semaphoreWaitInfo.sType )
18340 Вызывает VULKAN_HPP_HASH_COMBINE( seed, semaphoreWaitInfo.pNext )
18341 Вызывает VULKAN_HPP_HASH_COMBINE( seed, semaphoreWaitInfo.flags )
18342 Вызывает VULKAN_HPP_HASH_COMBINE( seed, semaphoreWaitInfo.semaphoreCount )
18343 Вызывает VULKAN_HPP_HASH_COMBINE( seed, semaphoreWaitInfo.pSemaphores )
18344 Вызывает VULKAN_HPP_HASH_COMBINE( seed, semaphoreWaitInfo.pValues )
18345 Возвращает seed
```

<a id="sym-1950725"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 18352 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::SetDescriptorBufferOffsetsInfoEXT const & setDescriptorBufferOffsetsInfoEXT) const
```

AST · строки 18352–18364

```
18354 Объявляет — std::size_t seed = 0;
18355 Вызывает VULKAN_HPP_HASH_COMBINE( seed, setDescriptorBufferOffsetsInfoEXT.sType )
18356 Вызывает VULKAN_HPP_HASH_COMBINE( seed, setDescriptorBufferOffsetsInfoEXT.pNext )
18357 Вызывает VULKAN_HPP_HASH_COMBINE( seed, setDescriptorBufferOffsetsInfoEXT.stageFlags )
18358 Вызывает VULKAN_HPP_HASH_COMBINE( seed, setDescriptorBufferOffsetsInfoEXT.layout )
18359 Вызывает VULKAN_HPP_HASH_COMBINE( seed, setDescriptorBufferOffsetsInfoEXT.firstSet )
18360 Вызывает VULKAN_HPP_HASH_COMBINE( seed, setDescriptorBufferOffsetsInfoEXT.setCount )
18361 Вызывает VULKAN_HPP_HASH_COMBINE( seed, setDescriptorBufferOffsetsInfoEXT.pBufferIndices )
18362 Вызывает VULKAN_HPP_HASH_COMBINE( seed, setDescriptorBufferOffsetsInfoEXT.pOffsets )
18363 Возвращает seed
```

<a id="sym-1950726"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 18370 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::SetLatencyMarkerInfoNV const & setLatencyMarkerInfoNV) const
```

AST · строки 18370–18378

```
18372 Объявляет — std::size_t seed = 0;
18373 Вызывает VULKAN_HPP_HASH_COMBINE( seed, setLatencyMarkerInfoNV.sType )
18374 Вызывает VULKAN_HPP_HASH_COMBINE( seed, setLatencyMarkerInfoNV.pNext )
18375 Вызывает VULKAN_HPP_HASH_COMBINE( seed, setLatencyMarkerInfoNV.presentID )
18376 Вызывает VULKAN_HPP_HASH_COMBINE( seed, setLatencyMarkerInfoNV.marker )
18377 Возвращает seed
```

<a id="sym-1950727"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 18385 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::SetPresentConfigNV const & setPresentConfigNV) const
```

AST · строки 18385–18393

```
18387 Объявляет — std::size_t seed = 0;
18388 Вызывает VULKAN_HPP_HASH_COMBINE( seed, setPresentConfigNV.sType )
18389 Вызывает VULKAN_HPP_HASH_COMBINE( seed, setPresentConfigNV.pNext )
18390 Вызывает VULKAN_HPP_HASH_COMBINE( seed, setPresentConfigNV.numFramesPerBatch )
18391 Вызывает VULKAN_HPP_HASH_COMBINE( seed, setPresentConfigNV.presentConfigFeedback )
18392 Возвращает seed
```

<a id="sym-1950728"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 18400 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::SetStateFlagsIndirectCommandNV const & setStateFlagsIndirectCommandNV) const
```

AST · строки 18400–18405

```
18402 Объявляет — std::size_t seed = 0;
18403 Вызывает VULKAN_HPP_HASH_COMBINE( seed, setStateFlagsIndirectCommandNV.data )
18404 Возвращает seed
```

<a id="sym-1950729"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 18411 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::ShaderCreateInfoEXT const & shaderCreateInfoEXT) const
```

AST · строки 18411–18432

```
18413 Объявляет — std::size_t seed = 0;
18414 Вызывает VULKAN_HPP_HASH_COMBINE( seed, shaderCreateInfoEXT.sType )
18415 Вызывает VULKAN_HPP_HASH_COMBINE( seed, shaderCreateInfoEXT.pNext )
18416 Вызывает VULKAN_HPP_HASH_COMBINE( seed, shaderCreateInfoEXT.flags )
18417 Вызывает VULKAN_HPP_HASH_COMBINE( seed, shaderCreateInfoEXT.stage )
18418 Вызывает VULKAN_HPP_HASH_COMBINE( seed, shaderCreateInfoEXT.nextStage )
18419 Вызывает VULKAN_HPP_HASH_COMBINE( seed, shaderCreateInfoEXT.codeType )
18420 Вызывает VULKAN_HPP_HASH_COMBINE( seed, shaderCreateInfoEXT.codeSize )
18421 Вызывает VULKAN_HPP_HASH_COMBINE( seed, shaderCreateInfoEXT.pCode )
18422 Цикл — for ( const char * p = shaderCreateInfoEXT.pName; *p != '\0'; ++p )
18424   Вызывает VULKAN_HPP_HASH_COMBINE( seed, *p )
18426 Вызывает VULKAN_HPP_HASH_COMBINE( seed, shaderCreateInfoEXT.setLayoutCount )
18427 Вызывает VULKAN_HPP_HASH_COMBINE( seed, shaderCreateInfoEXT.pSetLayouts )
18428 Вызывает VULKAN_HPP_HASH_COMBINE( seed, shaderCreateInfoEXT.pushConstantRangeCount )
18429 Вызывает VULKAN_HPP_HASH_COMBINE( seed, shaderCreateInfoEXT.pPushConstantRanges )
18430 Вызывает VULKAN_HPP_HASH_COMBINE( seed, shaderCreateInfoEXT.pSpecializationInfo )
18431 Возвращает seed
```

<a id="sym-1950730"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 18438 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::ShaderDescriptorSetAndBindingMappingInfoEXT const & shaderDescriptorSetAndBindingMappingInfoEXT) const
```

AST · строки 18438–18447

```
18441 Объявляет — std::size_t seed = 0;
18442 Вызывает VULKAN_HPP_HASH_COMBINE( seed, shaderDescriptorSetAndBindingMappingInfoEXT.sType )
18443 Вызывает VULKAN_HPP_HASH_COMBINE( seed, shaderDescriptorSetAndBindingMappingInfoEXT.pNext )
18444 Вызывает VULKAN_HPP_HASH_COMBINE( seed, shaderDescriptorSetAndBindingMappingInfoEXT.mappingCount )
18445 Вызывает VULKAN_HPP_HASH_COMBINE( seed, shaderDescriptorSetAndBindingMappingInfoEXT.pMappings )
18446 Возвращает seed
```

<a id="sym-1950731"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 18453 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::ShaderModuleCreateInfo const & shaderModuleCreateInfo) const
```

AST · строки 18453–18462

```
18455 Объявляет — std::size_t seed = 0;
18456 Вызывает VULKAN_HPP_HASH_COMBINE( seed, shaderModuleCreateInfo.sType )
18457 Вызывает VULKAN_HPP_HASH_COMBINE( seed, shaderModuleCreateInfo.pNext )
18458 Вызывает VULKAN_HPP_HASH_COMBINE( seed, shaderModuleCreateInfo.flags )
18459 Вызывает VULKAN_HPP_HASH_COMBINE( seed, shaderModuleCreateInfo.codeSize )
18460 Вызывает VULKAN_HPP_HASH_COMBINE( seed, shaderModuleCreateInfo.pCode )
18461 Возвращает seed
```

<a id="sym-1950732"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 18468 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::ShaderModuleIdentifierEXT const & shaderModuleIdentifierEXT) const
```

AST · строки 18468–18479

```
18470 Объявляет — std::size_t seed = 0;
18471 Вызывает VULKAN_HPP_HASH_COMBINE( seed, shaderModuleIdentifierEXT.sType )
18472 Вызывает VULKAN_HPP_HASH_COMBINE( seed, shaderModuleIdentifierEXT.pNext )
18473 Вызывает VULKAN_HPP_HASH_COMBINE( seed, shaderModuleIdentifierEXT.identifierSize )
18474 Цикл — for ( size_t i = 0; i < VK_MAX_SHADER_MODULE_IDENTIFIER_SIZE_EXT; ++i )
18476   Вызывает VULKAN_HPP_HASH_COMBINE( seed, shaderModuleIdentifierEXT.identifier[i] )
18478 Возвращает seed
```

<a id="sym-1950733"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 18486 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::ShaderModuleValidationCacheCreateInfoEXT const & shaderModuleValidationCacheCreateInfoEXT) const
```

AST · строки 18486–18493

```
18488 Объявляет — std::size_t seed = 0;
18489 Вызывает VULKAN_HPP_HASH_COMBINE( seed, shaderModuleValidationCacheCreateInfoEXT.sType )
18490 Вызывает VULKAN_HPP_HASH_COMBINE( seed, shaderModuleValidationCacheCreateInfoEXT.pNext )
18491 Вызывает VULKAN_HPP_HASH_COMBINE( seed, shaderModuleValidationCacheCreateInfoEXT.validationCache )
18492 Возвращает seed
```

<a id="sym-1950734"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 18499 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::ShaderResourceUsageAMD const & shaderResourceUsageAMD) const
```

AST · строки 18499–18508

```
18501 Объявляет — std::size_t seed = 0;
18502 Вызывает VULKAN_HPP_HASH_COMBINE( seed, shaderResourceUsageAMD.numUsedVgprs )
18503 Вызывает VULKAN_HPP_HASH_COMBINE( seed, shaderResourceUsageAMD.numUsedSgprs )
18504 Вызывает VULKAN_HPP_HASH_COMBINE( seed, shaderResourceUsageAMD.ldsSizePerLocalWorkGroup )
18505 Вызывает VULKAN_HPP_HASH_COMBINE( seed, shaderResourceUsageAMD.ldsUsageSizeInBytes )
18506 Вызывает VULKAN_HPP_HASH_COMBINE( seed, shaderResourceUsageAMD.scratchMemUsageInBytes )
18507 Возвращает seed
```

<a id="sym-1950735"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 18514 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::ShaderStatisticsInfoAMD const & shaderStatisticsInfoAMD) const
```

AST · строки 18514–18528

```
18516 Объявляет — std::size_t seed = 0;
18517 Вызывает VULKAN_HPP_HASH_COMBINE( seed, shaderStatisticsInfoAMD.shaderStageMask )
18518 Вызывает VULKAN_HPP_HASH_COMBINE( seed, shaderStatisticsInfoAMD.resourceUsage )
18519 Вызывает VULKAN_HPP_HASH_COMBINE( seed, shaderStatisticsInfoAMD.numPhysicalVgprs )
18520 Вызывает VULKAN_HPP_HASH_COMBINE( seed, shaderStatisticsInfoAMD.numPhysicalSgprs )
18521 Вызывает VULKAN_HPP_HASH_COMBINE( seed, shaderStatisticsInfoAMD.numAvailableVgprs )
18522 Вызывает VULKAN_HPP_HASH_COMBINE( seed, shaderStatisticsInfoAMD.numAvailableSgprs )
18523 Цикл — for ( size_t i = 0; i < 3; ++i )
18525   Вызывает VULKAN_HPP_HASH_COMBINE( seed, shaderStatisticsInfoAMD.computeWorkGroupSize[i] )
18527 Возвращает seed
```

<a id="sym-1950736"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 18534 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::SharedPresentSurfaceCapabilitiesKHR const & sharedPresentSurfaceCapabilitiesKHR) const
```

AST · строки 18534–18541

```
18536 Объявляет — std::size_t seed = 0;
18537 Вызывает VULKAN_HPP_HASH_COMBINE( seed, sharedPresentSurfaceCapabilitiesKHR.sType )
18538 Вызывает VULKAN_HPP_HASH_COMBINE( seed, sharedPresentSurfaceCapabilitiesKHR.pNext )
18539 Вызывает VULKAN_HPP_HASH_COMBINE( seed, sharedPresentSurfaceCapabilitiesKHR.sharedPresentSupportedUsageFlags )
18540 Возвращает seed
```

<a id="sym-1950737"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 18547 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::SparseImageFormatProperties const & sparseImageFormatProperties) const
```

AST · строки 18547–18554

```
18549 Объявляет — std::size_t seed = 0;
18550 Вызывает VULKAN_HPP_HASH_COMBINE( seed, sparseImageFormatProperties.aspectMask )
18551 Вызывает VULKAN_HPP_HASH_COMBINE( seed, sparseImageFormatProperties.imageGranularity )
18552 Вызывает VULKAN_HPP_HASH_COMBINE( seed, sparseImageFormatProperties.flags )
18553 Возвращает seed
```

<a id="sym-1950738"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 18560 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::SparseImageFormatProperties2 const & sparseImageFormatProperties2) const
```

AST · строки 18560–18567

```
18562 Объявляет — std::size_t seed = 0;
18563 Вызывает VULKAN_HPP_HASH_COMBINE( seed, sparseImageFormatProperties2.sType )
18564 Вызывает VULKAN_HPP_HASH_COMBINE( seed, sparseImageFormatProperties2.pNext )
18565 Вызывает VULKAN_HPP_HASH_COMBINE( seed, sparseImageFormatProperties2.properties )
18566 Возвращает seed
```

<a id="sym-1950739"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 18573 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::SparseImageMemoryRequirements const & sparseImageMemoryRequirements) const
```

AST · строки 18573–18582

```
18575 Объявляет — std::size_t seed = 0;
18576 Вызывает VULKAN_HPP_HASH_COMBINE( seed, sparseImageMemoryRequirements.formatProperties )
18577 Вызывает VULKAN_HPP_HASH_COMBINE( seed, sparseImageMemoryRequirements.imageMipTailFirstLod )
18578 Вызывает VULKAN_HPP_HASH_COMBINE( seed, sparseImageMemoryRequirements.imageMipTailSize )
18579 Вызывает VULKAN_HPP_HASH_COMBINE( seed, sparseImageMemoryRequirements.imageMipTailOffset )
18580 Вызывает VULKAN_HPP_HASH_COMBINE( seed, sparseImageMemoryRequirements.imageMipTailStride )
18581 Возвращает seed
```

<a id="sym-1950740"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 18588 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::SparseImageMemoryRequirements2 const & sparseImageMemoryRequirements2) const
```

AST · строки 18588–18595

```
18590 Объявляет — std::size_t seed = 0;
18591 Вызывает VULKAN_HPP_HASH_COMBINE( seed, sparseImageMemoryRequirements2.sType )
18592 Вызывает VULKAN_HPP_HASH_COMBINE( seed, sparseImageMemoryRequirements2.pNext )
18593 Вызывает VULKAN_HPP_HASH_COMBINE( seed, sparseImageMemoryRequirements2.memoryRequirements )
18594 Возвращает seed
```

<a id="sym-1950741"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 18602 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::StreamDescriptorSurfaceCreateInfoGGP const & streamDescriptorSurfaceCreateInfoGGP) const
```

AST · строки 18602–18610

```
18604 Объявляет — std::size_t seed = 0;
18605 Вызывает VULKAN_HPP_HASH_COMBINE( seed, streamDescriptorSurfaceCreateInfoGGP.sType )
18606 Вызывает VULKAN_HPP_HASH_COMBINE( seed, streamDescriptorSurfaceCreateInfoGGP.pNext )
18607 Вызывает VULKAN_HPP_HASH_COMBINE( seed, streamDescriptorSurfaceCreateInfoGGP.flags )
18608 Вызывает VULKAN_HPP_HASH_COMBINE( seed, streamDescriptorSurfaceCreateInfoGGP.streamDescriptor )
18609 Возвращает seed
```

<a id="sym-1950742"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 18617 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::SubmitInfo const & submitInfo) const
```

AST · строки 18617–18630

```
18619 Объявляет — std::size_t seed = 0;
18620 Вызывает VULKAN_HPP_HASH_COMBINE( seed, submitInfo.sType )
18621 Вызывает VULKAN_HPP_HASH_COMBINE( seed, submitInfo.pNext )
18622 Вызывает VULKAN_HPP_HASH_COMBINE( seed, submitInfo.waitSemaphoreCount )
18623 Вызывает VULKAN_HPP_HASH_COMBINE( seed, submitInfo.pWaitSemaphores )
18624 Вызывает VULKAN_HPP_HASH_COMBINE( seed, submitInfo.pWaitDstStageMask )
18625 Вызывает VULKAN_HPP_HASH_COMBINE( seed, submitInfo.commandBufferCount )
18626 Вызывает VULKAN_HPP_HASH_COMBINE( seed, submitInfo.pCommandBuffers )
18627 Вызывает VULKAN_HPP_HASH_COMBINE( seed, submitInfo.signalSemaphoreCount )
18628 Вызывает VULKAN_HPP_HASH_COMBINE( seed, submitInfo.pSignalSemaphores )
18629 Возвращает seed
```

<a id="sym-1950743"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 18636 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::SubmitInfo2 const & submitInfo2) const
```

AST · строки 18636–18649

```
18638 Объявляет — std::size_t seed = 0;
18639 Вызывает VULKAN_HPP_HASH_COMBINE( seed, submitInfo2.sType )
18640 Вызывает VULKAN_HPP_HASH_COMBINE( seed, submitInfo2.pNext )
18641 Вызывает VULKAN_HPP_HASH_COMBINE( seed, submitInfo2.flags )
18642 Вызывает VULKAN_HPP_HASH_COMBINE( seed, submitInfo2.waitSemaphoreInfoCount )
18643 Вызывает VULKAN_HPP_HASH_COMBINE( seed, submitInfo2.pWaitSemaphoreInfos )
18644 Вызывает VULKAN_HPP_HASH_COMBINE( seed, submitInfo2.commandBufferInfoCount )
18645 Вызывает VULKAN_HPP_HASH_COMBINE( seed, submitInfo2.pCommandBufferInfos )
18646 Вызывает VULKAN_HPP_HASH_COMBINE( seed, submitInfo2.signalSemaphoreInfoCount )
18647 Вызывает VULKAN_HPP_HASH_COMBINE( seed, submitInfo2.pSignalSemaphoreInfos )
18648 Возвращает seed
```

<a id="sym-1950744"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 18655 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::SubpassBeginInfo const & subpassBeginInfo) const
```

AST · строки 18655–18662

```
18657 Объявляет — std::size_t seed = 0;
18658 Вызывает VULKAN_HPP_HASH_COMBINE( seed, subpassBeginInfo.sType )
18659 Вызывает VULKAN_HPP_HASH_COMBINE( seed, subpassBeginInfo.pNext )
18660 Вызывает VULKAN_HPP_HASH_COMBINE( seed, subpassBeginInfo.contents )
18661 Возвращает seed
```

<a id="sym-1950745"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 18669 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::SubpassDescriptionDepthStencilResolve const & subpassDescriptionDepthStencilResolve) const
```

AST · строки 18669–18678

```
18671 Объявляет — std::size_t seed = 0;
18672 Вызывает VULKAN_HPP_HASH_COMBINE( seed, subpassDescriptionDepthStencilResolve.sType )
18673 Вызывает VULKAN_HPP_HASH_COMBINE( seed, subpassDescriptionDepthStencilResolve.pNext )
18674 Вызывает VULKAN_HPP_HASH_COMBINE( seed, subpassDescriptionDepthStencilResolve.depthResolveMode )
18675 Вызывает VULKAN_HPP_HASH_COMBINE( seed, subpassDescriptionDepthStencilResolve.stencilResolveMode )
18676 Вызывает VULKAN_HPP_HASH_COMBINE( seed, subpassDescriptionDepthStencilResolve.pDepthStencilResolveAttachment )
18677 Возвращает seed
```

<a id="sym-1950746"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 18684 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::SubpassEndInfo const & subpassEndInfo) const
```

AST · строки 18684–18690

```
18686 Объявляет — std::size_t seed = 0;
18687 Вызывает VULKAN_HPP_HASH_COMBINE( seed, subpassEndInfo.sType )
18688 Вызывает VULKAN_HPP_HASH_COMBINE( seed, subpassEndInfo.pNext )
18689 Возвращает seed
```

<a id="sym-1950747"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 18696 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::SubpassResolvePerformanceQueryEXT const & subpassResolvePerformanceQueryEXT) const
```

AST · строки 18696–18703

```
18698 Объявляет — std::size_t seed = 0;
18699 Вызывает VULKAN_HPP_HASH_COMBINE( seed, subpassResolvePerformanceQueryEXT.sType )
18700 Вызывает VULKAN_HPP_HASH_COMBINE( seed, subpassResolvePerformanceQueryEXT.pNext )
18701 Вызывает VULKAN_HPP_HASH_COMBINE( seed, subpassResolvePerformanceQueryEXT.optimal )
18702 Возвращает seed
```

<a id="sym-1950748"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 18710 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::SubpassShadingPipelineCreateInfoHUAWEI const & subpassShadingPipelineCreateInfoHUAWEI) const
```

AST · строки 18710–18718

```
18712 Объявляет — std::size_t seed = 0;
18713 Вызывает VULKAN_HPP_HASH_COMBINE( seed, subpassShadingPipelineCreateInfoHUAWEI.sType )
18714 Вызывает VULKAN_HPP_HASH_COMBINE( seed, subpassShadingPipelineCreateInfoHUAWEI.pNext )
18715 Вызывает VULKAN_HPP_HASH_COMBINE( seed, subpassShadingPipelineCreateInfoHUAWEI.renderPass )
18716 Вызывает VULKAN_HPP_HASH_COMBINE( seed, subpassShadingPipelineCreateInfoHUAWEI.subpass )
18717 Возвращает seed
```

<a id="sym-1950749"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 18724 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::SubresourceHostMemcpySize const & subresourceHostMemcpySize) const
```

AST · строки 18724–18731

```
18726 Объявляет — std::size_t seed = 0;
18727 Вызывает VULKAN_HPP_HASH_COMBINE( seed, subresourceHostMemcpySize.sType )
18728 Вызывает VULKAN_HPP_HASH_COMBINE( seed, subresourceHostMemcpySize.pNext )
18729 Вызывает VULKAN_HPP_HASH_COMBINE( seed, subresourceHostMemcpySize.size )
18730 Возвращает seed
```

<a id="sym-1950750"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 18737 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::SubresourceLayout2 const & subresourceLayout2) const
```

AST · строки 18737–18744

```
18739 Объявляет — std::size_t seed = 0;
18740 Вызывает VULKAN_HPP_HASH_COMBINE( seed, subresourceLayout2.sType )
18741 Вызывает VULKAN_HPP_HASH_COMBINE( seed, subresourceLayout2.pNext )
18742 Вызывает VULKAN_HPP_HASH_COMBINE( seed, subresourceLayout2.subresourceLayout )
18743 Возвращает seed
```

<a id="sym-1950751"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 18750 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::SubsampledImageFormatPropertiesEXT const & subsampledImageFormatPropertiesEXT) const
```

AST · строки 18750–18757

```
18752 Объявляет — std::size_t seed = 0;
18753 Вызывает VULKAN_HPP_HASH_COMBINE( seed, subsampledImageFormatPropertiesEXT.sType )
18754 Вызывает VULKAN_HPP_HASH_COMBINE( seed, subsampledImageFormatPropertiesEXT.pNext )
18755 Вызывает VULKAN_HPP_HASH_COMBINE( seed, subsampledImageFormatPropertiesEXT.subsampledImageDescriptorCount )
18756 Возвращает seed
```

<a id="sym-1950752"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 18763 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::SurfaceCapabilities2EXT const & surfaceCapabilities2EXT) const
```

AST · строки 18763–18780

```
18765 Объявляет — std::size_t seed = 0;
18766 Вызывает VULKAN_HPP_HASH_COMBINE( seed, surfaceCapabilities2EXT.sType )
18767 Вызывает VULKAN_HPP_HASH_COMBINE( seed, surfaceCapabilities2EXT.pNext )
18768 Вызывает VULKAN_HPP_HASH_COMBINE( seed, surfaceCapabilities2EXT.minImageCount )
18769 Вызывает VULKAN_HPP_HASH_COMBINE( seed, surfaceCapabilities2EXT.maxImageCount )
18770 Вызывает VULKAN_HPP_HASH_COMBINE( seed, surfaceCapabilities2EXT.currentExtent )
18771 Вызывает VULKAN_HPP_HASH_COMBINE( seed, surfaceCapabilities2EXT.minImageExtent )
18772 Вызывает VULKAN_HPP_HASH_COMBINE( seed, surfaceCapabilities2EXT.maxImageExtent )
18773 Вызывает VULKAN_HPP_HASH_COMBINE( seed, surfaceCapabilities2EXT.maxImageArrayLayers )
18774 Вызывает VULKAN_HPP_HASH_COMBINE( seed, surfaceCapabilities2EXT.supportedTransforms )
18775 Вызывает VULKAN_HPP_HASH_COMBINE( seed, surfaceCapabilities2EXT.currentTransform )
18776 Вызывает VULKAN_HPP_HASH_COMBINE( seed, surfaceCapabilities2EXT.supportedCompositeAlpha )
18777 Вызывает VULKAN_HPP_HASH_COMBINE( seed, surfaceCapabilities2EXT.supportedUsageFlags )
18778 Вызывает VULKAN_HPP_HASH_COMBINE( seed, surfaceCapabilities2EXT.supportedSurfaceCounters )
18779 Возвращает seed
```

<a id="sym-1950753"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 18786 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesKHR const & surfaceCapabilitiesKHR) const
```

AST · строки 18786–18800

```
18788 Объявляет — std::size_t seed = 0;
18789 Вызывает VULKAN_HPP_HASH_COMBINE( seed, surfaceCapabilitiesKHR.minImageCount )
18790 Вызывает VULKAN_HPP_HASH_COMBINE( seed, surfaceCapabilitiesKHR.maxImageCount )
18791 Вызывает VULKAN_HPP_HASH_COMBINE( seed, surfaceCapabilitiesKHR.currentExtent )
18792 Вызывает VULKAN_HPP_HASH_COMBINE( seed, surfaceCapabilitiesKHR.minImageExtent )
18793 Вызывает VULKAN_HPP_HASH_COMBINE( seed, surfaceCapabilitiesKHR.maxImageExtent )
18794 Вызывает VULKAN_HPP_HASH_COMBINE( seed, surfaceCapabilitiesKHR.maxImageArrayLayers )
18795 Вызывает VULKAN_HPP_HASH_COMBINE( seed, surfaceCapabilitiesKHR.supportedTransforms )
18796 Вызывает VULKAN_HPP_HASH_COMBINE( seed, surfaceCapabilitiesKHR.currentTransform )
18797 Вызывает VULKAN_HPP_HASH_COMBINE( seed, surfaceCapabilitiesKHR.supportedCompositeAlpha )
18798 Вызывает VULKAN_HPP_HASH_COMBINE( seed, surfaceCapabilitiesKHR.supportedUsageFlags )
18799 Возвращает seed
```

<a id="sym-1950754"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 18806 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::SurfaceCapabilities2KHR const & surfaceCapabilities2KHR) const
```

AST · строки 18806–18813

```
18808 Объявляет — std::size_t seed = 0;
18809 Вызывает VULKAN_HPP_HASH_COMBINE( seed, surfaceCapabilities2KHR.sType )
18810 Вызывает VULKAN_HPP_HASH_COMBINE( seed, surfaceCapabilities2KHR.pNext )
18811 Вызывает VULKAN_HPP_HASH_COMBINE( seed, surfaceCapabilities2KHR.surfaceCapabilities )
18812 Возвращает seed
```

<a id="sym-1950755"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 18821 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesFullScreenExclusiveEXT const & surfaceCapabilitiesFullScreenExclusiveEXT) const
```

AST · строки 18821–18828

```
18823 Объявляет — std::size_t seed = 0;
18824 Вызывает VULKAN_HPP_HASH_COMBINE( seed, surfaceCapabilitiesFullScreenExclusiveEXT.sType )
18825 Вызывает VULKAN_HPP_HASH_COMBINE( seed, surfaceCapabilitiesFullScreenExclusiveEXT.pNext )
18826 Вызывает VULKAN_HPP_HASH_COMBINE( seed, surfaceCapabilitiesFullScreenExclusiveEXT.fullScreenExclusiveSupported )
18827 Возвращает seed
```

<a id="sym-1950756"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 18835 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesPresentBarrierNV const & surfaceCapabilitiesPresentBarrierNV) const
```

AST · строки 18835–18842

```
18837 Объявляет — std::size_t seed = 0;
18838 Вызывает VULKAN_HPP_HASH_COMBINE( seed, surfaceCapabilitiesPresentBarrierNV.sType )
18839 Вызывает VULKAN_HPP_HASH_COMBINE( seed, surfaceCapabilitiesPresentBarrierNV.pNext )
18840 Вызывает VULKAN_HPP_HASH_COMBINE( seed, surfaceCapabilitiesPresentBarrierNV.presentBarrierSupported )
18841 Возвращает seed
```

<a id="sym-1950757"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 18848 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesPresentId2KHR const & surfaceCapabilitiesPresentId2KHR) const
```

AST · строки 18848–18855

```
18850 Объявляет — std::size_t seed = 0;
18851 Вызывает VULKAN_HPP_HASH_COMBINE( seed, surfaceCapabilitiesPresentId2KHR.sType )
18852 Вызывает VULKAN_HPP_HASH_COMBINE( seed, surfaceCapabilitiesPresentId2KHR.pNext )
18853 Вызывает VULKAN_HPP_HASH_COMBINE( seed, surfaceCapabilitiesPresentId2KHR.presentId2Supported )
18854 Возвращает seed
```

<a id="sym-1950758"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 18861 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::SurfaceCapabilitiesPresentWait2KHR const & surfaceCapabilitiesPresentWait2KHR) const
```

AST · строки 18861–18868

```
18863 Объявляет — std::size_t seed = 0;
18864 Вызывает VULKAN_HPP_HASH_COMBINE( seed, surfaceCapabilitiesPresentWait2KHR.sType )
18865 Вызывает VULKAN_HPP_HASH_COMBINE( seed, surfaceCapabilitiesPresentWait2KHR.pNext )
18866 Вызывает VULKAN_HPP_HASH_COMBINE( seed, surfaceCapabilitiesPresentWait2KHR.presentWait2Supported )
18867 Возвращает seed
```

<a id="sym-1950759"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 18875 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::SurfaceCreateInfoOHOS const & surfaceCreateInfoOHOS) const
```

AST · строки 18875–18883

```
18877 Объявляет — std::size_t seed = 0;
18878 Вызывает VULKAN_HPP_HASH_COMBINE( seed, surfaceCreateInfoOHOS.sType )
18879 Вызывает VULKAN_HPP_HASH_COMBINE( seed, surfaceCreateInfoOHOS.pNext )
18880 Вызывает VULKAN_HPP_HASH_COMBINE( seed, surfaceCreateInfoOHOS.flags )
18881 Вызывает VULKAN_HPP_HASH_COMBINE( seed, surfaceCreateInfoOHOS.window )
18882 Возвращает seed
```

<a id="sym-1950760"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 18890 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::SurfaceFormatKHR const & surfaceFormatKHR) const
```

AST · строки 18890–18896

```
18892 Объявляет — std::size_t seed = 0;
18893 Вызывает VULKAN_HPP_HASH_COMBINE( seed, surfaceFormatKHR.format )
18894 Вызывает VULKAN_HPP_HASH_COMBINE( seed, surfaceFormatKHR.colorSpace )
18895 Возвращает seed
```

<a id="sym-1950761"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 18902 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::SurfaceFormat2KHR const & surfaceFormat2KHR) const
```

AST · строки 18902–18909

```
18904 Объявляет — std::size_t seed = 0;
18905 Вызывает VULKAN_HPP_HASH_COMBINE( seed, surfaceFormat2KHR.sType )
18906 Вызывает VULKAN_HPP_HASH_COMBINE( seed, surfaceFormat2KHR.pNext )
18907 Вызывает VULKAN_HPP_HASH_COMBINE( seed, surfaceFormat2KHR.surfaceFormat )
18908 Возвращает seed
```

<a id="sym-1950762"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 18916 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::SurfaceFullScreenExclusiveInfoEXT const & surfaceFullScreenExclusiveInfoEXT) const
```

AST · строки 18916–18923

```
18918 Объявляет — std::size_t seed = 0;
18919 Вызывает VULKAN_HPP_HASH_COMBINE( seed, surfaceFullScreenExclusiveInfoEXT.sType )
18920 Вызывает VULKAN_HPP_HASH_COMBINE( seed, surfaceFullScreenExclusiveInfoEXT.pNext )
18921 Вызывает VULKAN_HPP_HASH_COMBINE( seed, surfaceFullScreenExclusiveInfoEXT.fullScreenExclusive )
18922 Возвращает seed
```

<a id="sym-1950763"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 18932 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::SurfaceFullScreenExclusiveWin32InfoEXT const & surfaceFullScreenExclusiveWin32InfoEXT) const
```

AST · строки 18932–18939

```
18934 Объявляет — std::size_t seed = 0;
18935 Вызывает VULKAN_HPP_HASH_COMBINE( seed, surfaceFullScreenExclusiveWin32InfoEXT.sType )
18936 Вызывает VULKAN_HPP_HASH_COMBINE( seed, surfaceFullScreenExclusiveWin32InfoEXT.pNext )
18937 Вызывает VULKAN_HPP_HASH_COMBINE( seed, surfaceFullScreenExclusiveWin32InfoEXT.hmonitor )
18938 Возвращает seed
```

<a id="sym-1950764"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 18946 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::SurfacePresentModeCompatibilityKHR const & surfacePresentModeCompatibilityKHR) const
```

AST · строки 18946–18954

```
18948 Объявляет — std::size_t seed = 0;
18949 Вызывает VULKAN_HPP_HASH_COMBINE( seed, surfacePresentModeCompatibilityKHR.sType )
18950 Вызывает VULKAN_HPP_HASH_COMBINE( seed, surfacePresentModeCompatibilityKHR.pNext )
18951 Вызывает VULKAN_HPP_HASH_COMBINE( seed, surfacePresentModeCompatibilityKHR.presentModeCount )
18952 Вызывает VULKAN_HPP_HASH_COMBINE( seed, surfacePresentModeCompatibilityKHR.pPresentModes )
18953 Возвращает seed
```

<a id="sym-1950765"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 18960 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::SurfacePresentModeKHR const & surfacePresentModeKHR) const
```

AST · строки 18960–18967

```
18962 Объявляет — std::size_t seed = 0;
18963 Вызывает VULKAN_HPP_HASH_COMBINE( seed, surfacePresentModeKHR.sType )
18964 Вызывает VULKAN_HPP_HASH_COMBINE( seed, surfacePresentModeKHR.pNext )
18965 Вызывает VULKAN_HPP_HASH_COMBINE( seed, surfacePresentModeKHR.presentMode )
18966 Возвращает seed
```

<a id="sym-1950766"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 18973 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::SurfacePresentScalingCapabilitiesKHR const & surfacePresentScalingCapabilitiesKHR) const
```

AST · строки 18973–18984

```
18975 Объявляет — std::size_t seed = 0;
18976 Вызывает VULKAN_HPP_HASH_COMBINE( seed, surfacePresentScalingCapabilitiesKHR.sType )
18977 Вызывает VULKAN_HPP_HASH_COMBINE( seed, surfacePresentScalingCapabilitiesKHR.pNext )
18978 Вызывает VULKAN_HPP_HASH_COMBINE( seed, surfacePresentScalingCapabilitiesKHR.supportedPresentScaling )
18979 Вызывает VULKAN_HPP_HASH_COMBINE( seed, surfacePresentScalingCapabilitiesKHR.supportedPresentGravityX )
18980 Вызывает VULKAN_HPP_HASH_COMBINE( seed, surfacePresentScalingCapabilitiesKHR.supportedPresentGravityY )
18981 Вызывает VULKAN_HPP_HASH_COMBINE( seed, surfacePresentScalingCapabilitiesKHR.minScaledImageExtent )
18982 Вызывает VULKAN_HPP_HASH_COMBINE( seed, surfacePresentScalingCapabilitiesKHR.maxScaledImageExtent )
18983 Возвращает seed
```

<a id="sym-1950767"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 18990 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::SurfaceProtectedCapabilitiesKHR const & surfaceProtectedCapabilitiesKHR) const
```

AST · строки 18990–18997

```
18992 Объявляет — std::size_t seed = 0;
18993 Вызывает VULKAN_HPP_HASH_COMBINE( seed, surfaceProtectedCapabilitiesKHR.sType )
18994 Вызывает VULKAN_HPP_HASH_COMBINE( seed, surfaceProtectedCapabilitiesKHR.pNext )
18995 Вызывает VULKAN_HPP_HASH_COMBINE( seed, surfaceProtectedCapabilitiesKHR.supportsProtected )
18996 Возвращает seed
```

<a id="sym-1950768"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 19003 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::SwapchainCalibratedTimestampInfoEXT const & swapchainCalibratedTimestampInfoEXT) const
```

AST · строки 19003–19012

```
19005 Объявляет — std::size_t seed = 0;
19006 Вызывает VULKAN_HPP_HASH_COMBINE( seed, swapchainCalibratedTimestampInfoEXT.sType )
19007 Вызывает VULKAN_HPP_HASH_COMBINE( seed, swapchainCalibratedTimestampInfoEXT.pNext )
19008 Вызывает VULKAN_HPP_HASH_COMBINE( seed, swapchainCalibratedTimestampInfoEXT.swapchain )
19009 Вызывает VULKAN_HPP_HASH_COMBINE( seed, swapchainCalibratedTimestampInfoEXT.presentStage )
19010 Вызывает VULKAN_HPP_HASH_COMBINE( seed, swapchainCalibratedTimestampInfoEXT.timeDomainId )
19011 Возвращает seed
```

<a id="sym-1950769"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 19018 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::SwapchainCounterCreateInfoEXT const & swapchainCounterCreateInfoEXT) const
```

AST · строки 19018–19025

```
19020 Объявляет — std::size_t seed = 0;
19021 Вызывает VULKAN_HPP_HASH_COMBINE( seed, swapchainCounterCreateInfoEXT.sType )
19022 Вызывает VULKAN_HPP_HASH_COMBINE( seed, swapchainCounterCreateInfoEXT.pNext )
19023 Вызывает VULKAN_HPP_HASH_COMBINE( seed, swapchainCounterCreateInfoEXT.surfaceCounters )
19024 Возвращает seed
```

<a id="sym-1950770"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 19031 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::SwapchainCreateInfoKHR const & swapchainCreateInfoKHR) const
```

AST · строки 19031–19053

```
19033 Объявляет — std::size_t seed = 0;
19034 Вызывает VULKAN_HPP_HASH_COMBINE( seed, swapchainCreateInfoKHR.sType )
19035 Вызывает VULKAN_HPP_HASH_COMBINE( seed, swapchainCreateInfoKHR.pNext )
19036 Вызывает VULKAN_HPP_HASH_COMBINE( seed, swapchainCreateInfoKHR.flags )
19037 Вызывает VULKAN_HPP_HASH_COMBINE( seed, swapchainCreateInfoKHR.surface )
19038 Вызывает VULKAN_HPP_HASH_COMBINE( seed, swapchainCreateInfoKHR.minImageCount )
19039 Вызывает VULKAN_HPP_HASH_COMBINE( seed, swapchainCreateInfoKHR.imageFormat )
19040 Вызывает VULKAN_HPP_HASH_COMBINE( seed, swapchainCreateInfoKHR.imageColorSpace )
19041 Вызывает VULKAN_HPP_HASH_COMBINE( seed, swapchainCreateInfoKHR.imageExtent )
19042 Вызывает VULKAN_HPP_HASH_COMBINE( seed, swapchainCreateInfoKHR.imageArrayLayers )
19043 Вызывает VULKAN_HPP_HASH_COMBINE( seed, swapchainCreateInfoKHR.imageUsage )
19044 Вызывает VULKAN_HPP_HASH_COMBINE( seed, swapchainCreateInfoKHR.imageSharingMode )
19045 Вызывает VULKAN_HPP_HASH_COMBINE( seed, swapchainCreateInfoKHR.queueFamilyIndexCount )
19046 Вызывает VULKAN_HPP_HASH_COMBINE( seed, swapchainCreateInfoKHR.pQueueFamilyIndices )
19047 Вызывает VULKAN_HPP_HASH_COMBINE( seed, swapchainCreateInfoKHR.preTransform )
19048 Вызывает VULKAN_HPP_HASH_COMBINE( seed, swapchainCreateInfoKHR.compositeAlpha )
19049 Вызывает VULKAN_HPP_HASH_COMBINE( seed, swapchainCreateInfoKHR.presentMode )
19050 Вызывает VULKAN_HPP_HASH_COMBINE( seed, swapchainCreateInfoKHR.clipped )
19051 Вызывает VULKAN_HPP_HASH_COMBINE( seed, swapchainCreateInfoKHR.oldSwapchain )
19052 Возвращает seed
```

<a id="sym-1950771"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 19060 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::SwapchainDisplayNativeHdrCreateInfoAMD const & swapchainDisplayNativeHdrCreateInfoAMD) const
```

AST · строки 19060–19067

```
19062 Объявляет — std::size_t seed = 0;
19063 Вызывает VULKAN_HPP_HASH_COMBINE( seed, swapchainDisplayNativeHdrCreateInfoAMD.sType )
19064 Вызывает VULKAN_HPP_HASH_COMBINE( seed, swapchainDisplayNativeHdrCreateInfoAMD.pNext )
19065 Вызывает VULKAN_HPP_HASH_COMBINE( seed, swapchainDisplayNativeHdrCreateInfoAMD.localDimmingEnable )
19066 Возвращает seed
```

<a id="sym-1950772"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 19073 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::SwapchainLatencyCreateInfoNV const & swapchainLatencyCreateInfoNV) const
```

AST · строки 19073–19080

```
19075 Объявляет — std::size_t seed = 0;
19076 Вызывает VULKAN_HPP_HASH_COMBINE( seed, swapchainLatencyCreateInfoNV.sType )
19077 Вызывает VULKAN_HPP_HASH_COMBINE( seed, swapchainLatencyCreateInfoNV.pNext )
19078 Вызывает VULKAN_HPP_HASH_COMBINE( seed, swapchainLatencyCreateInfoNV.latencyModeEnable )
19079 Возвращает seed
```

<a id="sym-1950773"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 19086 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::SwapchainPresentBarrierCreateInfoNV const & swapchainPresentBarrierCreateInfoNV) const
```

AST · строки 19086–19093

```
19088 Объявляет — std::size_t seed = 0;
19089 Вызывает VULKAN_HPP_HASH_COMBINE( seed, swapchainPresentBarrierCreateInfoNV.sType )
19090 Вызывает VULKAN_HPP_HASH_COMBINE( seed, swapchainPresentBarrierCreateInfoNV.pNext )
19091 Вызывает VULKAN_HPP_HASH_COMBINE( seed, swapchainPresentBarrierCreateInfoNV.presentBarrierEnable )
19092 Возвращает seed
```

<a id="sym-1950774"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 19099 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::SwapchainPresentFenceInfoKHR const & swapchainPresentFenceInfoKHR) const
```

AST · строки 19099–19107

```
19101 Объявляет — std::size_t seed = 0;
19102 Вызывает VULKAN_HPP_HASH_COMBINE( seed, swapchainPresentFenceInfoKHR.sType )
19103 Вызывает VULKAN_HPP_HASH_COMBINE( seed, swapchainPresentFenceInfoKHR.pNext )
19104 Вызывает VULKAN_HPP_HASH_COMBINE( seed, swapchainPresentFenceInfoKHR.swapchainCount )
19105 Вызывает VULKAN_HPP_HASH_COMBINE( seed, swapchainPresentFenceInfoKHR.pFences )
19106 Возвращает seed
```

<a id="sym-1950775"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 19113 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::SwapchainPresentModeInfoKHR const & swapchainPresentModeInfoKHR) const
```

AST · строки 19113–19121

```
19115 Объявляет — std::size_t seed = 0;
19116 Вызывает VULKAN_HPP_HASH_COMBINE( seed, swapchainPresentModeInfoKHR.sType )
19117 Вызывает VULKAN_HPP_HASH_COMBINE( seed, swapchainPresentModeInfoKHR.pNext )
19118 Вызывает VULKAN_HPP_HASH_COMBINE( seed, swapchainPresentModeInfoKHR.swapchainCount )
19119 Вызывает VULKAN_HPP_HASH_COMBINE( seed, swapchainPresentModeInfoKHR.pPresentModes )
19120 Возвращает seed
```

<a id="sym-1950776"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 19127 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::SwapchainPresentModesCreateInfoKHR const & swapchainPresentModesCreateInfoKHR) const
```

AST · строки 19127–19135

```
19129 Объявляет — std::size_t seed = 0;
19130 Вызывает VULKAN_HPP_HASH_COMBINE( seed, swapchainPresentModesCreateInfoKHR.sType )
19131 Вызывает VULKAN_HPP_HASH_COMBINE( seed, swapchainPresentModesCreateInfoKHR.pNext )
19132 Вызывает VULKAN_HPP_HASH_COMBINE( seed, swapchainPresentModesCreateInfoKHR.presentModeCount )
19133 Вызывает VULKAN_HPP_HASH_COMBINE( seed, swapchainPresentModesCreateInfoKHR.pPresentModes )
19134 Возвращает seed
```

<a id="sym-1950777"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 19141 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::SwapchainPresentScalingCreateInfoKHR const & swapchainPresentScalingCreateInfoKHR) const
```

AST · строки 19141–19150

```
19143 Объявляет — std::size_t seed = 0;
19144 Вызывает VULKAN_HPP_HASH_COMBINE( seed, swapchainPresentScalingCreateInfoKHR.sType )
19145 Вызывает VULKAN_HPP_HASH_COMBINE( seed, swapchainPresentScalingCreateInfoKHR.pNext )
19146 Вызывает VULKAN_HPP_HASH_COMBINE( seed, swapchainPresentScalingCreateInfoKHR.scalingBehavior )
19147 Вызывает VULKAN_HPP_HASH_COMBINE( seed, swapchainPresentScalingCreateInfoKHR.presentGravityX )
19148 Вызывает VULKAN_HPP_HASH_COMBINE( seed, swapchainPresentScalingCreateInfoKHR.presentGravityY )
19149 Возвращает seed
```

<a id="sym-1950778"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 19156 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::SwapchainTimeDomainPropertiesEXT const & swapchainTimeDomainPropertiesEXT) const
```

AST · строки 19156–19165

```
19158 Объявляет — std::size_t seed = 0;
19159 Вызывает VULKAN_HPP_HASH_COMBINE( seed, swapchainTimeDomainPropertiesEXT.sType )
19160 Вызывает VULKAN_HPP_HASH_COMBINE( seed, swapchainTimeDomainPropertiesEXT.pNext )
19161 Вызывает VULKAN_HPP_HASH_COMBINE( seed, swapchainTimeDomainPropertiesEXT.timeDomainCount )
19162 Вызывает VULKAN_HPP_HASH_COMBINE( seed, swapchainTimeDomainPropertiesEXT.pTimeDomains )
19163 Вызывает VULKAN_HPP_HASH_COMBINE( seed, swapchainTimeDomainPropertiesEXT.pTimeDomainIds )
19164 Возвращает seed
```

<a id="sym-1950779"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 19171 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::SwapchainTimingPropertiesEXT const & swapchainTimingPropertiesEXT) const
```

AST · строки 19171–19179

```
19173 Объявляет — std::size_t seed = 0;
19174 Вызывает VULKAN_HPP_HASH_COMBINE( seed, swapchainTimingPropertiesEXT.sType )
19175 Вызывает VULKAN_HPP_HASH_COMBINE( seed, swapchainTimingPropertiesEXT.pNext )
19176 Вызывает VULKAN_HPP_HASH_COMBINE( seed, swapchainTimingPropertiesEXT.refreshDuration )
19177 Вызывает VULKAN_HPP_HASH_COMBINE( seed, swapchainTimingPropertiesEXT.refreshInterval )
19178 Возвращает seed
```

<a id="sym-1950780"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 19185 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::TensorCaptureDescriptorDataInfoARM const & tensorCaptureDescriptorDataInfoARM) const
```

AST · строки 19185–19192

```
19187 Объявляет — std::size_t seed = 0;
19188 Вызывает VULKAN_HPP_HASH_COMBINE( seed, tensorCaptureDescriptorDataInfoARM.sType )
19189 Вызывает VULKAN_HPP_HASH_COMBINE( seed, tensorCaptureDescriptorDataInfoARM.pNext )
19190 Вызывает VULKAN_HPP_HASH_COMBINE( seed, tensorCaptureDescriptorDataInfoARM.tensor )
19191 Возвращает seed
```

<a id="sym-1950781"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 19198 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::TensorMemoryBarrierARM const & tensorMemoryBarrierARM) const
```

AST · строки 19198–19211

```
19200 Объявляет — std::size_t seed = 0;
19201 Вызывает VULKAN_HPP_HASH_COMBINE( seed, tensorMemoryBarrierARM.sType )
19202 Вызывает VULKAN_HPP_HASH_COMBINE( seed, tensorMemoryBarrierARM.pNext )
19203 Вызывает VULKAN_HPP_HASH_COMBINE( seed, tensorMemoryBarrierARM.srcStageMask )
19204 Вызывает VULKAN_HPP_HASH_COMBINE( seed, tensorMemoryBarrierARM.srcAccessMask )
19205 Вызывает VULKAN_HPP_HASH_COMBINE( seed, tensorMemoryBarrierARM.dstStageMask )
19206 Вызывает VULKAN_HPP_HASH_COMBINE( seed, tensorMemoryBarrierARM.dstAccessMask )
19207 Вызывает VULKAN_HPP_HASH_COMBINE( seed, tensorMemoryBarrierARM.srcQueueFamilyIndex )
19208 Вызывает VULKAN_HPP_HASH_COMBINE( seed, tensorMemoryBarrierARM.dstQueueFamilyIndex )
19209 Вызывает VULKAN_HPP_HASH_COMBINE( seed, tensorMemoryBarrierARM.tensor )
19210 Возвращает seed
```

<a id="sym-1950782"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 19217 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::TensorDependencyInfoARM const & tensorDependencyInfoARM) const
```

AST · строки 19217–19225

```
19219 Объявляет — std::size_t seed = 0;
19220 Вызывает VULKAN_HPP_HASH_COMBINE( seed, tensorDependencyInfoARM.sType )
19221 Вызывает VULKAN_HPP_HASH_COMBINE( seed, tensorDependencyInfoARM.pNext )
19222 Вызывает VULKAN_HPP_HASH_COMBINE( seed, tensorDependencyInfoARM.tensorMemoryBarrierCount )
19223 Вызывает VULKAN_HPP_HASH_COMBINE( seed, tensorDependencyInfoARM.pTensorMemoryBarriers )
19224 Возвращает seed
```

<a id="sym-1950783"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 19231 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::TensorFormatPropertiesARM const & tensorFormatPropertiesARM) const
```

AST · строки 19231–19239

```
19233 Объявляет — std::size_t seed = 0;
19234 Вызывает VULKAN_HPP_HASH_COMBINE( seed, tensorFormatPropertiesARM.sType )
19235 Вызывает VULKAN_HPP_HASH_COMBINE( seed, tensorFormatPropertiesARM.pNext )
19236 Вызывает VULKAN_HPP_HASH_COMBINE( seed, tensorFormatPropertiesARM.optimalTilingTensorFeatures )
19237 Вызывает VULKAN_HPP_HASH_COMBINE( seed, tensorFormatPropertiesARM.linearTilingTensorFeatures )
19238 Возвращает seed
```

<a id="sym-1950784"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 19245 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::TensorMemoryRequirementsInfoARM const & tensorMemoryRequirementsInfoARM) const
```

AST · строки 19245–19252

```
19247 Объявляет — std::size_t seed = 0;
19248 Вызывает VULKAN_HPP_HASH_COMBINE( seed, tensorMemoryRequirementsInfoARM.sType )
19249 Вызывает VULKAN_HPP_HASH_COMBINE( seed, tensorMemoryRequirementsInfoARM.pNext )
19250 Вызывает VULKAN_HPP_HASH_COMBINE( seed, tensorMemoryRequirementsInfoARM.tensor )
19251 Возвращает seed
```

<a id="sym-1950785"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 19259 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::TensorViewCaptureDescriptorDataInfoARM const & tensorViewCaptureDescriptorDataInfoARM) const
```

AST · строки 19259–19266

```
19261 Объявляет — std::size_t seed = 0;
19262 Вызывает VULKAN_HPP_HASH_COMBINE( seed, tensorViewCaptureDescriptorDataInfoARM.sType )
19263 Вызывает VULKAN_HPP_HASH_COMBINE( seed, tensorViewCaptureDescriptorDataInfoARM.pNext )
19264 Вызывает VULKAN_HPP_HASH_COMBINE( seed, tensorViewCaptureDescriptorDataInfoARM.tensorView )
19265 Возвращает seed
```

<a id="sym-1950786"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 19272 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::TextureLODGatherFormatPropertiesAMD const & textureLODGatherFormatPropertiesAMD) const
```

AST · строки 19272–19279

```
19274 Объявляет — std::size_t seed = 0;
19275 Вызывает VULKAN_HPP_HASH_COMBINE( seed, textureLODGatherFormatPropertiesAMD.sType )
19276 Вызывает VULKAN_HPP_HASH_COMBINE( seed, textureLODGatherFormatPropertiesAMD.pNext )
19277 Вызывает VULKAN_HPP_HASH_COMBINE( seed, textureLODGatherFormatPropertiesAMD.supportsTextureGatherLODBiasAMD )
19278 Возвращает seed
```

<a id="sym-1950787"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 19285 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::TileMemoryBindInfoQCOM const & tileMemoryBindInfoQCOM) const
```

AST · строки 19285–19292

```
19287 Объявляет — std::size_t seed = 0;
19288 Вызывает VULKAN_HPP_HASH_COMBINE( seed, tileMemoryBindInfoQCOM.sType )
19289 Вызывает VULKAN_HPP_HASH_COMBINE( seed, tileMemoryBindInfoQCOM.pNext )
19290 Вызывает VULKAN_HPP_HASH_COMBINE( seed, tileMemoryBindInfoQCOM.memory )
19291 Возвращает seed
```

<a id="sym-1950788"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 19298 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::TileMemoryRequirementsQCOM const & tileMemoryRequirementsQCOM) const
```

AST · строки 19298–19306

```
19300 Объявляет — std::size_t seed = 0;
19301 Вызывает VULKAN_HPP_HASH_COMBINE( seed, tileMemoryRequirementsQCOM.sType )
19302 Вызывает VULKAN_HPP_HASH_COMBINE( seed, tileMemoryRequirementsQCOM.pNext )
19303 Вызывает VULKAN_HPP_HASH_COMBINE( seed, tileMemoryRequirementsQCOM.size )
19304 Вызывает VULKAN_HPP_HASH_COMBINE( seed, tileMemoryRequirementsQCOM.alignment )
19305 Возвращает seed
```

<a id="sym-1950789"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 19312 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::TileMemorySizeInfoQCOM const & tileMemorySizeInfoQCOM) const
```

AST · строки 19312–19319

```
19314 Объявляет — std::size_t seed = 0;
19315 Вызывает VULKAN_HPP_HASH_COMBINE( seed, tileMemorySizeInfoQCOM.sType )
19316 Вызывает VULKAN_HPP_HASH_COMBINE( seed, tileMemorySizeInfoQCOM.pNext )
19317 Вызывает VULKAN_HPP_HASH_COMBINE( seed, tileMemorySizeInfoQCOM.size )
19318 Возвращает seed
```

<a id="sym-1950790"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 19325 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::TilePropertiesQCOM const & tilePropertiesQCOM) const
```

AST · строки 19325–19334

```
19327 Объявляет — std::size_t seed = 0;
19328 Вызывает VULKAN_HPP_HASH_COMBINE( seed, tilePropertiesQCOM.sType )
19329 Вызывает VULKAN_HPP_HASH_COMBINE( seed, tilePropertiesQCOM.pNext )
19330 Вызывает VULKAN_HPP_HASH_COMBINE( seed, tilePropertiesQCOM.tileSize )
19331 Вызывает VULKAN_HPP_HASH_COMBINE( seed, tilePropertiesQCOM.apronSize )
19332 Вызывает VULKAN_HPP_HASH_COMBINE( seed, tilePropertiesQCOM.origin )
19333 Возвращает seed
```

<a id="sym-1950791"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 19340 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::TimelineSemaphoreSubmitInfo const & timelineSemaphoreSubmitInfo) const
```

AST · строки 19340–19350

```
19342 Объявляет — std::size_t seed = 0;
19343 Вызывает VULKAN_HPP_HASH_COMBINE( seed, timelineSemaphoreSubmitInfo.sType )
19344 Вызывает VULKAN_HPP_HASH_COMBINE( seed, timelineSemaphoreSubmitInfo.pNext )
19345 Вызывает VULKAN_HPP_HASH_COMBINE( seed, timelineSemaphoreSubmitInfo.waitSemaphoreValueCount )
19346 Вызывает VULKAN_HPP_HASH_COMBINE( seed, timelineSemaphoreSubmitInfo.pWaitSemaphoreValues )
19347 Вызывает VULKAN_HPP_HASH_COMBINE( seed, timelineSemaphoreSubmitInfo.signalSemaphoreValueCount )
19348 Вызывает VULKAN_HPP_HASH_COMBINE( seed, timelineSemaphoreSubmitInfo.pSignalSemaphoreValues )
19349 Возвращает seed
```

<a id="sym-1950792"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 19356 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommand2KHR const & traceRaysIndirectCommand2KHR) const
```

AST · строки 19356–19374

```
19358 Объявляет — std::size_t seed = 0;
19359 Вызывает VULKAN_HPP_HASH_COMBINE( seed, traceRaysIndirectCommand2KHR.raygenShaderRecordAddress )
19360 Вызывает VULKAN_HPP_HASH_COMBINE( seed, traceRaysIndirectCommand2KHR.raygenShaderRecordSize )
19361 Вызывает VULKAN_HPP_HASH_COMBINE( seed, traceRaysIndirectCommand2KHR.missShaderBindingTableAddress )
19362 Вызывает VULKAN_HPP_HASH_COMBINE( seed, traceRaysIndirectCommand2KHR.missShaderBindingTableSize )
19363 Вызывает VULKAN_HPP_HASH_COMBINE( seed, traceRaysIndirectCommand2KHR.missShaderBindingTableStride )
19364 Вызывает VULKAN_HPP_HASH_COMBINE( seed, traceRaysIndirectCommand2KHR.hitShaderBindingTableAddress )
19365 Вызывает VULKAN_HPP_HASH_COMBINE( seed, traceRaysIndirectCommand2KHR.hitShaderBindingTableSize )
19366 Вызывает VULKAN_HPP_HASH_COMBINE( seed, traceRaysIndirectCommand2KHR.hitShaderBindingTableStride )
19367 Вызывает VULKAN_HPP_HASH_COMBINE( seed, traceRaysIndirectCommand2KHR.callableShaderBindingTableAddress )
19368 Вызывает VULKAN_HPP_HASH_COMBINE( seed, traceRaysIndirectCommand2KHR.callableShaderBindingTableSize )
19369 Вызывает VULKAN_HPP_HASH_COMBINE( seed, traceRaysIndirectCommand2KHR.callableShaderBindingTableStride )
19370 Вызывает VULKAN_HPP_HASH_COMBINE( seed, traceRaysIndirectCommand2KHR.width )
19371 Вызывает VULKAN_HPP_HASH_COMBINE( seed, traceRaysIndirectCommand2KHR.height )
19372 Вызывает VULKAN_HPP_HASH_COMBINE( seed, traceRaysIndirectCommand2KHR.depth )
19373 Возвращает seed
```

<a id="sym-1950793"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 19380 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::TraceRaysIndirectCommandKHR const & traceRaysIndirectCommandKHR) const
```

AST · строки 19380–19387

```
19382 Объявляет — std::size_t seed = 0;
19383 Вызывает VULKAN_HPP_HASH_COMBINE( seed, traceRaysIndirectCommandKHR.width )
19384 Вызывает VULKAN_HPP_HASH_COMBINE( seed, traceRaysIndirectCommandKHR.height )
19385 Вызывает VULKAN_HPP_HASH_COMBINE( seed, traceRaysIndirectCommandKHR.depth )
19386 Возвращает seed
```

<a id="sym-1950794"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 19393 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::ValidationCacheCreateInfoEXT const & validationCacheCreateInfoEXT) const
```

AST · строки 19393–19402

```
19395 Объявляет — std::size_t seed = 0;
19396 Вызывает VULKAN_HPP_HASH_COMBINE( seed, validationCacheCreateInfoEXT.sType )
19397 Вызывает VULKAN_HPP_HASH_COMBINE( seed, validationCacheCreateInfoEXT.pNext )
19398 Вызывает VULKAN_HPP_HASH_COMBINE( seed, validationCacheCreateInfoEXT.flags )
19399 Вызывает VULKAN_HPP_HASH_COMBINE( seed, validationCacheCreateInfoEXT.initialDataSize )
19400 Вызывает VULKAN_HPP_HASH_COMBINE( seed, validationCacheCreateInfoEXT.pInitialData )
19401 Возвращает seed
```

<a id="sym-1950795"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 19408 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::ValidationFeaturesEXT const & validationFeaturesEXT) const
```

AST · строки 19408–19418

```
19410 Объявляет — std::size_t seed = 0;
19411 Вызывает VULKAN_HPP_HASH_COMBINE( seed, validationFeaturesEXT.sType )
19412 Вызывает VULKAN_HPP_HASH_COMBINE( seed, validationFeaturesEXT.pNext )
19413 Вызывает VULKAN_HPP_HASH_COMBINE( seed, validationFeaturesEXT.enabledValidationFeatureCount )
19414 Вызывает VULKAN_HPP_HASH_COMBINE( seed, validationFeaturesEXT.pEnabledValidationFeatures )
19415 Вызывает VULKAN_HPP_HASH_COMBINE( seed, validationFeaturesEXT.disabledValidationFeatureCount )
19416 Вызывает VULKAN_HPP_HASH_COMBINE( seed, validationFeaturesEXT.pDisabledValidationFeatures )
19417 Возвращает seed
```

<a id="sym-1950796"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 19424 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::ValidationFlagsEXT const & validationFlagsEXT) const
```

AST · строки 19424–19432

```
19426 Объявляет — std::size_t seed = 0;
19427 Вызывает VULKAN_HPP_HASH_COMBINE( seed, validationFlagsEXT.sType )
19428 Вызывает VULKAN_HPP_HASH_COMBINE( seed, validationFlagsEXT.pNext )
19429 Вызывает VULKAN_HPP_HASH_COMBINE( seed, validationFlagsEXT.disabledValidationCheckCount )
19430 Вызывает VULKAN_HPP_HASH_COMBINE( seed, validationFlagsEXT.pDisabledValidationChecks )
19431 Возвращает seed
```

<a id="sym-1950797"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 19438 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::VertexInputAttributeDescription2EXT const & vertexInputAttributeDescription2EXT) const
```

AST · строки 19438–19448

```
19440 Объявляет — std::size_t seed = 0;
19441 Вызывает VULKAN_HPP_HASH_COMBINE( seed, vertexInputAttributeDescription2EXT.sType )
19442 Вызывает VULKAN_HPP_HASH_COMBINE( seed, vertexInputAttributeDescription2EXT.pNext )
19443 Вызывает VULKAN_HPP_HASH_COMBINE( seed, vertexInputAttributeDescription2EXT.location )
19444 Вызывает VULKAN_HPP_HASH_COMBINE( seed, vertexInputAttributeDescription2EXT.binding )
19445 Вызывает VULKAN_HPP_HASH_COMBINE( seed, vertexInputAttributeDescription2EXT.format )
19446 Вызывает VULKAN_HPP_HASH_COMBINE( seed, vertexInputAttributeDescription2EXT.offset )
19447 Возвращает seed
```

<a id="sym-1950798"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 19454 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::VertexInputBindingDescription2EXT const & vertexInputBindingDescription2EXT) const
```

AST · строки 19454–19464

```
19456 Объявляет — std::size_t seed = 0;
19457 Вызывает VULKAN_HPP_HASH_COMBINE( seed, vertexInputBindingDescription2EXT.sType )
19458 Вызывает VULKAN_HPP_HASH_COMBINE( seed, vertexInputBindingDescription2EXT.pNext )
19459 Вызывает VULKAN_HPP_HASH_COMBINE( seed, vertexInputBindingDescription2EXT.binding )
19460 Вызывает VULKAN_HPP_HASH_COMBINE( seed, vertexInputBindingDescription2EXT.stride )
19461 Вызывает VULKAN_HPP_HASH_COMBINE( seed, vertexInputBindingDescription2EXT.inputRate )
19462 Вызывает VULKAN_HPP_HASH_COMBINE( seed, vertexInputBindingDescription2EXT.divisor )
19463 Возвращает seed
```

<a id="sym-1950799"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 19471 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::ViSurfaceCreateInfoNN const & viSurfaceCreateInfoNN) const
```

AST · строки 19471–19479

```
19473 Объявляет — std::size_t seed = 0;
19474 Вызывает VULKAN_HPP_HASH_COMBINE( seed, viSurfaceCreateInfoNN.sType )
19475 Вызывает VULKAN_HPP_HASH_COMBINE( seed, viSurfaceCreateInfoNN.pNext )
19476 Вызывает VULKAN_HPP_HASH_COMBINE( seed, viSurfaceCreateInfoNN.flags )
19477 Вызывает VULKAN_HPP_HASH_COMBINE( seed, viSurfaceCreateInfoNN.window )
19478 Возвращает seed
```

<a id="sym-1950800"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 19486 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::VideoPictureResourceInfoKHR const & videoPictureResourceInfoKHR) const
```

AST · строки 19486–19496

```
19488 Объявляет — std::size_t seed = 0;
19489 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoPictureResourceInfoKHR.sType )
19490 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoPictureResourceInfoKHR.pNext )
19491 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoPictureResourceInfoKHR.codedOffset )
19492 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoPictureResourceInfoKHR.codedExtent )
19493 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoPictureResourceInfoKHR.baseArrayLayer )
19494 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoPictureResourceInfoKHR.imageViewBinding )
19495 Возвращает seed
```

<a id="sym-1950801"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 19502 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::VideoReferenceSlotInfoKHR const & videoReferenceSlotInfoKHR) const
```

AST · строки 19502–19510

```
19504 Объявляет — std::size_t seed = 0;
19505 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoReferenceSlotInfoKHR.sType )
19506 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoReferenceSlotInfoKHR.pNext )
19507 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoReferenceSlotInfoKHR.slotIndex )
19508 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoReferenceSlotInfoKHR.pPictureResource )
19509 Возвращает seed
```

<a id="sym-1950802"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 19516 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::VideoBeginCodingInfoKHR const & videoBeginCodingInfoKHR) const
```

AST · строки 19516–19527

```
19518 Объявляет — std::size_t seed = 0;
19519 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoBeginCodingInfoKHR.sType )
19520 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoBeginCodingInfoKHR.pNext )
19521 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoBeginCodingInfoKHR.flags )
19522 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoBeginCodingInfoKHR.videoSession )
19523 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoBeginCodingInfoKHR.videoSessionParameters )
19524 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoBeginCodingInfoKHR.referenceSlotCount )
19525 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoBeginCodingInfoKHR.pReferenceSlots )
19526 Возвращает seed
```

<a id="sym-1950803"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 19533 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::VideoCapabilitiesKHR const & videoCapabilitiesKHR) const
```

AST · строки 19533–19548

```
19535 Объявляет — std::size_t seed = 0;
19536 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoCapabilitiesKHR.sType )
19537 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoCapabilitiesKHR.pNext )
19538 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoCapabilitiesKHR.flags )
19539 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoCapabilitiesKHR.minBitstreamBufferOffsetAlignment )
19540 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoCapabilitiesKHR.minBitstreamBufferSizeAlignment )
19541 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoCapabilitiesKHR.pictureAccessGranularity )
19542 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoCapabilitiesKHR.minCodedExtent )
19543 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoCapabilitiesKHR.maxCodedExtent )
19544 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoCapabilitiesKHR.maxDpbSlots )
19545 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoCapabilitiesKHR.maxActiveReferencePictures )
19546 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoCapabilitiesKHR.stdHeaderVersion )
19547 Возвращает seed
```

<a id="sym-1950804"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 19554 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::VideoCodingControlInfoKHR const & videoCodingControlInfoKHR) const
```

AST · строки 19554–19561

```
19556 Объявляет — std::size_t seed = 0;
19557 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoCodingControlInfoKHR.sType )
19558 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoCodingControlInfoKHR.pNext )
19559 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoCodingControlInfoKHR.flags )
19560 Возвращает seed
```

<a id="sym-1950805"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 19567 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::VideoDecodeAV1CapabilitiesKHR const & videoDecodeAV1CapabilitiesKHR) const
```

AST · строки 19567–19574

```
19569 Объявляет — std::size_t seed = 0;
19570 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeAV1CapabilitiesKHR.sType )
19571 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeAV1CapabilitiesKHR.pNext )
19572 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeAV1CapabilitiesKHR.maxLevel )
19573 Возвращает seed
```

<a id="sym-1950806"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 19580 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::VideoDecodeAV1DpbSlotInfoKHR const & videoDecodeAV1DpbSlotInfoKHR) const
```

AST · строки 19580–19587

```
19582 Объявляет — std::size_t seed = 0;
19583 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeAV1DpbSlotInfoKHR.sType )
19584 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeAV1DpbSlotInfoKHR.pNext )
19585 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeAV1DpbSlotInfoKHR.pStdReferenceInfo )
19586 Возвращает seed
```

<a id="sym-1950807"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 19593 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::VideoDecodeAV1InlineSessionParametersInfoKHR const & videoDecodeAV1InlineSessionParametersInfoKHR) const
```

AST · строки 19593–19601

```
19596 Объявляет — std::size_t seed = 0;
19597 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeAV1InlineSessionParametersInfoKHR.sType )
19598 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeAV1InlineSessionParametersInfoKHR.pNext )
19599 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeAV1InlineSessionParametersInfoKHR.pStdSequenceHeader )
19600 Возвращает seed
```

<a id="sym-1950808"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 19607 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::VideoDecodeAV1PictureInfoKHR const & videoDecodeAV1PictureInfoKHR) const
```

AST · строки 19607–19622

```
19609 Объявляет — std::size_t seed = 0;
19610 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeAV1PictureInfoKHR.sType )
19611 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeAV1PictureInfoKHR.pNext )
19612 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeAV1PictureInfoKHR.pStdPictureInfo )
19613 Цикл — for ( size_t i = 0; i < VK_MAX_VIDEO_AV1_REFERENCES_PER_FRAME_KHR; ++i )
19615   Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeAV1PictureInfoKHR.referenceNameSlotIndices[i] )
19617 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeAV1PictureInfoKHR.frameHeaderOffset )
19618 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeAV1PictureInfoKHR.tileCount )
19619 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeAV1PictureInfoKHR.pTileOffsets )
19620 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeAV1PictureInfoKHR.pTileSizes )
19621 Возвращает seed
```

<a id="sym-1950809"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 19628 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::VideoDecodeAV1ProfileInfoKHR const & videoDecodeAV1ProfileInfoKHR) const
```

AST · строки 19628–19636

```
19630 Объявляет — std::size_t seed = 0;
19631 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeAV1ProfileInfoKHR.sType )
19632 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeAV1ProfileInfoKHR.pNext )
19633 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeAV1ProfileInfoKHR.stdProfile )
19634 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeAV1ProfileInfoKHR.filmGrainSupport )
19635 Возвращает seed
```

<a id="sym-1950810"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 19642 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::VideoDecodeAV1SessionParametersCreateInfoKHR const & videoDecodeAV1SessionParametersCreateInfoKHR) const
```

AST · строки 19642–19650

```
19645 Объявляет — std::size_t seed = 0;
19646 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeAV1SessionParametersCreateInfoKHR.sType )
19647 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeAV1SessionParametersCreateInfoKHR.pNext )
19648 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeAV1SessionParametersCreateInfoKHR.pStdSequenceHeader )
19649 Возвращает seed
```

<a id="sym-1950811"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 19656 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::VideoDecodeCapabilitiesKHR const & videoDecodeCapabilitiesKHR) const
```

AST · строки 19656–19663

```
19658 Объявляет — std::size_t seed = 0;
19659 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeCapabilitiesKHR.sType )
19660 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeCapabilitiesKHR.pNext )
19661 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeCapabilitiesKHR.flags )
19662 Возвращает seed
```

<a id="sym-1950812"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 19669 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::VideoDecodeH264CapabilitiesKHR const & videoDecodeH264CapabilitiesKHR) const
```

AST · строки 19669–19677

```
19671 Объявляет — std::size_t seed = 0;
19672 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeH264CapabilitiesKHR.sType )
19673 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeH264CapabilitiesKHR.pNext )
19674 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeH264CapabilitiesKHR.maxLevelIdc )
19675 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeH264CapabilitiesKHR.fieldOffsetGranularity )
19676 Возвращает seed
```

<a id="sym-1950813"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 19683 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::VideoDecodeH264DpbSlotInfoKHR const & videoDecodeH264DpbSlotInfoKHR) const
```

AST · строки 19683–19690

```
19685 Объявляет — std::size_t seed = 0;
19686 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeH264DpbSlotInfoKHR.sType )
19687 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeH264DpbSlotInfoKHR.pNext )
19688 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeH264DpbSlotInfoKHR.pStdReferenceInfo )
19689 Возвращает seed
```

<a id="sym-1950814"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 19696 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::VideoDecodeH264InlineSessionParametersInfoKHR const & videoDecodeH264InlineSessionParametersInfoKHR) const
```

AST · строки 19696–19705

```
19699 Объявляет — std::size_t seed = 0;
19700 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeH264InlineSessionParametersInfoKHR.sType )
19701 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeH264InlineSessionParametersInfoKHR.pNext )
19702 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeH264InlineSessionParametersInfoKHR.pStdSPS )
19703 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeH264InlineSessionParametersInfoKHR.pStdPPS )
19704 Возвращает seed
```

<a id="sym-1950815"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 19711 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::VideoDecodeH264PictureInfoKHR const & videoDecodeH264PictureInfoKHR) const
```

AST · строки 19711–19720

```
19713 Объявляет — std::size_t seed = 0;
19714 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeH264PictureInfoKHR.sType )
19715 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeH264PictureInfoKHR.pNext )
19716 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeH264PictureInfoKHR.pStdPictureInfo )
19717 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeH264PictureInfoKHR.sliceCount )
19718 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeH264PictureInfoKHR.pSliceOffsets )
19719 Возвращает seed
```

<a id="sym-1950816"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 19726 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::VideoDecodeH264ProfileInfoKHR const & videoDecodeH264ProfileInfoKHR) const
```

AST · строки 19726–19734

```
19728 Объявляет — std::size_t seed = 0;
19729 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeH264ProfileInfoKHR.sType )
19730 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeH264ProfileInfoKHR.pNext )
19731 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeH264ProfileInfoKHR.stdProfileIdc )
19732 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeH264ProfileInfoKHR.pictureLayout )
19733 Возвращает seed
```

<a id="sym-1950817"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 19740 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::VideoDecodeH264SessionParametersAddInfoKHR const & videoDecodeH264SessionParametersAddInfoKHR) const
```

AST · строки 19740–19751

```
19743 Объявляет — std::size_t seed = 0;
19744 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeH264SessionParametersAddInfoKHR.sType )
19745 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeH264SessionParametersAddInfoKHR.pNext )
19746 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeH264SessionParametersAddInfoKHR.stdSPSCount )
19747 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeH264SessionParametersAddInfoKHR.pStdSPSs )
19748 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeH264SessionParametersAddInfoKHR.stdPPSCount )
19749 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeH264SessionParametersAddInfoKHR.pStdPPSs )
19750 Возвращает seed
```

<a id="sym-1950818"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 19757 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::VideoDecodeH264SessionParametersCreateInfoKHR const & videoDecodeH264SessionParametersCreateInfoKHR) const
```

AST · строки 19757–19767

```
19760 Объявляет — std::size_t seed = 0;
19761 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeH264SessionParametersCreateInfoKHR.sType )
19762 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeH264SessionParametersCreateInfoKHR.pNext )
19763 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeH264SessionParametersCreateInfoKHR.maxStdSPSCount )
19764 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeH264SessionParametersCreateInfoKHR.maxStdPPSCount )
19765 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeH264SessionParametersCreateInfoKHR.pParametersAddInfo )
19766 Возвращает seed
```

<a id="sym-1950819"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 19773 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::VideoDecodeH265CapabilitiesKHR const & videoDecodeH265CapabilitiesKHR) const
```

AST · строки 19773–19780

```
19775 Объявляет — std::size_t seed = 0;
19776 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeH265CapabilitiesKHR.sType )
19777 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeH265CapabilitiesKHR.pNext )
19778 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeH265CapabilitiesKHR.maxLevelIdc )
19779 Возвращает seed
```

<a id="sym-1950820"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 19786 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::VideoDecodeH265DpbSlotInfoKHR const & videoDecodeH265DpbSlotInfoKHR) const
```

AST · строки 19786–19793

```
19788 Объявляет — std::size_t seed = 0;
19789 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeH265DpbSlotInfoKHR.sType )
19790 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeH265DpbSlotInfoKHR.pNext )
19791 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeH265DpbSlotInfoKHR.pStdReferenceInfo )
19792 Возвращает seed
```

<a id="sym-1950821"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 19799 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::VideoDecodeH265InlineSessionParametersInfoKHR const & videoDecodeH265InlineSessionParametersInfoKHR) const
```

AST · строки 19799–19809

```
19802 Объявляет — std::size_t seed = 0;
19803 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeH265InlineSessionParametersInfoKHR.sType )
19804 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeH265InlineSessionParametersInfoKHR.pNext )
19805 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeH265InlineSessionParametersInfoKHR.pStdVPS )
19806 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeH265InlineSessionParametersInfoKHR.pStdSPS )
19807 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeH265InlineSessionParametersInfoKHR.pStdPPS )
19808 Возвращает seed
```

<a id="sym-1950822"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 19815 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::VideoDecodeH265PictureInfoKHR const & videoDecodeH265PictureInfoKHR) const
```

AST · строки 19815–19824

```
19817 Объявляет — std::size_t seed = 0;
19818 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeH265PictureInfoKHR.sType )
19819 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeH265PictureInfoKHR.pNext )
19820 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeH265PictureInfoKHR.pStdPictureInfo )
19821 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeH265PictureInfoKHR.sliceSegmentCount )
19822 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeH265PictureInfoKHR.pSliceSegmentOffsets )
19823 Возвращает seed
```

<a id="sym-1950823"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 19830 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::VideoDecodeH265ProfileInfoKHR const & videoDecodeH265ProfileInfoKHR) const
```

AST · строки 19830–19837

```
19832 Объявляет — std::size_t seed = 0;
19833 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeH265ProfileInfoKHR.sType )
19834 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeH265ProfileInfoKHR.pNext )
19835 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeH265ProfileInfoKHR.stdProfileIdc )
19836 Возвращает seed
```

<a id="sym-1950824"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 19843 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::VideoDecodeH265SessionParametersAddInfoKHR const & videoDecodeH265SessionParametersAddInfoKHR) const
```

AST · строки 19843–19856

```
19846 Объявляет — std::size_t seed = 0;
19847 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeH265SessionParametersAddInfoKHR.sType )
19848 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeH265SessionParametersAddInfoKHR.pNext )
19849 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeH265SessionParametersAddInfoKHR.stdVPSCount )
19850 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeH265SessionParametersAddInfoKHR.pStdVPSs )
19851 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeH265SessionParametersAddInfoKHR.stdSPSCount )
19852 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeH265SessionParametersAddInfoKHR.pStdSPSs )
19853 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeH265SessionParametersAddInfoKHR.stdPPSCount )
19854 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeH265SessionParametersAddInfoKHR.pStdPPSs )
19855 Возвращает seed
```

<a id="sym-1950825"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 19862 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::VideoDecodeH265SessionParametersCreateInfoKHR const & videoDecodeH265SessionParametersCreateInfoKHR) const
```

AST · строки 19862–19873

```
19865 Объявляет — std::size_t seed = 0;
19866 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeH265SessionParametersCreateInfoKHR.sType )
19867 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeH265SessionParametersCreateInfoKHR.pNext )
19868 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeH265SessionParametersCreateInfoKHR.maxStdVPSCount )
19869 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeH265SessionParametersCreateInfoKHR.maxStdSPSCount )
19870 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeH265SessionParametersCreateInfoKHR.maxStdPPSCount )
19871 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeH265SessionParametersCreateInfoKHR.pParametersAddInfo )
19872 Возвращает seed
```

<a id="sym-1950826"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 19879 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::VideoDecodeInfoKHR const & videoDecodeInfoKHR) const
```

AST · строки 19879–19893

```
19881 Объявляет — std::size_t seed = 0;
19882 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeInfoKHR.sType )
19883 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeInfoKHR.pNext )
19884 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeInfoKHR.flags )
19885 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeInfoKHR.srcBuffer )
19886 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeInfoKHR.srcBufferOffset )
19887 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeInfoKHR.srcBufferRange )
19888 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeInfoKHR.dstPictureResource )
19889 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeInfoKHR.pSetupReferenceSlot )
19890 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeInfoKHR.referenceSlotCount )
19891 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeInfoKHR.pReferenceSlots )
19892 Возвращает seed
```

<a id="sym-1950827"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 19899 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::VideoDecodeUsageInfoKHR const & videoDecodeUsageInfoKHR) const
```

AST · строки 19899–19906

```
19901 Объявляет — std::size_t seed = 0;
19902 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeUsageInfoKHR.sType )
19903 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeUsageInfoKHR.pNext )
19904 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeUsageInfoKHR.videoUsageHints )
19905 Возвращает seed
```

<a id="sym-1950828"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 19912 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::VideoDecodeVP9CapabilitiesKHR const & videoDecodeVP9CapabilitiesKHR) const
```

AST · строки 19912–19919

```
19914 Объявляет — std::size_t seed = 0;
19915 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeVP9CapabilitiesKHR.sType )
19916 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeVP9CapabilitiesKHR.pNext )
19917 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeVP9CapabilitiesKHR.maxLevel )
19918 Возвращает seed
```

<a id="sym-1950829"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 19925 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::VideoDecodeVP9PictureInfoKHR const & videoDecodeVP9PictureInfoKHR) const
```

AST · строки 19925–19939

```
19927 Объявляет — std::size_t seed = 0;
19928 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeVP9PictureInfoKHR.sType )
19929 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeVP9PictureInfoKHR.pNext )
19930 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeVP9PictureInfoKHR.pStdPictureInfo )
19931 Цикл — for ( size_t i = 0; i < VK_MAX_VIDEO_VP9_REFERENCES_PER_FRAME_KHR; ++i )
19933   Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeVP9PictureInfoKHR.referenceNameSlotIndices[i] )
19935 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeVP9PictureInfoKHR.uncompressedHeaderOffset )
19936 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeVP9PictureInfoKHR.compressedHeaderOffset )
19937 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeVP9PictureInfoKHR.tilesOffset )
19938 Возвращает seed
```

<a id="sym-1950830"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 19945 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::VideoDecodeVP9ProfileInfoKHR const & videoDecodeVP9ProfileInfoKHR) const
```

AST · строки 19945–19952

```
19947 Объявляет — std::size_t seed = 0;
19948 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeVP9ProfileInfoKHR.sType )
19949 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeVP9ProfileInfoKHR.pNext )
19950 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoDecodeVP9ProfileInfoKHR.stdProfile )
19951 Возвращает seed
```

<a id="sym-1950831"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 19958 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::VideoEncodeAV1CapabilitiesKHR const & videoEncodeAV1CapabilitiesKHR) const
```

AST · строки 19958–19988

```
19960 Объявляет — std::size_t seed = 0;
19961 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeAV1CapabilitiesKHR.sType )
19962 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeAV1CapabilitiesKHR.pNext )
19963 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeAV1CapabilitiesKHR.flags )
19964 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeAV1CapabilitiesKHR.maxLevel )
19965 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeAV1CapabilitiesKHR.codedPictureAlignment )
19966 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeAV1CapabilitiesKHR.maxTiles )
19967 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeAV1CapabilitiesKHR.minTileSize )
19968 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeAV1CapabilitiesKHR.maxTileSize )
19969 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeAV1CapabilitiesKHR.superblockSizes )
19970 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeAV1CapabilitiesKHR.maxSingleReferenceCount )
19971 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeAV1CapabilitiesKHR.singleReferenceNameMask )
19972 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeAV1CapabilitiesKHR.maxUnidirectionalCompoundReferenceCount )
19973 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeAV1CapabilitiesKHR.maxUnidirectionalCompoundGroup1ReferenceCount )
19974 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeAV1CapabilitiesKHR.unidirectionalCompoundReferenceNameMask )
19975 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeAV1CapabilitiesKHR.maxBidirectionalCompoundReferenceCount )
19976 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeAV1CapabilitiesKHR.maxBidirectionalCompoundGroup1ReferenceCount )
19977 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeAV1CapabilitiesKHR.maxBidirectionalCompoundGroup2ReferenceCount )
19978 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeAV1CapabilitiesKHR.bidirectionalCompoundReferenceNameMask )
19979 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeAV1CapabilitiesKHR.maxTemporalLayerCount )
19980 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeAV1CapabilitiesKHR.maxSpatialLayerCount )
19981 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeAV1CapabilitiesKHR.maxOperatingPoints )
19982 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeAV1CapabilitiesKHR.minQIndex )
19983 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeAV1CapabilitiesKHR.maxQIndex )
19984 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeAV1CapabilitiesKHR.prefersGopRemainingFrames )
19985 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeAV1CapabilitiesKHR.requiresGopRemainingFrames )
19986 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeAV1CapabilitiesKHR.stdSyntaxFlags )
19987 Возвращает seed
```

<a id="sym-1950832"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 19994 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::VideoEncodeAV1DpbSlotInfoKHR const & videoEncodeAV1DpbSlotInfoKHR) const
```

AST · строки 19994–20001

```
19996 Объявляет — std::size_t seed = 0;
19997 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeAV1DpbSlotInfoKHR.sType )
19998 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeAV1DpbSlotInfoKHR.pNext )
19999 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeAV1DpbSlotInfoKHR.pStdReferenceInfo )
20000 Возвращает seed
```

<a id="sym-1950833"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 20007 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::VideoEncodeAV1FrameSizeKHR const & videoEncodeAV1FrameSizeKHR) const
```

AST · строки 20007–20014

```
20009 Объявляет — std::size_t seed = 0;
20010 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeAV1FrameSizeKHR.intraFrameSize )
20011 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeAV1FrameSizeKHR.predictiveFrameSize )
20012 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeAV1FrameSizeKHR.bipredictiveFrameSize )
20013 Возвращает seed
```

<a id="sym-1950834"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 20021 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::VideoEncodeAV1GopRemainingFrameInfoKHR const & videoEncodeAV1GopRemainingFrameInfoKHR) const
```

AST · строки 20021–20031

```
20023 Объявляет — std::size_t seed = 0;
20024 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeAV1GopRemainingFrameInfoKHR.sType )
20025 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeAV1GopRemainingFrameInfoKHR.pNext )
20026 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeAV1GopRemainingFrameInfoKHR.useGopRemainingFrames )
20027 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeAV1GopRemainingFrameInfoKHR.gopRemainingIntra )
20028 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeAV1GopRemainingFrameInfoKHR.gopRemainingPredictive )
20029 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeAV1GopRemainingFrameInfoKHR.gopRemainingBipredictive )
20030 Возвращает seed
```

<a id="sym-1950835"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 20037 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::VideoEncodeAV1PictureInfoKHR const & videoEncodeAV1PictureInfoKHR) const
```

AST · строки 20037–20053

```
20039 Объявляет — std::size_t seed = 0;
20040 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeAV1PictureInfoKHR.sType )
20041 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeAV1PictureInfoKHR.pNext )
20042 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeAV1PictureInfoKHR.predictionMode )
20043 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeAV1PictureInfoKHR.rateControlGroup )
20044 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeAV1PictureInfoKHR.constantQIndex )
20045 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeAV1PictureInfoKHR.pStdPictureInfo )
20046 Цикл — for ( size_t i = 0; i < VK_MAX_VIDEO_AV1_REFERENCES_PER_FRAME_KHR; ++i )
20048   Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeAV1PictureInfoKHR.referenceNameSlotIndices[i] )
20050 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeAV1PictureInfoKHR.primaryReferenceCdfOnly )
20051 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeAV1PictureInfoKHR.generateObuExtensionHeader )
20052 Возвращает seed
```

<a id="sym-1950836"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 20059 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::VideoEncodeAV1ProfileInfoKHR const & videoEncodeAV1ProfileInfoKHR) const
```

AST · строки 20059–20066

```
20061 Объявляет — std::size_t seed = 0;
20062 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeAV1ProfileInfoKHR.sType )
20063 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeAV1ProfileInfoKHR.pNext )
20064 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeAV1ProfileInfoKHR.stdProfile )
20065 Возвращает seed
```

<a id="sym-1950837"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 20072 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::VideoEncodeAV1QIndexKHR const & videoEncodeAV1QIndexKHR) const
```

AST · строки 20072–20079

```
20074 Объявляет — std::size_t seed = 0;
20075 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeAV1QIndexKHR.intraQIndex )
20076 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeAV1QIndexKHR.predictiveQIndex )
20077 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeAV1QIndexKHR.bipredictiveQIndex )
20078 Возвращает seed
```

<a id="sym-1950838"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 20086 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::VideoEncodeAV1QualityLevelPropertiesKHR const & videoEncodeAV1QualityLevelPropertiesKHR) const
```

AST · строки 20086–20107

```
20088 Объявляет — std::size_t seed = 0;
20089 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeAV1QualityLevelPropertiesKHR.sType )
20090 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeAV1QualityLevelPropertiesKHR.pNext )
20091 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeAV1QualityLevelPropertiesKHR.preferredRateControlFlags )
20092 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeAV1QualityLevelPropertiesKHR.preferredGopFrameCount )
20093 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeAV1QualityLevelPropertiesKHR.preferredKeyFramePeriod )
20094 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeAV1QualityLevelPropertiesKHR.preferredConsecutiveBipredictiveFrameCount )
20095 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeAV1QualityLevelPropertiesKHR.preferredTemporalLayerCount )
20096 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeAV1QualityLevelPropertiesKHR.preferredConstantQIndex )
20097 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeAV1QualityLevelPropertiesKHR.preferredMaxSingleReferenceCount )
20098 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeAV1QualityLevelPropertiesKHR.preferredSingleReferenceNameMask )
20099 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeAV1QualityLevelPropertiesKHR.preferredMaxUnidirectionalCompoundReferenceCount )
20100 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeAV1QualityLevelPropertiesKHR.preferredMaxUnidirectionalCompoundGroup1ReferenceCount )
20101 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeAV1QualityLevelPropertiesKHR.preferredUnidirectionalCompoundReferenceNameMask )
20102 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeAV1QualityLevelPropertiesKHR.preferredMaxBidirectionalCompoundReferenceCount )
20103 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeAV1QualityLevelPropertiesKHR.preferredMaxBidirectionalCompoundGroup1ReferenceCount )
20104 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeAV1QualityLevelPropertiesKHR.preferredMaxBidirectionalCompoundGroup2ReferenceCount )
20105 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeAV1QualityLevelPropertiesKHR.preferredBidirectionalCompoundReferenceNameMask )
20106 Возвращает seed
```

<a id="sym-1950839"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 20113 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::VideoEncodeAV1QuantizationMapCapabilitiesKHR const & videoEncodeAV1QuantizationMapCapabilitiesKHR) const
```

AST · строки 20113–20122

```
20116 Объявляет — std::size_t seed = 0;
20117 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeAV1QuantizationMapCapabilitiesKHR.sType )
20118 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeAV1QuantizationMapCapabilitiesKHR.pNext )
20119 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeAV1QuantizationMapCapabilitiesKHR.minQIndexDelta )
20120 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeAV1QuantizationMapCapabilitiesKHR.maxQIndexDelta )
20121 Возвращает seed
```

<a id="sym-1950840"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 20128 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::VideoEncodeAV1RateControlInfoKHR const & videoEncodeAV1RateControlInfoKHR) const
```

AST · строки 20128–20139

```
20130 Объявляет — std::size_t seed = 0;
20131 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeAV1RateControlInfoKHR.sType )
20132 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeAV1RateControlInfoKHR.pNext )
20133 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeAV1RateControlInfoKHR.flags )
20134 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeAV1RateControlInfoKHR.gopFrameCount )
20135 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeAV1RateControlInfoKHR.keyFramePeriod )
20136 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeAV1RateControlInfoKHR.consecutiveBipredictiveFrameCount )
20137 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeAV1RateControlInfoKHR.temporalLayerCount )
20138 Возвращает seed
```

<a id="sym-1950841"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 20146 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::VideoEncodeAV1RateControlLayerInfoKHR const & videoEncodeAV1RateControlLayerInfoKHR) const
```

AST · строки 20146–20158

```
20148 Объявляет — std::size_t seed = 0;
20149 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeAV1RateControlLayerInfoKHR.sType )
20150 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeAV1RateControlLayerInfoKHR.pNext )
20151 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeAV1RateControlLayerInfoKHR.useMinQIndex )
20152 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeAV1RateControlLayerInfoKHR.minQIndex )
20153 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeAV1RateControlLayerInfoKHR.useMaxQIndex )
20154 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeAV1RateControlLayerInfoKHR.maxQIndex )
20155 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeAV1RateControlLayerInfoKHR.useMaxFrameSize )
20156 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeAV1RateControlLayerInfoKHR.maxFrameSize )
20157 Возвращает seed
```

<a id="sym-1950842"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 20164 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::VideoEncodeAV1SessionCreateInfoKHR const & videoEncodeAV1SessionCreateInfoKHR) const
```

AST · строки 20164–20172

```
20166 Объявляет — std::size_t seed = 0;
20167 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeAV1SessionCreateInfoKHR.sType )
20168 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeAV1SessionCreateInfoKHR.pNext )
20169 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeAV1SessionCreateInfoKHR.useMaxLevel )
20170 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeAV1SessionCreateInfoKHR.maxLevel )
20171 Возвращает seed
```

<a id="sym-1950843"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 20178 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::VideoEncodeAV1SessionParametersCreateInfoKHR const & videoEncodeAV1SessionParametersCreateInfoKHR) const
```

AST · строки 20178–20189

```
20181 Объявляет — std::size_t seed = 0;
20182 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeAV1SessionParametersCreateInfoKHR.sType )
20183 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeAV1SessionParametersCreateInfoKHR.pNext )
20184 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeAV1SessionParametersCreateInfoKHR.pStdSequenceHeader )
20185 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeAV1SessionParametersCreateInfoKHR.pStdDecoderModelInfo )
20186 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeAV1SessionParametersCreateInfoKHR.stdOperatingPointCount )
20187 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeAV1SessionParametersCreateInfoKHR.pStdOperatingPoints )
20188 Возвращает seed
```

<a id="sym-1950844"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 20195 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::VideoEncodeCapabilitiesKHR const & videoEncodeCapabilitiesKHR) const
```

AST · строки 20195–20208

```
20197 Объявляет — std::size_t seed = 0;
20198 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeCapabilitiesKHR.sType )
20199 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeCapabilitiesKHR.pNext )
20200 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeCapabilitiesKHR.flags )
20201 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeCapabilitiesKHR.rateControlModes )
20202 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeCapabilitiesKHR.maxRateControlLayers )
20203 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeCapabilitiesKHR.maxBitrate )
20204 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeCapabilitiesKHR.maxQualityLevels )
20205 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeCapabilitiesKHR.encodeInputPictureGranularity )
20206 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeCapabilitiesKHR.supportedEncodeFeedbackFlags )
20207 Возвращает seed
```

<a id="sym-1950845"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 20214 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::VideoEncodeH264CapabilitiesKHR const & videoEncodeH264CapabilitiesKHR) const
```

AST · строки 20214–20233

```
20216 Объявляет — std::size_t seed = 0;
20217 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH264CapabilitiesKHR.sType )
20218 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH264CapabilitiesKHR.pNext )
20219 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH264CapabilitiesKHR.flags )
20220 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH264CapabilitiesKHR.maxLevelIdc )
20221 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH264CapabilitiesKHR.maxSliceCount )
20222 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH264CapabilitiesKHR.maxPPictureL0ReferenceCount )
20223 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH264CapabilitiesKHR.maxBPictureL0ReferenceCount )
20224 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH264CapabilitiesKHR.maxL1ReferenceCount )
20225 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH264CapabilitiesKHR.maxTemporalLayerCount )
20226 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH264CapabilitiesKHR.expectDyadicTemporalLayerPattern )
20227 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH264CapabilitiesKHR.minQp )
20228 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH264CapabilitiesKHR.maxQp )
20229 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH264CapabilitiesKHR.prefersGopRemainingFrames )
20230 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH264CapabilitiesKHR.requiresGopRemainingFrames )
20231 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH264CapabilitiesKHR.stdSyntaxFlags )
20232 Возвращает seed
```

<a id="sym-1950846"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 20239 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::VideoEncodeH264DpbSlotInfoKHR const & videoEncodeH264DpbSlotInfoKHR) const
```

AST · строки 20239–20246

```
20241 Объявляет — std::size_t seed = 0;
20242 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH264DpbSlotInfoKHR.sType )
20243 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH264DpbSlotInfoKHR.pNext )
20244 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH264DpbSlotInfoKHR.pStdReferenceInfo )
20245 Возвращает seed
```

<a id="sym-1950847"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 20252 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::VideoEncodeH264FrameSizeKHR const & videoEncodeH264FrameSizeKHR) const
```

AST · строки 20252–20259

```
20254 Объявляет — std::size_t seed = 0;
20255 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH264FrameSizeKHR.frameISize )
20256 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH264FrameSizeKHR.framePSize )
20257 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH264FrameSizeKHR.frameBSize )
20258 Возвращает seed
```

<a id="sym-1950848"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 20266 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::VideoEncodeH264GopRemainingFrameInfoKHR const & videoEncodeH264GopRemainingFrameInfoKHR) const
```

AST · строки 20266–20276

```
20268 Объявляет — std::size_t seed = 0;
20269 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH264GopRemainingFrameInfoKHR.sType )
20270 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH264GopRemainingFrameInfoKHR.pNext )
20271 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH264GopRemainingFrameInfoKHR.useGopRemainingFrames )
20272 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH264GopRemainingFrameInfoKHR.gopRemainingI )
20273 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH264GopRemainingFrameInfoKHR.gopRemainingP )
20274 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH264GopRemainingFrameInfoKHR.gopRemainingB )
20275 Возвращает seed
```

<a id="sym-1950849"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 20282 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::VideoEncodeH264NaluSliceInfoKHR const & videoEncodeH264NaluSliceInfoKHR) const
```

AST · строки 20282–20290

```
20284 Объявляет — std::size_t seed = 0;
20285 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH264NaluSliceInfoKHR.sType )
20286 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH264NaluSliceInfoKHR.pNext )
20287 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH264NaluSliceInfoKHR.constantQp )
20288 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH264NaluSliceInfoKHR.pStdSliceHeader )
20289 Возвращает seed
```

<a id="sym-1950850"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 20296 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::VideoEncodeH264PictureInfoKHR const & videoEncodeH264PictureInfoKHR) const
```

AST · строки 20296–20306

```
20298 Объявляет — std::size_t seed = 0;
20299 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH264PictureInfoKHR.sType )
20300 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH264PictureInfoKHR.pNext )
20301 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH264PictureInfoKHR.naluSliceEntryCount )
20302 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH264PictureInfoKHR.pNaluSliceEntries )
20303 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH264PictureInfoKHR.pStdPictureInfo )
20304 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH264PictureInfoKHR.generatePrefixNalu )
20305 Возвращает seed
```

<a id="sym-1950851"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 20312 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::VideoEncodeH264ProfileInfoKHR const & videoEncodeH264ProfileInfoKHR) const
```

AST · строки 20312–20319

```
20314 Объявляет — std::size_t seed = 0;
20315 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH264ProfileInfoKHR.sType )
20316 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH264ProfileInfoKHR.pNext )
20317 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH264ProfileInfoKHR.stdProfileIdc )
20318 Возвращает seed
```

<a id="sym-1950852"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 20325 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::VideoEncodeH264QpKHR const & videoEncodeH264QpKHR) const
```

AST · строки 20325–20332

```
20327 Объявляет — std::size_t seed = 0;
20328 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH264QpKHR.qpI )
20329 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH264QpKHR.qpP )
20330 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH264QpKHR.qpB )
20331 Возвращает seed
```

<a id="sym-1950853"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 20339 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::VideoEncodeH264QualityLevelPropertiesKHR const & videoEncodeH264QualityLevelPropertiesKHR) const
```

AST · строки 20339–20354

```
20341 Объявляет — std::size_t seed = 0;
20342 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH264QualityLevelPropertiesKHR.sType )
20343 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH264QualityLevelPropertiesKHR.pNext )
20344 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH264QualityLevelPropertiesKHR.preferredRateControlFlags )
20345 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH264QualityLevelPropertiesKHR.preferredGopFrameCount )
20346 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH264QualityLevelPropertiesKHR.preferredIdrPeriod )
20347 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH264QualityLevelPropertiesKHR.preferredConsecutiveBFrameCount )
20348 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH264QualityLevelPropertiesKHR.preferredTemporalLayerCount )
20349 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH264QualityLevelPropertiesKHR.preferredConstantQp )
20350 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH264QualityLevelPropertiesKHR.preferredMaxL0ReferenceCount )
20351 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH264QualityLevelPropertiesKHR.preferredMaxL1ReferenceCount )
20352 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH264QualityLevelPropertiesKHR.preferredStdEntropyCodingModeFlag )
20353 Возвращает seed
```

<a id="sym-1950854"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 20360 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::VideoEncodeH264QuantizationMapCapabilitiesKHR const & videoEncodeH264QuantizationMapCapabilitiesKHR) const
```

AST · строки 20360–20369

```
20363 Объявляет — std::size_t seed = 0;
20364 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH264QuantizationMapCapabilitiesKHR.sType )
20365 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH264QuantizationMapCapabilitiesKHR.pNext )
20366 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH264QuantizationMapCapabilitiesKHR.minQpDelta )
20367 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH264QuantizationMapCapabilitiesKHR.maxQpDelta )
20368 Возвращает seed
```

<a id="sym-1950855"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 20375 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::VideoEncodeH264RateControlInfoKHR const & videoEncodeH264RateControlInfoKHR) const
```

AST · строки 20375–20386

```
20377 Объявляет — std::size_t seed = 0;
20378 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH264RateControlInfoKHR.sType )
20379 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH264RateControlInfoKHR.pNext )
20380 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH264RateControlInfoKHR.flags )
20381 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH264RateControlInfoKHR.gopFrameCount )
20382 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH264RateControlInfoKHR.idrPeriod )
20383 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH264RateControlInfoKHR.consecutiveBFrameCount )
20384 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH264RateControlInfoKHR.temporalLayerCount )
20385 Возвращает seed
```

<a id="sym-1950856"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 20393 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::VideoEncodeH264RateControlLayerInfoKHR const & videoEncodeH264RateControlLayerInfoKHR) const
```

AST · строки 20393–20405

```
20395 Объявляет — std::size_t seed = 0;
20396 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH264RateControlLayerInfoKHR.sType )
20397 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH264RateControlLayerInfoKHR.pNext )
20398 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH264RateControlLayerInfoKHR.useMinQp )
20399 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH264RateControlLayerInfoKHR.minQp )
20400 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH264RateControlLayerInfoKHR.useMaxQp )
20401 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH264RateControlLayerInfoKHR.maxQp )
20402 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH264RateControlLayerInfoKHR.useMaxFrameSize )
20403 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH264RateControlLayerInfoKHR.maxFrameSize )
20404 Возвращает seed
```

<a id="sym-1950857"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 20411 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::VideoEncodeH264SessionCreateInfoKHR const & videoEncodeH264SessionCreateInfoKHR) const
```

AST · строки 20411–20419

```
20413 Объявляет — std::size_t seed = 0;
20414 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH264SessionCreateInfoKHR.sType )
20415 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH264SessionCreateInfoKHR.pNext )
20416 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH264SessionCreateInfoKHR.useMaxLevelIdc )
20417 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH264SessionCreateInfoKHR.maxLevelIdc )
20418 Возвращает seed
```

<a id="sym-1950858"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 20425 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::VideoEncodeH264SessionParametersAddInfoKHR const & videoEncodeH264SessionParametersAddInfoKHR) const
```

AST · строки 20425–20436

```
20428 Объявляет — std::size_t seed = 0;
20429 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH264SessionParametersAddInfoKHR.sType )
20430 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH264SessionParametersAddInfoKHR.pNext )
20431 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH264SessionParametersAddInfoKHR.stdSPSCount )
20432 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH264SessionParametersAddInfoKHR.pStdSPSs )
20433 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH264SessionParametersAddInfoKHR.stdPPSCount )
20434 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH264SessionParametersAddInfoKHR.pStdPPSs )
20435 Возвращает seed
```

<a id="sym-1950859"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 20442 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::VideoEncodeH264SessionParametersCreateInfoKHR const & videoEncodeH264SessionParametersCreateInfoKHR) const
```

AST · строки 20442–20452

```
20445 Объявляет — std::size_t seed = 0;
20446 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH264SessionParametersCreateInfoKHR.sType )
20447 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH264SessionParametersCreateInfoKHR.pNext )
20448 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH264SessionParametersCreateInfoKHR.maxStdSPSCount )
20449 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH264SessionParametersCreateInfoKHR.maxStdPPSCount )
20450 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH264SessionParametersCreateInfoKHR.pParametersAddInfo )
20451 Возвращает seed
```

<a id="sym-1950860"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 20458 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::VideoEncodeH264SessionParametersFeedbackInfoKHR const & videoEncodeH264SessionParametersFeedbackInfoKHR) const
```

AST · строки 20458–20467

```
20461 Объявляет — std::size_t seed = 0;
20462 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH264SessionParametersFeedbackInfoKHR.sType )
20463 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH264SessionParametersFeedbackInfoKHR.pNext )
20464 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH264SessionParametersFeedbackInfoKHR.hasStdSPSOverrides )
20465 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH264SessionParametersFeedbackInfoKHR.hasStdPPSOverrides )
20466 Возвращает seed
```

<a id="sym-1950861"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 20473 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::VideoEncodeH264SessionParametersGetInfoKHR const & videoEncodeH264SessionParametersGetInfoKHR) const
```

AST · строки 20473–20484

```
20476 Объявляет — std::size_t seed = 0;
20477 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH264SessionParametersGetInfoKHR.sType )
20478 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH264SessionParametersGetInfoKHR.pNext )
20479 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH264SessionParametersGetInfoKHR.writeStdSPS )
20480 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH264SessionParametersGetInfoKHR.writeStdPPS )
20481 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH264SessionParametersGetInfoKHR.stdSPSId )
20482 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH264SessionParametersGetInfoKHR.stdPPSId )
20483 Возвращает seed
```

<a id="sym-1950862"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 20490 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::VideoEncodeH265CapabilitiesKHR const & videoEncodeH265CapabilitiesKHR) const
```

AST · строки 20490–20512

```
20492 Объявляет — std::size_t seed = 0;
20493 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH265CapabilitiesKHR.sType )
20494 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH265CapabilitiesKHR.pNext )
20495 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH265CapabilitiesKHR.flags )
20496 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH265CapabilitiesKHR.maxLevelIdc )
20497 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH265CapabilitiesKHR.maxSliceSegmentCount )
20498 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH265CapabilitiesKHR.maxTiles )
20499 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH265CapabilitiesKHR.ctbSizes )
20500 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH265CapabilitiesKHR.transformBlockSizes )
20501 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH265CapabilitiesKHR.maxPPictureL0ReferenceCount )
20502 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH265CapabilitiesKHR.maxBPictureL0ReferenceCount )
20503 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH265CapabilitiesKHR.maxL1ReferenceCount )
20504 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH265CapabilitiesKHR.maxSubLayerCount )
20505 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH265CapabilitiesKHR.expectDyadicTemporalSubLayerPattern )
20506 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH265CapabilitiesKHR.minQp )
20507 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH265CapabilitiesKHR.maxQp )
20508 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH265CapabilitiesKHR.prefersGopRemainingFrames )
20509 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH265CapabilitiesKHR.requiresGopRemainingFrames )
20510 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH265CapabilitiesKHR.stdSyntaxFlags )
20511 Возвращает seed
```

<a id="sym-1950863"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 20518 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::VideoEncodeH265DpbSlotInfoKHR const & videoEncodeH265DpbSlotInfoKHR) const
```

AST · строки 20518–20525

```
20520 Объявляет — std::size_t seed = 0;
20521 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH265DpbSlotInfoKHR.sType )
20522 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH265DpbSlotInfoKHR.pNext )
20523 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH265DpbSlotInfoKHR.pStdReferenceInfo )
20524 Возвращает seed
```

<a id="sym-1950864"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 20531 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::VideoEncodeH265FrameSizeKHR const & videoEncodeH265FrameSizeKHR) const
```

AST · строки 20531–20538

```
20533 Объявляет — std::size_t seed = 0;
20534 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH265FrameSizeKHR.frameISize )
20535 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH265FrameSizeKHR.framePSize )
20536 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH265FrameSizeKHR.frameBSize )
20537 Возвращает seed
```

<a id="sym-1950865"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 20545 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::VideoEncodeH265GopRemainingFrameInfoKHR const & videoEncodeH265GopRemainingFrameInfoKHR) const
```

AST · строки 20545–20555

```
20547 Объявляет — std::size_t seed = 0;
20548 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH265GopRemainingFrameInfoKHR.sType )
20549 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH265GopRemainingFrameInfoKHR.pNext )
20550 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH265GopRemainingFrameInfoKHR.useGopRemainingFrames )
20551 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH265GopRemainingFrameInfoKHR.gopRemainingI )
20552 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH265GopRemainingFrameInfoKHR.gopRemainingP )
20553 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH265GopRemainingFrameInfoKHR.gopRemainingB )
20554 Возвращает seed
```

<a id="sym-1950866"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 20562 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::VideoEncodeH265NaluSliceSegmentInfoKHR const & videoEncodeH265NaluSliceSegmentInfoKHR) const
```

AST · строки 20562–20570

```
20564 Объявляет — std::size_t seed = 0;
20565 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH265NaluSliceSegmentInfoKHR.sType )
20566 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH265NaluSliceSegmentInfoKHR.pNext )
20567 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH265NaluSliceSegmentInfoKHR.constantQp )
20568 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH265NaluSliceSegmentInfoKHR.pStdSliceSegmentHeader )
20569 Возвращает seed
```

<a id="sym-1950867"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 20576 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::VideoEncodeH265PictureInfoKHR const & videoEncodeH265PictureInfoKHR) const
```

AST · строки 20576–20585

```
20578 Объявляет — std::size_t seed = 0;
20579 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH265PictureInfoKHR.sType )
20580 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH265PictureInfoKHR.pNext )
20581 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH265PictureInfoKHR.naluSliceSegmentEntryCount )
20582 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH265PictureInfoKHR.pNaluSliceSegmentEntries )
20583 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH265PictureInfoKHR.pStdPictureInfo )
20584 Возвращает seed
```

<a id="sym-1950868"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 20591 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::VideoEncodeH265ProfileInfoKHR const & videoEncodeH265ProfileInfoKHR) const
```

AST · строки 20591–20598

```
20593 Объявляет — std::size_t seed = 0;
20594 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH265ProfileInfoKHR.sType )
20595 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH265ProfileInfoKHR.pNext )
20596 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH265ProfileInfoKHR.stdProfileIdc )
20597 Возвращает seed
```

<a id="sym-1950869"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 20604 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::VideoEncodeH265QpKHR const & videoEncodeH265QpKHR) const
```

AST · строки 20604–20611

```
20606 Объявляет — std::size_t seed = 0;
20607 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH265QpKHR.qpI )
20608 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH265QpKHR.qpP )
20609 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH265QpKHR.qpB )
20610 Возвращает seed
```

<a id="sym-1950870"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 20618 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::VideoEncodeH265QualityLevelPropertiesKHR const & videoEncodeH265QualityLevelPropertiesKHR) const
```

AST · строки 20618–20632

```
20620 Объявляет — std::size_t seed = 0;
20621 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH265QualityLevelPropertiesKHR.sType )
20622 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH265QualityLevelPropertiesKHR.pNext )
20623 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH265QualityLevelPropertiesKHR.preferredRateControlFlags )
20624 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH265QualityLevelPropertiesKHR.preferredGopFrameCount )
20625 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH265QualityLevelPropertiesKHR.preferredIdrPeriod )
20626 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH265QualityLevelPropertiesKHR.preferredConsecutiveBFrameCount )
20627 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH265QualityLevelPropertiesKHR.preferredSubLayerCount )
20628 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH265QualityLevelPropertiesKHR.preferredConstantQp )
20629 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH265QualityLevelPropertiesKHR.preferredMaxL0ReferenceCount )
20630 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH265QualityLevelPropertiesKHR.preferredMaxL1ReferenceCount )
20631 Возвращает seed
```

<a id="sym-1950871"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 20638 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::VideoEncodeH265QuantizationMapCapabilitiesKHR const & videoEncodeH265QuantizationMapCapabilitiesKHR) const
```

AST · строки 20638–20647

```
20641 Объявляет — std::size_t seed = 0;
20642 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH265QuantizationMapCapabilitiesKHR.sType )
20643 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH265QuantizationMapCapabilitiesKHR.pNext )
20644 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH265QuantizationMapCapabilitiesKHR.minQpDelta )
20645 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH265QuantizationMapCapabilitiesKHR.maxQpDelta )
20646 Возвращает seed
```

<a id="sym-1950872"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 20653 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::VideoEncodeH265RateControlInfoKHR const & videoEncodeH265RateControlInfoKHR) const
```

AST · строки 20653–20664

```
20655 Объявляет — std::size_t seed = 0;
20656 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH265RateControlInfoKHR.sType )
20657 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH265RateControlInfoKHR.pNext )
20658 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH265RateControlInfoKHR.flags )
20659 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH265RateControlInfoKHR.gopFrameCount )
20660 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH265RateControlInfoKHR.idrPeriod )
20661 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH265RateControlInfoKHR.consecutiveBFrameCount )
20662 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH265RateControlInfoKHR.subLayerCount )
20663 Возвращает seed
```

<a id="sym-1950873"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 20671 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::VideoEncodeH265RateControlLayerInfoKHR const & videoEncodeH265RateControlLayerInfoKHR) const
```

AST · строки 20671–20683

```
20673 Объявляет — std::size_t seed = 0;
20674 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH265RateControlLayerInfoKHR.sType )
20675 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH265RateControlLayerInfoKHR.pNext )
20676 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH265RateControlLayerInfoKHR.useMinQp )
20677 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH265RateControlLayerInfoKHR.minQp )
20678 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH265RateControlLayerInfoKHR.useMaxQp )
20679 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH265RateControlLayerInfoKHR.maxQp )
20680 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH265RateControlLayerInfoKHR.useMaxFrameSize )
20681 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH265RateControlLayerInfoKHR.maxFrameSize )
20682 Возвращает seed
```

<a id="sym-1950874"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 20689 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionCreateInfoKHR const & videoEncodeH265SessionCreateInfoKHR) const
```

AST · строки 20689–20697

```
20691 Объявляет — std::size_t seed = 0;
20692 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH265SessionCreateInfoKHR.sType )
20693 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH265SessionCreateInfoKHR.pNext )
20694 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH265SessionCreateInfoKHR.useMaxLevelIdc )
20695 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH265SessionCreateInfoKHR.maxLevelIdc )
20696 Возвращает seed
```

<a id="sym-1950875"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 20703 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersAddInfoKHR const & videoEncodeH265SessionParametersAddInfoKHR) const
```

AST · строки 20703–20716

```
20706 Объявляет — std::size_t seed = 0;
20707 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH265SessionParametersAddInfoKHR.sType )
20708 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH265SessionParametersAddInfoKHR.pNext )
20709 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH265SessionParametersAddInfoKHR.stdVPSCount )
20710 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH265SessionParametersAddInfoKHR.pStdVPSs )
20711 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH265SessionParametersAddInfoKHR.stdSPSCount )
20712 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH265SessionParametersAddInfoKHR.pStdSPSs )
20713 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH265SessionParametersAddInfoKHR.stdPPSCount )
20714 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH265SessionParametersAddInfoKHR.pStdPPSs )
20715 Возвращает seed
```

<a id="sym-1950876"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 20722 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersCreateInfoKHR const & videoEncodeH265SessionParametersCreateInfoKHR) const
```

AST · строки 20722–20733

```
20725 Объявляет — std::size_t seed = 0;
20726 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH265SessionParametersCreateInfoKHR.sType )
20727 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH265SessionParametersCreateInfoKHR.pNext )
20728 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH265SessionParametersCreateInfoKHR.maxStdVPSCount )
20729 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH265SessionParametersCreateInfoKHR.maxStdSPSCount )
20730 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH265SessionParametersCreateInfoKHR.maxStdPPSCount )
20731 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH265SessionParametersCreateInfoKHR.pParametersAddInfo )
20732 Возвращает seed
```

<a id="sym-1950877"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 20739 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersFeedbackInfoKHR const & videoEncodeH265SessionParametersFeedbackInfoKHR) const
```

AST · строки 20739–20749

```
20742 Объявляет — std::size_t seed = 0;
20743 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH265SessionParametersFeedbackInfoKHR.sType )
20744 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH265SessionParametersFeedbackInfoKHR.pNext )
20745 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH265SessionParametersFeedbackInfoKHR.hasStdVPSOverrides )
20746 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH265SessionParametersFeedbackInfoKHR.hasStdSPSOverrides )
20747 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH265SessionParametersFeedbackInfoKHR.hasStdPPSOverrides )
20748 Возвращает seed
```

<a id="sym-1950878"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 20755 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::VideoEncodeH265SessionParametersGetInfoKHR const & videoEncodeH265SessionParametersGetInfoKHR) const
```

AST · строки 20755–20768

```
20758 Объявляет — std::size_t seed = 0;
20759 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH265SessionParametersGetInfoKHR.sType )
20760 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH265SessionParametersGetInfoKHR.pNext )
20761 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH265SessionParametersGetInfoKHR.writeStdVPS )
20762 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH265SessionParametersGetInfoKHR.writeStdSPS )
20763 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH265SessionParametersGetInfoKHR.writeStdPPS )
20764 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH265SessionParametersGetInfoKHR.stdVPSId )
20765 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH265SessionParametersGetInfoKHR.stdSPSId )
20766 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeH265SessionParametersGetInfoKHR.stdPPSId )
20767 Возвращает seed
```

<a id="sym-1950879"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 20774 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::VideoEncodeInfoKHR const & videoEncodeInfoKHR) const
```

AST · строки 20774–20789

```
20776 Объявляет — std::size_t seed = 0;
20777 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeInfoKHR.sType )
20778 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeInfoKHR.pNext )
20779 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeInfoKHR.flags )
20780 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeInfoKHR.dstBuffer )
20781 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeInfoKHR.dstBufferOffset )
20782 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeInfoKHR.dstBufferRange )
20783 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeInfoKHR.srcPictureResource )
20784 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeInfoKHR.pSetupReferenceSlot )
20785 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeInfoKHR.referenceSlotCount )
20786 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeInfoKHR.pReferenceSlots )
20787 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeInfoKHR.precedingExternallyEncodedBytes )
20788 Возвращает seed
```

<a id="sym-1950880"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 20796 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::VideoEncodeIntraRefreshCapabilitiesKHR const & videoEncodeIntraRefreshCapabilitiesKHR) const
```

AST · строки 20796–20807

```
20798 Объявляет — std::size_t seed = 0;
20799 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeIntraRefreshCapabilitiesKHR.sType )
20800 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeIntraRefreshCapabilitiesKHR.pNext )
20801 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeIntraRefreshCapabilitiesKHR.intraRefreshModes )
20802 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeIntraRefreshCapabilitiesKHR.maxIntraRefreshCycleDuration )
20803 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeIntraRefreshCapabilitiesKHR.maxIntraRefreshActiveReferencePictures )
20804 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeIntraRefreshCapabilitiesKHR.partitionIndependentIntraRefreshRegions )
20805 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeIntraRefreshCapabilitiesKHR.nonRectangularIntraRefreshRegions )
20806 Возвращает seed
```

<a id="sym-1950881"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 20813 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::VideoEncodeIntraRefreshInfoKHR const & videoEncodeIntraRefreshInfoKHR) const
```

AST · строки 20813–20821

```
20815 Объявляет — std::size_t seed = 0;
20816 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeIntraRefreshInfoKHR.sType )
20817 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeIntraRefreshInfoKHR.pNext )
20818 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeIntraRefreshInfoKHR.intraRefreshCycleDuration )
20819 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeIntraRefreshInfoKHR.intraRefreshIndex )
20820 Возвращает seed
```

<a id="sym-1950882"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 20828 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::VideoEncodeProfileRgbConversionInfoVALVE const & videoEncodeProfileRgbConversionInfoVALVE) const
```

AST · строки 20828–20835

```
20830 Объявляет — std::size_t seed = 0;
20831 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeProfileRgbConversionInfoVALVE.sType )
20832 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeProfileRgbConversionInfoVALVE.pNext )
20833 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeProfileRgbConversionInfoVALVE.performEncodeRgbConversion )
20834 Возвращает seed
```

<a id="sym-1950883"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 20841 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::VideoEncodeQualityLevelInfoKHR const & videoEncodeQualityLevelInfoKHR) const
```

AST · строки 20841–20848

```
20843 Объявляет — std::size_t seed = 0;
20844 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeQualityLevelInfoKHR.sType )
20845 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeQualityLevelInfoKHR.pNext )
20846 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeQualityLevelInfoKHR.qualityLevel )
20847 Возвращает seed
```

<a id="sym-1950884"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 20854 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::VideoEncodeQualityLevelPropertiesKHR const & videoEncodeQualityLevelPropertiesKHR) const
```

AST · строки 20854–20862

```
20856 Объявляет — std::size_t seed = 0;
20857 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeQualityLevelPropertiesKHR.sType )
20858 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeQualityLevelPropertiesKHR.pNext )
20859 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeQualityLevelPropertiesKHR.preferredRateControlMode )
20860 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeQualityLevelPropertiesKHR.preferredRateControlLayerCount )
20861 Возвращает seed
```

<a id="sym-1950885"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 20869 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::VideoEncodeQuantizationMapCapabilitiesKHR const & videoEncodeQuantizationMapCapabilitiesKHR) const
```

AST · строки 20869–20876

```
20871 Объявляет — std::size_t seed = 0;
20872 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeQuantizationMapCapabilitiesKHR.sType )
20873 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeQuantizationMapCapabilitiesKHR.pNext )
20874 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeQuantizationMapCapabilitiesKHR.maxQuantizationMapExtent )
20875 Возвращает seed
```

<a id="sym-1950886"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 20882 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::VideoEncodeQuantizationMapInfoKHR const & videoEncodeQuantizationMapInfoKHR) const
```

AST · строки 20882–20890

```
20884 Объявляет — std::size_t seed = 0;
20885 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeQuantizationMapInfoKHR.sType )
20886 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeQuantizationMapInfoKHR.pNext )
20887 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeQuantizationMapInfoKHR.quantizationMap )
20888 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeQuantizationMapInfoKHR.quantizationMapExtent )
20889 Возвращает seed
```

<a id="sym-1950887"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 20896 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::VideoEncodeQuantizationMapSessionParametersCreateInfoKHR const & videoEncodeQuantizationMapSessionParametersCreateInfoKHR) const
```

AST · строки 20896–20904

```
20899 Объявляет — std::size_t seed = 0;
20900 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeQuantizationMapSessionParametersCreateInfoKHR.sType )
20901 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeQuantizationMapSessionParametersCreateInfoKHR.pNext )
20902 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeQuantizationMapSessionParametersCreateInfoKHR.quantizationMapTexelSize )
20903 Возвращает seed
```

<a id="sym-1950888"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 20910 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::VideoEncodeRateControlLayerInfoKHR const & videoEncodeRateControlLayerInfoKHR) const
```

AST · строки 20910–20920

```
20912 Объявляет — std::size_t seed = 0;
20913 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeRateControlLayerInfoKHR.sType )
20914 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeRateControlLayerInfoKHR.pNext )
20915 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeRateControlLayerInfoKHR.averageBitrate )
20916 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeRateControlLayerInfoKHR.maxBitrate )
20917 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeRateControlLayerInfoKHR.frameRateNumerator )
20918 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeRateControlLayerInfoKHR.frameRateDenominator )
20919 Возвращает seed
```

<a id="sym-1950889"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 20926 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::VideoEncodeRateControlInfoKHR const & videoEncodeRateControlInfoKHR) const
```

AST · строки 20926–20938

```
20928 Объявляет — std::size_t seed = 0;
20929 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeRateControlInfoKHR.sType )
20930 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeRateControlInfoKHR.pNext )
20931 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeRateControlInfoKHR.flags )
20932 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeRateControlInfoKHR.rateControlMode )
20933 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeRateControlInfoKHR.layerCount )
20934 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeRateControlInfoKHR.pLayers )
20935 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeRateControlInfoKHR.virtualBufferSizeInMs )
20936 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeRateControlInfoKHR.initialVirtualBufferSizeInMs )
20937 Возвращает seed
```

<a id="sym-1950890"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 20945 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::VideoEncodeRgbConversionCapabilitiesVALVE const & videoEncodeRgbConversionCapabilitiesVALVE) const
```

AST · строки 20945–20955

```
20947 Объявляет — std::size_t seed = 0;
20948 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeRgbConversionCapabilitiesVALVE.sType )
20949 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeRgbConversionCapabilitiesVALVE.pNext )
20950 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeRgbConversionCapabilitiesVALVE.rgbModels )
20951 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeRgbConversionCapabilitiesVALVE.rgbRanges )
20952 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeRgbConversionCapabilitiesVALVE.xChromaOffsets )
20953 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeRgbConversionCapabilitiesVALVE.yChromaOffsets )
20954 Возвращает seed
```

<a id="sym-1950891"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 20961 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::VideoEncodeSessionIntraRefreshCreateInfoKHR const & videoEncodeSessionIntraRefreshCreateInfoKHR) const
```

AST · строки 20961–20969

```
20964 Объявляет — std::size_t seed = 0;
20965 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeSessionIntraRefreshCreateInfoKHR.sType )
20966 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeSessionIntraRefreshCreateInfoKHR.pNext )
20967 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeSessionIntraRefreshCreateInfoKHR.intraRefreshMode )
20968 Возвращает seed
```

<a id="sym-1950892"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 20975 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::VideoEncodeSessionParametersFeedbackInfoKHR const & videoEncodeSessionParametersFeedbackInfoKHR) const
```

AST · строки 20975–20983

```
20978 Объявляет — std::size_t seed = 0;
20979 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeSessionParametersFeedbackInfoKHR.sType )
20980 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeSessionParametersFeedbackInfoKHR.pNext )
20981 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeSessionParametersFeedbackInfoKHR.hasOverrides )
20982 Возвращает seed
```

<a id="sym-1950893"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 20990 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::VideoEncodeSessionParametersGetInfoKHR const & videoEncodeSessionParametersGetInfoKHR) const
```

AST · строки 20990–20997

```
20992 Объявляет — std::size_t seed = 0;
20993 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeSessionParametersGetInfoKHR.sType )
20994 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeSessionParametersGetInfoKHR.pNext )
20995 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeSessionParametersGetInfoKHR.videoSessionParameters )
20996 Возвращает seed
```

<a id="sym-1950894"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 21003 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::VideoEncodeSessionRgbConversionCreateInfoVALVE const & videoEncodeSessionRgbConversionCreateInfoVALVE) const
```

AST · строки 21003–21014

```
21006 Объявляет — std::size_t seed = 0;
21007 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeSessionRgbConversionCreateInfoVALVE.sType )
21008 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeSessionRgbConversionCreateInfoVALVE.pNext )
21009 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeSessionRgbConversionCreateInfoVALVE.rgbModel )
21010 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeSessionRgbConversionCreateInfoVALVE.rgbRange )
21011 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeSessionRgbConversionCreateInfoVALVE.xChromaOffset )
21012 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeSessionRgbConversionCreateInfoVALVE.yChromaOffset )
21013 Возвращает seed
```

<a id="sym-1950895"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 21020 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::VideoEncodeUsageInfoKHR const & videoEncodeUsageInfoKHR) const
```

AST · строки 21020–21029

```
21022 Объявляет — std::size_t seed = 0;
21023 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeUsageInfoKHR.sType )
21024 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeUsageInfoKHR.pNext )
21025 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeUsageInfoKHR.videoUsageHints )
21026 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeUsageInfoKHR.videoContentHints )
21027 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEncodeUsageInfoKHR.tuningMode )
21028 Возвращает seed
```

<a id="sym-1950896"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 21035 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::VideoEndCodingInfoKHR const & videoEndCodingInfoKHR) const
```

AST · строки 21035–21042

```
21037 Объявляет — std::size_t seed = 0;
21038 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEndCodingInfoKHR.sType )
21039 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEndCodingInfoKHR.pNext )
21040 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoEndCodingInfoKHR.flags )
21041 Возвращает seed
```

<a id="sym-1950897"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 21048 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::VideoFormatAV1QuantizationMapPropertiesKHR const & videoFormatAV1QuantizationMapPropertiesKHR) const
```

AST · строки 21048–21056

```
21051 Объявляет — std::size_t seed = 0;
21052 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoFormatAV1QuantizationMapPropertiesKHR.sType )
21053 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoFormatAV1QuantizationMapPropertiesKHR.pNext )
21054 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoFormatAV1QuantizationMapPropertiesKHR.compatibleSuperblockSizes )
21055 Возвращает seed
```

<a id="sym-1950898"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 21062 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::VideoFormatH265QuantizationMapPropertiesKHR const & videoFormatH265QuantizationMapPropertiesKHR) const
```

AST · строки 21062–21070

```
21065 Объявляет — std::size_t seed = 0;
21066 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoFormatH265QuantizationMapPropertiesKHR.sType )
21067 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoFormatH265QuantizationMapPropertiesKHR.pNext )
21068 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoFormatH265QuantizationMapPropertiesKHR.compatibleCtbSizes )
21069 Возвращает seed
```

<a id="sym-1950899"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 21076 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::VideoFormatPropertiesKHR const & videoFormatPropertiesKHR) const
```

AST · строки 21076–21088

```
21078 Объявляет — std::size_t seed = 0;
21079 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoFormatPropertiesKHR.sType )
21080 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoFormatPropertiesKHR.pNext )
21081 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoFormatPropertiesKHR.format )
21082 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoFormatPropertiesKHR.componentMapping )
21083 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoFormatPropertiesKHR.imageCreateFlags )
21084 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoFormatPropertiesKHR.imageType )
21085 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoFormatPropertiesKHR.imageTiling )
21086 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoFormatPropertiesKHR.imageUsageFlags )
21087 Возвращает seed
```

<a id="sym-1950900"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 21095 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::VideoFormatQuantizationMapPropertiesKHR const & videoFormatQuantizationMapPropertiesKHR) const
```

AST · строки 21095–21102

```
21097 Объявляет — std::size_t seed = 0;
21098 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoFormatQuantizationMapPropertiesKHR.sType )
21099 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoFormatQuantizationMapPropertiesKHR.pNext )
21100 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoFormatQuantizationMapPropertiesKHR.quantizationMapTexelSize )
21101 Возвращает seed
```

<a id="sym-1950901"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 21108 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::VideoInlineQueryInfoKHR const & videoInlineQueryInfoKHR) const
```

AST · строки 21108–21117

```
21110 Объявляет — std::size_t seed = 0;
21111 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoInlineQueryInfoKHR.sType )
21112 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoInlineQueryInfoKHR.pNext )
21113 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoInlineQueryInfoKHR.queryPool )
21114 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoInlineQueryInfoKHR.firstQuery )
21115 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoInlineQueryInfoKHR.queryCount )
21116 Возвращает seed
```

<a id="sym-1950902"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 21123 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::VideoProfileListInfoKHR const & videoProfileListInfoKHR) const
```

AST · строки 21123–21131

```
21125 Объявляет — std::size_t seed = 0;
21126 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoProfileListInfoKHR.sType )
21127 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoProfileListInfoKHR.pNext )
21128 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoProfileListInfoKHR.profileCount )
21129 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoProfileListInfoKHR.pProfiles )
21130 Возвращает seed
```

<a id="sym-1950903"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 21137 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::VideoReferenceIntraRefreshInfoKHR const & videoReferenceIntraRefreshInfoKHR) const
```

AST · строки 21137–21144

```
21139 Объявляет — std::size_t seed = 0;
21140 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoReferenceIntraRefreshInfoKHR.sType )
21141 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoReferenceIntraRefreshInfoKHR.pNext )
21142 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoReferenceIntraRefreshInfoKHR.dirtyIntraRefreshRegions )
21143 Возвращает seed
```

<a id="sym-1950904"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 21150 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::VideoSessionCreateInfoKHR const & videoSessionCreateInfoKHR) const
```

AST · строки 21150–21165

```
21152 Объявляет — std::size_t seed = 0;
21153 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoSessionCreateInfoKHR.sType )
21154 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoSessionCreateInfoKHR.pNext )
21155 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoSessionCreateInfoKHR.queueFamilyIndex )
21156 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoSessionCreateInfoKHR.flags )
21157 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoSessionCreateInfoKHR.pVideoProfile )
21158 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoSessionCreateInfoKHR.pictureFormat )
21159 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoSessionCreateInfoKHR.maxCodedExtent )
21160 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoSessionCreateInfoKHR.referencePictureFormat )
21161 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoSessionCreateInfoKHR.maxDpbSlots )
21162 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoSessionCreateInfoKHR.maxActiveReferencePictures )
21163 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoSessionCreateInfoKHR.pStdHeaderVersion )
21164 Возвращает seed
```

<a id="sym-1950905"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 21171 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::VideoSessionMemoryRequirementsKHR const & videoSessionMemoryRequirementsKHR) const
```

AST · строки 21171–21179

```
21173 Объявляет — std::size_t seed = 0;
21174 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoSessionMemoryRequirementsKHR.sType )
21175 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoSessionMemoryRequirementsKHR.pNext )
21176 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoSessionMemoryRequirementsKHR.memoryBindIndex )
21177 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoSessionMemoryRequirementsKHR.memoryRequirements )
21178 Возвращает seed
```

<a id="sym-1950906"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 21185 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::VideoSessionParametersCreateInfoKHR const & videoSessionParametersCreateInfoKHR) const
```

AST · строки 21185–21194

```
21187 Объявляет — std::size_t seed = 0;
21188 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoSessionParametersCreateInfoKHR.sType )
21189 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoSessionParametersCreateInfoKHR.pNext )
21190 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoSessionParametersCreateInfoKHR.flags )
21191 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoSessionParametersCreateInfoKHR.videoSessionParametersTemplate )
21192 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoSessionParametersCreateInfoKHR.videoSession )
21193 Возвращает seed
```

<a id="sym-1950907"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 21200 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::VideoSessionParametersUpdateInfoKHR const & videoSessionParametersUpdateInfoKHR) const
```

AST · строки 21200–21207

```
21202 Объявляет — std::size_t seed = 0;
21203 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoSessionParametersUpdateInfoKHR.sType )
21204 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoSessionParametersUpdateInfoKHR.pNext )
21205 Вызывает VULKAN_HPP_HASH_COMBINE( seed, videoSessionParametersUpdateInfoKHR.updateSequenceCount )
21206 Возвращает seed
```

<a id="sym-1950908"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 21214 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::WaylandSurfaceCreateInfoKHR const & waylandSurfaceCreateInfoKHR) const
```

AST · строки 21214–21223

```
21216 Объявляет — std::size_t seed = 0;
21217 Вызывает VULKAN_HPP_HASH_COMBINE( seed, waylandSurfaceCreateInfoKHR.sType )
21218 Вызывает VULKAN_HPP_HASH_COMBINE( seed, waylandSurfaceCreateInfoKHR.pNext )
21219 Вызывает VULKAN_HPP_HASH_COMBINE( seed, waylandSurfaceCreateInfoKHR.flags )
21220 Вызывает VULKAN_HPP_HASH_COMBINE( seed, waylandSurfaceCreateInfoKHR.display )
21221 Вызывает VULKAN_HPP_HASH_COMBINE( seed, waylandSurfaceCreateInfoKHR.surface )
21222 Возвращает seed
```

<a id="sym-1950909"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 21231 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoKHR const & win32KeyedMutexAcquireReleaseInfoKHR) const
```

AST · строки 21231–21244

```
21233 Объявляет — std::size_t seed = 0;
21234 Вызывает VULKAN_HPP_HASH_COMBINE( seed, win32KeyedMutexAcquireReleaseInfoKHR.sType )
21235 Вызывает VULKAN_HPP_HASH_COMBINE( seed, win32KeyedMutexAcquireReleaseInfoKHR.pNext )
21236 Вызывает VULKAN_HPP_HASH_COMBINE( seed, win32KeyedMutexAcquireReleaseInfoKHR.acquireCount )
21237 Вызывает VULKAN_HPP_HASH_COMBINE( seed, win32KeyedMutexAcquireReleaseInfoKHR.pAcquireSyncs )
21238 Вызывает VULKAN_HPP_HASH_COMBINE( seed, win32KeyedMutexAcquireReleaseInfoKHR.pAcquireKeys )
21239 Вызывает VULKAN_HPP_HASH_COMBINE( seed, win32KeyedMutexAcquireReleaseInfoKHR.pAcquireTimeouts )
21240 Вызывает VULKAN_HPP_HASH_COMBINE( seed, win32KeyedMutexAcquireReleaseInfoKHR.releaseCount )
21241 Вызывает VULKAN_HPP_HASH_COMBINE( seed, win32KeyedMutexAcquireReleaseInfoKHR.pReleaseSyncs )
21242 Вызывает VULKAN_HPP_HASH_COMBINE( seed, win32KeyedMutexAcquireReleaseInfoKHR.pReleaseKeys )
21243 Возвращает seed
```

<a id="sym-1950910"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 21252 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::Win32KeyedMutexAcquireReleaseInfoNV const & win32KeyedMutexAcquireReleaseInfoNV) const
```

AST · строки 21252–21265

```
21254 Объявляет — std::size_t seed = 0;
21255 Вызывает VULKAN_HPP_HASH_COMBINE( seed, win32KeyedMutexAcquireReleaseInfoNV.sType )
21256 Вызывает VULKAN_HPP_HASH_COMBINE( seed, win32KeyedMutexAcquireReleaseInfoNV.pNext )
21257 Вызывает VULKAN_HPP_HASH_COMBINE( seed, win32KeyedMutexAcquireReleaseInfoNV.acquireCount )
21258 Вызывает VULKAN_HPP_HASH_COMBINE( seed, win32KeyedMutexAcquireReleaseInfoNV.pAcquireSyncs )
21259 Вызывает VULKAN_HPP_HASH_COMBINE( seed, win32KeyedMutexAcquireReleaseInfoNV.pAcquireKeys )
21260 Вызывает VULKAN_HPP_HASH_COMBINE( seed, win32KeyedMutexAcquireReleaseInfoNV.pAcquireTimeoutMilliseconds )
21261 Вызывает VULKAN_HPP_HASH_COMBINE( seed, win32KeyedMutexAcquireReleaseInfoNV.releaseCount )
21262 Вызывает VULKAN_HPP_HASH_COMBINE( seed, win32KeyedMutexAcquireReleaseInfoNV.pReleaseSyncs )
21263 Вызывает VULKAN_HPP_HASH_COMBINE( seed, win32KeyedMutexAcquireReleaseInfoNV.pReleaseKeys )
21264 Возвращает seed
```

<a id="sym-1950911"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 21273 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::Win32SurfaceCreateInfoKHR const & win32SurfaceCreateInfoKHR) const
```

AST · строки 21273–21282

```
21275 Объявляет — std::size_t seed = 0;
21276 Вызывает VULKAN_HPP_HASH_COMBINE( seed, win32SurfaceCreateInfoKHR.sType )
21277 Вызывает VULKAN_HPP_HASH_COMBINE( seed, win32SurfaceCreateInfoKHR.pNext )
21278 Вызывает VULKAN_HPP_HASH_COMBINE( seed, win32SurfaceCreateInfoKHR.flags )
21279 Вызывает VULKAN_HPP_HASH_COMBINE( seed, win32SurfaceCreateInfoKHR.hinstance )
21280 Вызывает VULKAN_HPP_HASH_COMBINE( seed, win32SurfaceCreateInfoKHR.hwnd )
21281 Возвращает seed
```

<a id="sym-1950912"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 21289 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::WriteDescriptorSetAccelerationStructureKHR const & writeDescriptorSetAccelerationStructureKHR) const
```

AST · строки 21289–21298

```
21292 Объявляет — std::size_t seed = 0;
21293 Вызывает VULKAN_HPP_HASH_COMBINE( seed, writeDescriptorSetAccelerationStructureKHR.sType )
21294 Вызывает VULKAN_HPP_HASH_COMBINE( seed, writeDescriptorSetAccelerationStructureKHR.pNext )
21295 Вызывает VULKAN_HPP_HASH_COMBINE( seed, writeDescriptorSetAccelerationStructureKHR.accelerationStructureCount )
21296 Вызывает VULKAN_HPP_HASH_COMBINE( seed, writeDescriptorSetAccelerationStructureKHR.pAccelerationStructures )
21297 Возвращает seed
```

<a id="sym-1950913"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 21305 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::WriteDescriptorSetAccelerationStructureNV const & writeDescriptorSetAccelerationStructureNV) const
```

AST · строки 21305–21313

```
21307 Объявляет — std::size_t seed = 0;
21308 Вызывает VULKAN_HPP_HASH_COMBINE( seed, writeDescriptorSetAccelerationStructureNV.sType )
21309 Вызывает VULKAN_HPP_HASH_COMBINE( seed, writeDescriptorSetAccelerationStructureNV.pNext )
21310 Вызывает VULKAN_HPP_HASH_COMBINE( seed, writeDescriptorSetAccelerationStructureNV.accelerationStructureCount )
21311 Вызывает VULKAN_HPP_HASH_COMBINE( seed, writeDescriptorSetAccelerationStructureNV.pAccelerationStructures )
21312 Возвращает seed
```

<a id="sym-1950914"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 21319 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::WriteDescriptorSetInlineUniformBlock const & writeDescriptorSetInlineUniformBlock) const
```

AST · строки 21319–21327

```
21321 Объявляет — std::size_t seed = 0;
21322 Вызывает VULKAN_HPP_HASH_COMBINE( seed, writeDescriptorSetInlineUniformBlock.sType )
21323 Вызывает VULKAN_HPP_HASH_COMBINE( seed, writeDescriptorSetInlineUniformBlock.pNext )
21324 Вызывает VULKAN_HPP_HASH_COMBINE( seed, writeDescriptorSetInlineUniformBlock.dataSize )
21325 Вызывает VULKAN_HPP_HASH_COMBINE( seed, writeDescriptorSetInlineUniformBlock.pData )
21326 Возвращает seed
```

<a id="sym-1950915"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 21333 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::WriteDescriptorSetPartitionedAccelerationStructureNV const & writeDescriptorSetPartitionedAccelerationStructureNV) const
```

AST · строки 21333–21342

```
21336 Объявляет — std::size_t seed = 0;
21337 Вызывает VULKAN_HPP_HASH_COMBINE( seed, writeDescriptorSetPartitionedAccelerationStructureNV.sType )
21338 Вызывает VULKAN_HPP_HASH_COMBINE( seed, writeDescriptorSetPartitionedAccelerationStructureNV.pNext )
21339 Вызывает VULKAN_HPP_HASH_COMBINE( seed, writeDescriptorSetPartitionedAccelerationStructureNV.accelerationStructureCount )
21340 Вызывает VULKAN_HPP_HASH_COMBINE( seed, writeDescriptorSetPartitionedAccelerationStructureNV.pAccelerationStructures )
21341 Возвращает seed
```

<a id="sym-1950916"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 21348 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::WriteDescriptorSetTensorARM const & writeDescriptorSetTensorARM) const
```

AST · строки 21348–21356

```
21350 Объявляет — std::size_t seed = 0;
21351 Вызывает VULKAN_HPP_HASH_COMBINE( seed, writeDescriptorSetTensorARM.sType )
21352 Вызывает VULKAN_HPP_HASH_COMBINE( seed, writeDescriptorSetTensorARM.pNext )
21353 Вызывает VULKAN_HPP_HASH_COMBINE( seed, writeDescriptorSetTensorARM.tensorViewCount )
21354 Вызывает VULKAN_HPP_HASH_COMBINE( seed, writeDescriptorSetTensorARM.pTensorViews )
21355 Возвращает seed
```

<a id="sym-1950917"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 21362 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::WriteIndirectExecutionSetPipelineEXT const & writeIndirectExecutionSetPipelineEXT) const
```

AST · строки 21362–21370

```
21364 Объявляет — std::size_t seed = 0;
21365 Вызывает VULKAN_HPP_HASH_COMBINE( seed, writeIndirectExecutionSetPipelineEXT.sType )
21366 Вызывает VULKAN_HPP_HASH_COMBINE( seed, writeIndirectExecutionSetPipelineEXT.pNext )
21367 Вызывает VULKAN_HPP_HASH_COMBINE( seed, writeIndirectExecutionSetPipelineEXT.index )
21368 Вызывает VULKAN_HPP_HASH_COMBINE( seed, writeIndirectExecutionSetPipelineEXT.pipeline )
21369 Возвращает seed
```

<a id="sym-1950918"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 21376 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::WriteIndirectExecutionSetShaderEXT const & writeIndirectExecutionSetShaderEXT) const
```

AST · строки 21376–21384

```
21378 Объявляет — std::size_t seed = 0;
21379 Вызывает VULKAN_HPP_HASH_COMBINE( seed, writeIndirectExecutionSetShaderEXT.sType )
21380 Вызывает VULKAN_HPP_HASH_COMBINE( seed, writeIndirectExecutionSetShaderEXT.pNext )
21381 Вызывает VULKAN_HPP_HASH_COMBINE( seed, writeIndirectExecutionSetShaderEXT.index )
21382 Вызывает VULKAN_HPP_HASH_COMBINE( seed, writeIndirectExecutionSetShaderEXT.shader )
21383 Возвращает seed
```

<a id="sym-1950919"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 21391 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::XcbSurfaceCreateInfoKHR const & xcbSurfaceCreateInfoKHR) const
```

AST · строки 21391–21400

```
21393 Объявляет — std::size_t seed = 0;
21394 Вызывает VULKAN_HPP_HASH_COMBINE( seed, xcbSurfaceCreateInfoKHR.sType )
21395 Вызывает VULKAN_HPP_HASH_COMBINE( seed, xcbSurfaceCreateInfoKHR.pNext )
21396 Вызывает VULKAN_HPP_HASH_COMBINE( seed, xcbSurfaceCreateInfoKHR.flags )
21397 Вызывает VULKAN_HPP_HASH_COMBINE( seed, xcbSurfaceCreateInfoKHR.connection )
21398 Вызывает VULKAN_HPP_HASH_COMBINE( seed, xcbSurfaceCreateInfoKHR.window )
21399 Возвращает seed
```

<a id="sym-1950920"></a>

## std::hash::operator ()

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_hash.hpp, строка 21408 · function

```
std::size_t std::hash::operator ()(VULKAN_HPP_NAMESPACE::XlibSurfaceCreateInfoKHR const & xlibSurfaceCreateInfoKHR) const
```

AST · строки 21408–21417

```
21410 Объявляет — std::size_t seed = 0;
21411 Вызывает VULKAN_HPP_HASH_COMBINE( seed, xlibSurfaceCreateInfoKHR.sType )
21412 Вызывает VULKAN_HPP_HASH_COMBINE( seed, xlibSurfaceCreateInfoKHR.pNext )
21413 Вызывает VULKAN_HPP_HASH_COMBINE( seed, xlibSurfaceCreateInfoKHR.flags )
21414 Вызывает VULKAN_HPP_HASH_COMBINE( seed, xlibSurfaceCreateInfoKHR.dpy )
21415 Вызывает VULKAN_HPP_HASH_COMBINE( seed, xlibSurfaceCreateInfoKHR.window )
21416 Возвращает seed
```

<a id="sym-1950921"></a>

## vkCreateIOSSurfaceMVK

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_ios.h, строка 38 · prototype

```
VKAPI_ATTR VkResult VKAPI_CALL vkCreateIOSSurfaceMVK(VkInstance instance,const VkIOSSurfaceCreateInfoMVK * pCreateInfo,const VkAllocationCallbacks * pAllocator,VkSurfaceKHR * pSurface)
```

Реализация для этой записи пока не установлена.

<a id="sym-1950922"></a>

## vkCreateMacOSSurfaceMVK

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_macos.h, строка 38 · prototype

```
VKAPI_ATTR VkResult VKAPI_CALL vkCreateMacOSSurfaceMVK(VkInstance instance,const VkMacOSSurfaceCreateInfoMVK * pCreateInfo,const VkAllocationCallbacks * pAllocator,VkSurfaceKHR * pSurface)
```

Реализация для этой записи пока не установлена.

<a id="sym-1950923"></a>

## vkCreateMetalSurfaceEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_metal.h, строка 44 · prototype

```
VKAPI_ATTR VkResult VKAPI_CALL vkCreateMetalSurfaceEXT(VkInstance instance,const VkMetalSurfaceCreateInfoEXT * pCreateInfo,const VkAllocationCallbacks * pAllocator,VkSurfaceKHR * pSurface)
```

Реализация для этой записи пока не установлена.

<a id="sym-1950924"></a>

## vkExportMetalObjectsEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_metal.h, строка 189 · prototype

```
VKAPI_ATTR void VKAPI_CALL vkExportMetalObjectsEXT(VkDevice device,VkExportMetalObjectsInfoEXT * pMetalObjectsInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1950925"></a>

## vkGetMemoryMetalHandleEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_metal.h, строка 225 · prototype

```
VKAPI_ATTR VkResult VKAPI_CALL vkGetMemoryMetalHandleEXT(VkDevice device,const VkMemoryGetMetalHandleInfoEXT * pGetMetalHandleInfo,void ** pHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1950926"></a>

## vkGetMemoryMetalHandlePropertiesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_metal.h, строка 232 · prototype

```
VKAPI_ATTR VkResult VKAPI_CALL vkGetMemoryMetalHandlePropertiesEXT(VkDevice device,VkExternalMemoryHandleTypeFlagBits handleType,const void * pHandle,VkMemoryMetalHandlePropertiesEXT * pMemoryMetalHandleProperties)
```

Реализация для этой записи пока не установлена.

<a id="sym-1950927"></a>

## vkGetNativeBufferPropertiesOHOS

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_ohos.h, строка 76 · prototype

```
VKAPI_ATTR VkResult VKAPI_CALL vkGetNativeBufferPropertiesOHOS(VkDevice device,const struct OH_NativeBuffer * buffer,VkNativeBufferPropertiesOHOS * pProperties)
```

Реализация для этой записи пока не установлена.

<a id="sym-1950928"></a>

## vkGetMemoryNativeBufferOHOS

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_ohos.h, строка 83 · prototype

```
VKAPI_ATTR VkResult VKAPI_CALL vkGetMemoryNativeBufferOHOS(VkDevice device,const VkMemoryGetNativeBufferInfoOHOS * pInfo,struct OH_NativeBuffer ** pBuffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1950929"></a>

## vkCreateSurfaceOHOS

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_ohos.h, строка 108 · prototype

```
VKAPI_ATTR VkResult VKAPI_CALL vkCreateSurfaceOHOS(VkInstance instance,const VkSurfaceCreateInfoOHOS * pCreateInfo,const VkAllocationCallbacks * pAllocator,VkSurfaceKHR * pSurface)
```

Реализация для этой записи пока не установлена.

<a id="sym-1950930"></a>

## vpGetProfiles

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_profiles.h, строка 310 · prototype

```
VPAPI_ATTR VkResult vpGetProfiles(uint32_t * pPropertyCount,VpProfileProperties * pProperties)
```

Комментарий исходника

```
Query the list of available profiles in the library
```

<a id="sym-1950931"></a>

## vpGetProfileFallbacks

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_profiles.h, строка 313 · prototype

```
VPAPI_ATTR VkResult vpGetProfileFallbacks(const VpProfileProperties * pProfile,uint32_t * pPropertyCount,VpProfileProperties * pProperties)
```

Комментарий исходника

```
List the recommended fallback profiles of a profile
```

<a id="sym-1950932"></a>

## vpGetInstanceProfileSupport

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_profiles.h, строка 316 · prototype

```
VPAPI_ATTR VkResult vpGetInstanceProfileSupport(const char * pLayerName,const VpProfileProperties * pProfile,VkBool32 * pSupported)
```

Комментарий исходника

```
Check whether a profile is supported at the instance level
```

<a id="sym-1950933"></a>

## vpCreateInstance

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_profiles.h, строка 319 · prototype

```
VPAPI_ATTR VkResult vpCreateInstance(const VpInstanceCreateInfo * pCreateInfo,const VkAllocationCallbacks * pAllocator,VkInstance * pInstance)
```

Комментарий исходника

```
Create a VkInstance with the profile instance extensions enabled
```

<a id="sym-1950934"></a>

## vpGetPhysicalDeviceProfileSupport

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_profiles.h, строка 323 · prototype

```
VPAPI_ATTR VkResult vpGetPhysicalDeviceProfileSupport(VkInstance instance,VkPhysicalDevice physicalDevice,const VpProfileProperties * pProfile,VkBool32 * pSupported)
```

Комментарий исходника

```
Check whether a profile is supported by the physical device
```

<a id="sym-1950935"></a>

## vpCreateDevice

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_profiles.h, строка 327 · prototype

```
VPAPI_ATTR VkResult vpCreateDevice(VkPhysicalDevice physicalDevice,const VpDeviceCreateInfo * pCreateInfo,const VkAllocationCallbacks * pAllocator,VkDevice * pDevice)
```

Комментарий исходника

```
Create a VkDevice with the profile features and device extensions enabled
```

<a id="sym-1950936"></a>

## vpGetProfileInstanceExtensionProperties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_profiles.h, строка 331 · prototype

```
VPAPI_ATTR VkResult vpGetProfileInstanceExtensionProperties(const VpProfileProperties * pProfile,uint32_t * pPropertyCount,VkExtensionProperties * pProperties)
```

Комментарий исходника

```
Query the list of instance extensions of a profile
```

<a id="sym-1950937"></a>

## vpGetProfileDeviceExtensionProperties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_profiles.h, строка 335 · prototype

```
VPAPI_ATTR VkResult vpGetProfileDeviceExtensionProperties(const VpProfileProperties * pProfile,uint32_t * pPropertyCount,VkExtensionProperties * pProperties)
```

Комментарий исходника

```
Query the list of device extensions of a profile
```

<a id="sym-1950938"></a>

## vpGetProfileFeatures

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_profiles.h, строка 339 · prototype

```
VPAPI_ATTR void vpGetProfileFeatures(const VpProfileProperties * pProfile,void * pNext)
```

Комментарий исходника

```
Fill the feature structures with the requirements of a profile
```

<a id="sym-1950939"></a>

## vpGetProfileFeatureStructureTypes

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_profiles.h, строка 342 · prototype

```
VPAPI_ATTR VkResult vpGetProfileFeatureStructureTypes(const VpProfileProperties * pProfile,uint32_t * pStructureTypeCount,VkStructureType * pStructureTypes)
```

Комментарий исходника

```
Query the list of feature structure types specified by the profile
```

<a id="sym-1950940"></a>

## vpGetProfileProperties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_profiles.h, строка 346 · prototype

```
VPAPI_ATTR void vpGetProfileProperties(const VpProfileProperties * pProfile,void * pNext)
```

Комментарий исходника

```
Fill the property structures with the requirements of a profile
```

<a id="sym-1950941"></a>

## vpGetProfilePropertyStructureTypes

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_profiles.h, строка 349 · prototype

```
VPAPI_ATTR VkResult vpGetProfilePropertyStructureTypes(const VpProfileProperties * pProfile,uint32_t * pStructureTypeCount,VkStructureType * pStructureTypes)
```

Комментарий исходника

```
Query the list of property structure types specified by the profile
```

<a id="sym-1950942"></a>

## vpGetProfileQueueFamilyProperties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_profiles.h, строка 353 · prototype

```
VPAPI_ATTR VkResult vpGetProfileQueueFamilyProperties(const VpProfileProperties * pProfile,uint32_t * pPropertyCount,VkQueueFamilyProperties2KHR * pProperties)
```

Комментарий исходника

```
Query the requirements of queue families by a profile
```

<a id="sym-1950943"></a>

## vpGetProfileQueueFamilyStructureTypes

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_profiles.h, строка 357 · prototype

```
VPAPI_ATTR VkResult vpGetProfileQueueFamilyStructureTypes(const VpProfileProperties * pProfile,uint32_t * pStructureTypeCount,VkStructureType * pStructureTypes)
```

Комментарий исходника

```
Query the list of query family structure types specified by the profile
```

<a id="sym-1950944"></a>

## vpGetProfileFormats

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_profiles.h, строка 361 · prototype

```
VPAPI_ATTR VkResult vpGetProfileFormats(const VpProfileProperties * pProfile,uint32_t * pFormatCount,VkFormat * pFormats)
```

Комментарий исходника

```
Query the list of formats with specified requirements by a profile
```

<a id="sym-1950945"></a>

## vpGetProfileFormatProperties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_profiles.h, строка 364 · prototype

```
VPAPI_ATTR void vpGetProfileFormatProperties(const VpProfileProperties * pProfile,VkFormat format,void * pNext)
```

Комментарий исходника

```
Query the requirements of a format for a profile
```

<a id="sym-1950946"></a>

## vpGetProfileFormatStructureTypes

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_profiles.h, строка 367 · prototype

```
VPAPI_ATTR VkResult vpGetProfileFormatStructureTypes(const VpProfileProperties * pProfile,uint32_t * pStructureTypeCount,VkStructureType * pStructureTypes)
```

Комментарий исходника

```
Query the list of format structure types specified by the profile
```

<a id="sym-1950947"></a>

## vpCreateCapabilities

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_profiles.hpp, строка 389 · prototype

```
VPAPI_ATTR VkResult vpCreateCapabilities(const VpCapabilitiesCreateInfo * pCreateInfo,const VkAllocationCallbacks * pAllocator,VpCapabilities * pCapabilities)
```

[Разбор связанной реализации](symbols-1952.md#sym-1951901)

<a id="sym-1950948"></a>

## vpDestroyCapabilities

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_profiles.hpp, строка 395 · prototype

```
VPAPI_ATTR void vpDestroyCapabilities(VpCapabilities capabilities,const VkAllocationCallbacks * pAllocator)
```

[Разбор связанной реализации](symbols-1952.md#sym-1951902)

Комментарий исходника

```
Destroys allocator object.
```

<a id="sym-1950949"></a>

## vpGetProfiles

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_profiles.hpp, строка 400 · prototype

```
VPAPI_ATTR VkResult vpGetProfiles(VpCapabilities capabilities,uint32_t * pPropertyCount,VpProfileProperties * pProperties)
```

[Разбор связанной реализации](symbols-1952.md#sym-1951903)

Комментарий исходника

```
Query the list of available profiles in the library
```

<a id="sym-1950950"></a>

## vpGetProfileRequiredProfiles

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_profiles.hpp, строка 408 · prototype

```
VPAPI_ATTR VkResult vpGetProfileRequiredProfiles(VpCapabilities capabilities,const VpProfileProperties * pProfile,uint32_t * pPropertyCount,VpProfileProperties * pProperties)
```

[Разбор связанной реализации](symbols-1952.md#sym-1951904)

Комментарий исходника

```
List the required profiles of a profile
```

<a id="sym-1950951"></a>

## vpGetProfileAPIVersion

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_profiles.hpp, строка 417 · prototype

```
VPAPI_ATTR uint32_t vpGetProfileAPIVersion(VpCapabilities capabilities,const VpProfileProperties * pProfile)
```

[Разбор связанной реализации](symbols-1952.md#sym-1951905)

Комментарий исходника

```
Query the profile required Vulkan API version
```

<a id="sym-1950952"></a>

## vpGetProfileFallbacks

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_profiles.hpp, строка 424 · prototype

```
VPAPI_ATTR VkResult vpGetProfileFallbacks(VpCapabilities capabilities,const VpProfileProperties * pProfile,uint32_t * pPropertyCount,VpProfileProperties * pProperties)
```

[Разбор связанной реализации](symbols-1952.md#sym-1951906)

Комментарий исходника

```
List the recommended fallback profiles of a profile
```

<a id="sym-1950953"></a>

## vpHasMultipleVariantsProfile

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_profiles.hpp, строка 433 · prototype

```
VPAPI_ATTR VkResult vpHasMultipleVariantsProfile(VpCapabilities capabilities,const VpProfileProperties * pProfile,VkBool32 * pHasMultipleVariants)
```

[Разбор связанной реализации](symbols-1952.md#sym-1951907)

Комментарий исходника

```
Query whether the profile has multiple variants. Profiles with multiple variants can only use vpGetInstanceProfileSupport and vpGetPhysicalDeviceProfileSupport capabilities of the library. Other function will return a VK_ERROR_UNKNOWN error
```

<a id="sym-1950954"></a>

## vpGetInstanceProfileSupport

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_profiles.hpp, строка 441 · prototype

```
VPAPI_ATTR VkResult vpGetInstanceProfileSupport(VpCapabilities capabilities,const char * pLayerName,const VpProfileProperties * pProfile,VkBool32 * pSupported)
```

[Разбор связанной реализации](symbols-1952.md#sym-1951909)

Комментарий исходника

```
Check whether a profile is supported at the instance level
```

<a id="sym-1950955"></a>

## vpGetInstanceProfileVariantsSupport

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_profiles.hpp, строка 450 · prototype

```
VPAPI_ATTR VkResult vpGetInstanceProfileVariantsSupport(VpCapabilities capabilities,const char * pLayerName,const VpProfileProperties * pProfile,VkBool32 * pSupported,uint32_t * pPropertyCount,VpBlockProperties * pProperties)
```

[Разбор связанной реализации](symbols-1952.md#sym-1951908)

Комментарий исходника

```
Check whether a variant of a profile is supported at the instance level and report this list of blocks used to validate the profiles
```

<a id="sym-1950956"></a>

## vpCreateInstance

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_profiles.hpp, строка 461 · prototype

```
VPAPI_ATTR VkResult vpCreateInstance(VpCapabilities capabilities,const VpInstanceCreateInfo * pCreateInfo,const VkAllocationCallbacks * pAllocator,VkInstance * pInstance)
```

[Разбор связанной реализации](symbols-1952.md#sym-1951910)

Комментарий исходника

```
Create a VkInstance with the profile instance extensions enabled
```

<a id="sym-1950957"></a>

## vpGetPhysicalDeviceProfileSupport

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_profiles.hpp, строка 470 · prototype

```
VPAPI_ATTR VkResult vpGetPhysicalDeviceProfileSupport(VpCapabilities capabilities,VkInstance instance,VkPhysicalDevice physicalDevice,const VpProfileProperties * pProfile,VkBool32 * pSupported)
```

[Разбор связанной реализации](symbols-1952.md#sym-1951919)

Комментарий исходника

```
Check whether a profile is supported by the physical device
```

<a id="sym-1950958"></a>

## vpGetPhysicalDeviceProfileVariantsSupport

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_profiles.hpp, строка 480 · prototype

```
VPAPI_ATTR VkResult vpGetPhysicalDeviceProfileVariantsSupport(VpCapabilities capabilities,VkInstance instance,VkPhysicalDevice physicalDevice,const VpProfileProperties * pProfile,VkBool32 * pSupported,uint32_t * pPropertyCount,VpBlockProperties * pProperties)
```

[Разбор связанной реализации](symbols-1952.md#sym-1951911)

Комментарий исходника

```
Check whether a variant of a profile is supported by the physical device and report this list of blocks used to validate the profiles
```

<a id="sym-1950959"></a>

## vpCreateDevice

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_profiles.hpp, строка 492 · prototype

```
VPAPI_ATTR VkResult vpCreateDevice(VpCapabilities capabilities,VkPhysicalDevice physicalDevice,const VpDeviceCreateInfo * pCreateInfo,const VkAllocationCallbacks * pAllocator,VkDevice * pDevice)
```

[Разбор связанной реализации](symbols-1952.md#sym-1951920)

Комментарий исходника

```
Create a VkDevice with the profile features and device extensions enabled
```

<a id="sym-1950960"></a>

## vpGetProfileInstanceExtensionProperties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_profiles.hpp, строка 502 · prototype

```
VPAPI_ATTR VkResult vpGetProfileInstanceExtensionProperties(VpCapabilities capabilities,const VpProfileProperties * pProfile,const char * pBlockName,uint32_t * pPropertyCount,VkExtensionProperties * pProperties)
```

[Разбор связанной реализации](symbols-1952.md#sym-1951921)

Комментарий исходника

```
Query the list of instance extensions of a profile
```

<a id="sym-1950961"></a>

## vpGetProfileDeviceExtensionProperties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_profiles.hpp, строка 512 · prototype

```
VPAPI_ATTR VkResult vpGetProfileDeviceExtensionProperties(VpCapabilities capabilities,const VpProfileProperties * pProfile,const char * pBlockName,uint32_t * pPropertyCount,VkExtensionProperties * pProperties)
```

[Разбор связанной реализации](symbols-1952.md#sym-1951922)

Комментарий исходника

```
Query the list of device extensions of a profile
```

<a id="sym-1950962"></a>

## vpGetProfileFeatures

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_profiles.hpp, строка 522 · prototype

```
VPAPI_ATTR VkResult vpGetProfileFeatures(VpCapabilities capabilities,const VpProfileProperties * pProfile,const char * pBlockName,void * pNext)
```

[Разбор связанной реализации](symbols-1952.md#sym-1951923)

Комментарий исходника

```
Fill the feature structures with the requirements of a profile
```

<a id="sym-1950963"></a>

## vpGetProfileFeatureStructureTypes

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_profiles.hpp, строка 531 · prototype

```
VPAPI_ATTR VkResult vpGetProfileFeatureStructureTypes(VpCapabilities capabilities,const VpProfileProperties * pProfile,const char * pBlockName,uint32_t * pStructureTypeCount,VkStructureType * pStructureTypes)
```

[Разбор связанной реализации](symbols-1952.md#sym-1951928)

Комментарий исходника

```
Query the list of feature structure types specified by the profile
```

<a id="sym-1950964"></a>

## vpGetProfileProperties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_profiles.hpp, строка 541 · prototype

```
VPAPI_ATTR VkResult vpGetProfileProperties(VpCapabilities capabilities,const VpProfileProperties * pProfile,const char * pBlockName,void * pNext)
```

[Разбор связанной реализации](symbols-1952.md#sym-1951924)

Комментарий исходника

```
Fill the property structures with the requirements of a profile
```

<a id="sym-1950965"></a>

## vpGetProfilePropertyStructureTypes

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_profiles.hpp, строка 550 · prototype

```
VPAPI_ATTR VkResult vpGetProfilePropertyStructureTypes(VpCapabilities capabilities,const VpProfileProperties * pProfile,const char * pBlockName,uint32_t * pStructureTypeCount,VkStructureType * pStructureTypes)
```

[Разбор связанной реализации](symbols-1952.md#sym-1951929)

Комментарий исходника

```
Query the list of property structure types specified by the profile
```

<a id="sym-1950966"></a>

## vpGetProfileQueueFamilyProperties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_profiles.hpp, строка 560 · prototype

```
VPAPI_ATTR VkResult vpGetProfileQueueFamilyProperties(VpCapabilities capabilities,const VpProfileProperties * pProfile,const char * pBlockName,uint32_t * pPropertyCount,VkQueueFamilyProperties2KHR * pProperties)
```

[Разбор связанной реализации](symbols-1952.md#sym-1951925)

Комментарий исходника

```
Fill the queue family property structures with the requirements of a profile
```

<a id="sym-1950967"></a>

## vpGetProfileQueueFamilyStructureTypes

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_profiles.hpp, строка 570 · prototype

```
VPAPI_ATTR VkResult vpGetProfileQueueFamilyStructureTypes(VpCapabilities capabilities,const VpProfileProperties * pProfile,const char * pBlockName,uint32_t * pStructureTypeCount,VkStructureType * pStructureTypes)
```

[Разбор связанной реализации](symbols-1952.md#sym-1951930)

Комментарий исходника

```
Query the list of queue family property structure types specified by the profile
```

<a id="sym-1950968"></a>

## vpGetProfileFormats

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_profiles.hpp, строка 580 · prototype

```
VPAPI_ATTR VkResult vpGetProfileFormats(VpCapabilities capabilities,const VpProfileProperties * pProfile,const char * pBlockName,uint32_t * pFormatCount,VkFormat * pFormats)
```

[Разбор связанной реализации](symbols-1952.md#sym-1951926)

Комментарий исходника

```
Query the list of formats with specified requirements by a profile
```

<a id="sym-1950969"></a>

## vpGetProfileFormatProperties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_profiles.hpp, строка 590 · prototype

```
VPAPI_ATTR VkResult vpGetProfileFormatProperties(VpCapabilities capabilities,const VpProfileProperties * pProfile,const char * pBlockName,VkFormat format,void * pNext)
```

[Разбор связанной реализации](symbols-1952.md#sym-1951927)

Комментарий исходника

```
Query the requirements of a format for a profile
```

<a id="sym-1950970"></a>

## vpGetProfileFormatStructureTypes

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_profiles.hpp, строка 600 · prototype

```
VPAPI_ATTR VkResult vpGetProfileFormatStructureTypes(VpCapabilities capabilities,const VpProfileProperties * pProfile,const char * pBlockName,uint32_t * pStructureTypeCount,VkStructureType * pStructureTypes)
```

[Разбор связанной реализации](symbols-1952.md#sym-1951931)

Комментарий исходника

```
Query the list of format structure types specified by the profile
```

<a id="sym-1950971"></a>

## vpGetProfileVideoProfiles

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_profiles.hpp, строка 611 · prototype

```
VPAPI_ATTR VkResult vpGetProfileVideoProfiles(VpCapabilities capabilities,const VpProfileProperties * pProfile,const char * pBlockName,uint32_t * pVideoProfileCount,VpVideoProfileProperties * pVideoProfiles)
```

[Разбор связанной реализации](symbols-1952.md#sym-1951932)

Комментарий исходника

```
Query the list of video profiles specified by the profile
```

<a id="sym-1950972"></a>

## vpGetProfileVideoProfileInfo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_profiles.hpp, строка 621 · prototype

```
VPAPI_ATTR VkResult vpGetProfileVideoProfileInfo(VpCapabilities capabilities,const VpProfileProperties * pProfile,const char * pBlockName,uint32_t videoProfileIndex,VkVideoProfileInfoKHR * pVideoProfileInfo)
```

[Разбор связанной реализации](symbols-1952.md#sym-1951933)

Комментарий исходника

```
Query the video profile info structures for a video profile defined by a profile
```

<a id="sym-1950973"></a>

## vpGetProfileVideoProfileInfoStructureTypes

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_profiles.hpp, строка 631 · prototype

```
VPAPI_ATTR VkResult vpGetProfileVideoProfileInfoStructureTypes(VpCapabilities capabilities,const VpProfileProperties * pProfile,const char * pBlockName,uint32_t videoProfileIndex,uint32_t * pStructureTypeCount,VkStructureType * pStructureTypes)
```

[Разбор связанной реализации](symbols-1952.md#sym-1951936)

Комментарий исходника

```
Query the list of video profile info structure types specified by the profile for a video profile
```

<a id="sym-1950974"></a>

## vpGetProfileVideoCapabilities

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_profiles.hpp, строка 642 · prototype

```
VPAPI_ATTR VkResult vpGetProfileVideoCapabilities(VpCapabilities capabilities,const VpProfileProperties * pProfile,const char * pBlockName,uint32_t videoProfileIndex,void * pNext)
```

[Разбор связанной реализации](symbols-1952.md#sym-1951934)

Комментарий исходника

```
Query the video capabilities requirements for a video profile defined by a profile
```

<a id="sym-1950975"></a>

## vpGetProfileVideoCapabilityStructureTypes

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_profiles.hpp, строка 652 · prototype

```
VPAPI_ATTR VkResult vpGetProfileVideoCapabilityStructureTypes(VpCapabilities capabilities,const VpProfileProperties * pProfile,const char * pBlockName,uint32_t videoProfileIndex,uint32_t * pStructureTypeCount,VkStructureType * pStructureTypes)
```

[Разбор связанной реализации](symbols-1952.md#sym-1951937)

Комментарий исходника

```
Query the list of video capability structure types specified by the profile for a video profile
```

<a id="sym-1950976"></a>

## vpGetProfileVideoFormatProperties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_profiles.hpp, строка 663 · prototype

```
VPAPI_ATTR VkResult vpGetProfileVideoFormatProperties(VpCapabilities capabilities,const VpProfileProperties * pProfile,const char * pBlockName,uint32_t videoProfileIndex,uint32_t * pPropertyCount,VkVideoFormatPropertiesKHR * pProperties)
```

[Разбор связанной реализации](symbols-1952.md#sym-1951935)

Комментарий исходника

```
Query the video format property requirements for a video profile defined by a profile
```

<a id="sym-1950977"></a>

## vpGetProfileVideoFormatStructureTypes

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_profiles.hpp, строка 674 · prototype

```
VPAPI_ATTR VkResult vpGetProfileVideoFormatStructureTypes(VpCapabilities capabilities,const VpProfileProperties * pProfile,const char * pBlockName,uint32_t videoProfileIndex,uint32_t * pStructureTypeCount,VkStructureType * pStructureTypes)
```

[Разбор связанной реализации](symbols-1952.md#sym-1951938)

Комментарий исходника

```
Query the list of video format property structure types specified by the profile for a video profile
```

<a id="sym-1950978"></a>

## VP_DEBUG_MESSAGE_CALLBACK

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_profiles.hpp, строка 696 · prototype

```
void VP_DEBUG_MESSAGE_CALLBACK(const char *)
```

[Одноимённые определения макроса](macros.md#macro-2022)

<a id="sym-1950979"></a>

## detail::FormatString

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_profiles.hpp, строка 707 · function

```
VPAPI_ATTR std::string detail::FormatString(const char * message,...)
```

Границы Ctags · строки 707–721

```
708 Объявляет — std::size_t const STRING_BUFFER(4096);
710 Вызывает assert(message != nullptr)
711 Вызывает assert(strlen(message) >= 1 && strlen(message) < STRING_BUFFER)
713 Объявляет — char buffer[STRING_BUFFER];
714 Объявляет — va_list list;
716 Вызывает va_start(list, message)
717 Вызывает vsnprintf(buffer, STRING_BUFFER, message, list)
718 Вызывает va_end(list)
720 Возвращает buffer
```

<a id="sym-1950980"></a>

## detail::vpGetStructure

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_profiles.hpp, строка 723 · function

```
VPAPI_ATTR const void * detail::vpGetStructure(const void * pNext,VkStructureType type)
```

AST · строки 723–730

```
724 Объявляет — const VkBaseOutStructure* p = static_cast<const VkBaseOutStructure*>(pNext);
725 Цикл с условием — while (p != nullptr)
726   Если (p->sType == type)
726     Возвращает p
727   Записывает в p значение p->pNext
729 Возвращает nullptr
```

<a id="sym-1950981"></a>

## detail::vpGetStructure

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_profiles.hpp, строка 732 · function

```
VPAPI_ATTR void * detail::vpGetStructure(void * pNext,VkStructureType type)
```

AST · строки 732–739

```
733 Объявляет — VkBaseOutStructure* p = static_cast<VkBaseOutStructure*>(pNext);
734 Цикл с условием — while (p != nullptr)
735   Если (p->sType == type)
735     Возвращает p
736   Записывает в p значение p->pNext
738 Возвращает nullptr
```

<a id="sym-1950982"></a>

## detail::vpExtractStructure

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_profiles.hpp, строка 741 · function

```
VPAPI_ATTR VkBaseOutStructure * detail::vpExtractStructure(VkPhysicalDeviceFeatures2KHR * pFeatures,VkStructureType structureType)
```

Границы Ctags · строки 741–769

```
742 Если (structureType == VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_FEATURES_2_KHR)
743   Возвращает nullptr
746 Объявляет — VkBaseOutStructure* current = reinterpret_cast<VkBaseOutStructure*>(pFeatures);
747 Объявляет — VkBaseOutStructure* previous = nullptr;
748 Объявляет — VkBaseOutStructure* found = nullptr;
750 Цикл с условием — while (current != nullptr)
751   Если (structureType == current->sType)
752     Записывает в found значение current
753     Если (previous != nullptr)
754       Записывает в previous->pNext значение current->pNext
756     Записывает в current значение nullptr
757   Иначе
758     Записывает в previous значение current
759     Записывает в current значение current->pNext
763 Если (found != nullptr)
764   Записывает в found->pNext значение nullptr
765   Возвращает found
766 Иначе
767   Возвращает nullptr
```

<a id="sym-1950983"></a>

## detail::GatherStructureTypes

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_profiles.hpp, строка 771 · function

```
VPAPI_ATTR void detail::GatherStructureTypes(std::vector<VkStructureType> & structureTypes,VkBaseOutStructure * pNext)
```

AST · строки 771–779

```
772 Цикл с условием — while (pNext)
773   Если (std::find(structureTypes.begin(), structureTypes.end(), pNext->sType) == structureTypes.end())
774     Вызывает structureTypes.push_back(pNext->sType)
777   Записывает в pNext значение pNext->pNext
```

<a id="sym-1950984"></a>

## detail::isMultiple

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_profiles.hpp, строка 781 · function

```
VPAPI_ATTR bool detail::isMultiple(double source,double multiple)
```

AST · строки 781–784

```
782 Объявляет — double mod = std::fmod(source, multiple);
783 Возвращает std::abs(mod) < 0.0001
```

<a id="sym-1950985"></a>

## detail::isPowerOfTwo

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_profiles.hpp, строка 786 · function

```
VPAPI_ATTR bool detail::isPowerOfTwo(double source)
```

AST · строки 786–792

```
787 Объявляет — double mod = std::fmod(source, 1.0);
788 Если (std::abs(mod) >= 0.0001)
788   Возвращает false
790 Объявляет — std::uint64_t value = static_cast<std::uint64_t>(std::abs(source));
791 Возвращает !(value & (value - static_cast<std::uint64_t>(1)))
```

<a id="sym-1950986"></a>

## detail::vpCheckFlags

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_profiles.hpp, строка 924 · function

```
VPAPI_ATTR bool detail::vpCheckFlags(const T & actual,const uint64_t expected)
```

AST · строки 924–926

```
925 Возвращает (actual & expected) == expected
```

<a id="sym-1950987"></a>

## detail::vpForEachMatchingVideoProfiles

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_profiles.hpp, строка 930 · function

```
VPAPI_ATTR void detail::vpForEachMatchingVideoProfiles(VkVideoProfileInfoKHR * pVideoProfileInfo,void * pUser,PFN_vpStructChainerCb pfnCb)
```

AST · строки 930–1086

```
934 Объявляет — const VkVideoChromaSubsamplingFlagsKHR chroma_subsampling_list[] = { VK_VIDEO_CHROMA_SUBSAMPLING_420_BIT_KHR, VK_VIDEO_CHROMA_SUBSAMPLING_422_BIT_KHR, VK_VIDEO_CHROMA_SUBSAMPLING_444_BIT_KHR, VK_VIDEO_CHROMA_SUBSAMPLING_MONOCHROME_BIT_KHR };
940 Объявляет — const VkVideoComponentBitDepthFlagsKHR bit_depth_list[] = { VK_VIDEO_COMPONENT_BIT_DEPTH_8_BIT_KHR, VK_VIDEO_COMPONENT_BIT_DEPTH_10_BIT_KHR, VK_VIDEO_COMPONENT_BIT_DEPTH_12_BIT_KHR };
945 Цикл — for (size_t chromaSubsampling_idx = 0; chromaSubsampling_idx < std::size(chroma_subsampling_list); ++chromaSubsampling_idx)
946   Записывает в pVideoProfileInfo->chromaSubsampling значение chroma_subsampling_list[chromaSubsampling_idx]
947   Цикл — for (size_t lumaBitDepth_idx = 0; lumaBitDepth_idx < std::size(bit_depth_list); ++lumaBitDepth_idx)
948     Записывает в pVideoProfileInfo->lumaBitDepth значение bit_depth_list[lumaBitDepth_idx]
949     Цикл — for (size_t chromaBitDepth_idx = 0; chromaBitDepth_idx < std::size(bit_depth_list); ++chromaBitDepth_idx)
950       Записывает в pVideoProfileInfo->chromaBitDepth значение bit_depth_list[chromaBitDepth_idx]
952       Записывает в pVideoProfileInfo->pNext значение nullptr
953       Записывает в pVideoProfileInfo->videoCodecOperation значение VK_VIDEO_CODEC_OPERATION_DECODE_H264_BIT_KHR
954       Объявляет — VkVideoDecodeH264ProfileInfoKHR var_VideoDecodeH264ProfileInfoKHR = { VK_STRUCTURE_TYPE_VIDEO_DECODE_H264_PROFILE_INFO_KHR };
955       Записывает в var_VideoDecodeH264ProfileInfoKHR.pNext значение pVideoProfileInfo->pNext
956       Записывает в pVideoProfileInfo->pNext значение &var_VideoDecodeH264ProfileInfoKHR
957       Записывает в var_VideoDecodeH264ProfileInfoKHR.stdProfileIdc значение STD_VIDEO_H264_PROFILE_IDC_BASELINE
958       Записывает в var_VideoDecodeH264ProfileInfoKHR.pictureLayout значение VK_VIDEO_DECODE_H264_PICTURE_LAYOUT_PROGRESSIVE_KHR
959       Вызывает pfnCb(reinterpret_cast<VkBaseOutStructure*>(pVideoProfileInfo), pUser)
960       Записывает в var_VideoDecodeH264ProfileInfoKHR.stdProfileIdc значение STD_VIDEO_H264_PROFILE_IDC_MAIN
961       Вызывает pfnCb(reinterpret_cast<VkBaseOutStructure*>(pVideoProfileInfo), pUser)
962       Записывает в var_VideoDecodeH264ProfileInfoKHR.stdProfileIdc значение STD_VIDEO_H264_PROFILE_IDC_HIGH
963       Вызывает pfnCb(reinterpret_cast<VkBaseOutStructure*>(pVideoProfileInfo), pUser)
964       Записывает в var_VideoDecodeH264ProfileInfoKHR.stdProfileIdc значение STD_VIDEO_H264_PROFILE_IDC_HIGH_444_PREDICTIVE
965       Вызывает pfnCb(reinterpret_cast<VkBaseOutStructure*>(pVideoProfileInfo), pUser)
966       Записывает в var_VideoDecodeH264ProfileInfoKHR.stdProfileIdc значение STD_VIDEO_H264_PROFILE_IDC_BASELINE
967       Записывает в var_VideoDecodeH264ProfileInfoKHR.pictureLayout значение VK_VIDEO_DECODE_H264_PICTURE_LAYOUT_INTERLACED_INTERLEAVED_LINES_BIT_KHR
968       Вызывает pfnCb(reinterpret_cast<VkBaseOutStructure*>(pVideoProfileInfo), pUser)
969       Записывает в var_VideoDecodeH264ProfileInfoKHR.stdProfileIdc значение STD_VIDEO_H264_PROFILE_IDC_MAIN
970       Вызывает pfnCb(reinterpret_cast<VkBaseOutStructure*>(pVideoProfileInfo), pUser)
971       Записывает в var_VideoDecodeH264ProfileInfoKHR.stdProfileIdc значение STD_VIDEO_H264_PROFILE_IDC_HIGH
972       Вызывает pfnCb(reinterpret_cast<VkBaseOutStructure*>(pVideoProfileInfo), pUser)
973       Записывает в var_VideoDecodeH264ProfileInfoKHR.stdProfileIdc значение STD_VIDEO_H264_PROFILE_IDC_HIGH_444_PREDICTIVE
974       Вызывает pfnCb(reinterpret_cast<VkBaseOutStructure*>(pVideoProfileInfo), pUser)
975       Записывает в var_VideoDecodeH264ProfileInfoKHR.stdProfileIdc значение STD_VIDEO_H264_PROFILE_IDC_BASELINE
976       Записывает в var_VideoDecodeH264ProfileInfoKHR.pictureLayout значение VK_VIDEO_DECODE_H264_PICTURE_LAYOUT_INTERLACED_SEPARATE_PLANES_BIT_KHR
977       Вызывает pfnCb(reinterpret_cast<VkBaseOutStructure*>(pVideoProfileInfo), pUser)
978       Записывает в var_VideoDecodeH264ProfileInfoKHR.stdProfileIdc значение STD_VIDEO_H264_PROFILE_IDC_MAIN
979       Вызывает pfnCb(reinterpret_cast<VkBaseOutStructure*>(pVideoProfileInfo), pUser)
980       Записывает в var_VideoDecodeH264ProfileInfoKHR.stdProfileIdc значение STD_VIDEO_H264_PROFILE_IDC_HIGH
981       Вызывает pfnCb(reinterpret_cast<VkBaseOutStructure*>(pVideoProfileInfo), pUser)
982       Записывает в var_VideoDecodeH264ProfileInfoKHR.stdProfileIdc значение STD_VIDEO_H264_PROFILE_IDC_HIGH_444_PREDICTIVE
983       Вызывает pfnCb(reinterpret_cast<VkBaseOutStructure*>(pVideoProfileInfo), pUser)
986       Записывает в pVideoProfileInfo->pNext значение nullptr
987       Записывает в pVideoProfileInfo->videoCodecOperation значение VK_VIDEO_CODEC_OPERATION_DECODE_H265_BIT_KHR
988       Объявляет — VkVideoDecodeH265ProfileInfoKHR var_VideoDecodeH265ProfileInfoKHR = { VK_STRUCTURE_TYPE_VIDEO_DECODE_H265_PROFILE_INFO_KHR };
989       Записывает в var_VideoDecodeH265ProfileInfoKHR.pNext значение pVideoProfileInfo->pNext
990       Записывает в pVideoProfileInfo->pNext значение &var_VideoDecodeH265ProfileInfoKHR
991       Записывает в var_VideoDecodeH265ProfileInfoKHR.stdProfileIdc значение STD_VIDEO_H265_PROFILE_IDC_MAIN
992       Вызывает pfnCb(reinterpret_cast<VkBaseOutStructure*>(pVideoProfileInfo), pUser)
993       Записывает в var_VideoDecodeH265ProfileInfoKHR.stdProfileIdc значение STD_VIDEO_H265_PROFILE_IDC_MAIN_10
994       Вызывает pfnCb(reinterpret_cast<VkBaseOutStructure*>(pVideoProfileInfo), pUser)
995       Записывает в var_VideoDecodeH265ProfileInfoKHR.stdProfileIdc значение STD_VIDEO_H265_PROFILE_IDC_MAIN_STILL_PICTURE
996       Вызывает pfnCb(reinterpret_cast<VkBaseOutStructure*>(pVideoProfileInfo), pUser)
997       Записывает в var_VideoDecodeH265ProfileInfoKHR.stdProfileIdc значение STD_VIDEO_H265_PROFILE_IDC_FORMAT_RANGE_EXTENSIONS
998       Вызывает pfnCb(reinterpret_cast<VkBaseOutStructure*>(pVideoProfileInfo), pUser)
999       Записывает в var_VideoDecodeH265ProfileInfoKHR.stdProfileIdc значение STD_VIDEO_H265_PROFILE_IDC_SCC_EXTENSIONS
1000       Вызывает pfnCb(reinterpret_cast<VkBaseOutStructure*>(pVideoProfileInfo), pUser)
1003       Записывает в pVideoProfileInfo->pNext значение nullptr
1004       Записывает в pVideoProfileInfo->videoCodecOperation значение VK_VIDEO_CODEC_OPERATION_DECODE_VP9_BIT_KHR
1005       Объявляет — VkVideoDecodeVP9ProfileInfoKHR var_VideoDecodeVP9ProfileInfoKHR = { VK_STRUCTURE_TYPE_VIDEO_DECODE_VP9_PROFILE_INFO_KHR };
1006       Записывает в var_VideoDecodeVP9ProfileInfoKHR.pNext значение pVideoProfileInfo->pNext
1007       Записывает в pVideoProfileInfo->pNext значение &var_VideoDecodeVP9ProfileInfoKHR
1008       Записывает в var_VideoDecodeVP9ProfileInfoKHR.stdProfile значение STD_VIDEO_VP9_PROFILE_0
1009       Вызывает pfnCb(reinterpret_cast<VkBaseOutStructure*>(pVideoProfileInfo), pUser)
1010       Записывает в var_VideoDecodeVP9ProfileInfoKHR.stdProfile значение STD_VIDEO_VP9_PROFILE_1
1011       Вызывает pfnCb(reinterpret_cast<VkBaseOutStructure*>(pVideoProfileInfo), pUser)
1012       Записывает в var_VideoDecodeVP9ProfileInfoKHR.stdProfile значение STD_VIDEO_VP9_PROFILE_2
1013       Вызывает pfnCb(reinterpret_cast<VkBaseOutStructure*>(pVideoProfileInfo), pUser)
1014       Записывает в var_VideoDecodeVP9ProfileInfoKHR.stdProfile значение STD_VIDEO_VP9_PROFILE_3
1015       Вызывает pfnCb(reinterpret_cast<VkBaseOutStructure*>(pVideoProfileInfo), pUser)
1018       Записывает в pVideoProfileInfo->pNext значение nullptr
1019       Записывает в pVideoProfileInfo->videoCodecOperation значение VK_VIDEO_CODEC_OPERATION_DECODE_AV1_BIT_KHR
1020       Объявляет — VkVideoDecodeAV1ProfileInfoKHR var_VideoDecodeAV1ProfileInfoKHR = { VK_STRUCTURE_TYPE_VIDEO_DECODE_AV1_PROFILE_INFO_KHR };
1021       Записывает в var_VideoDecodeAV1ProfileInfoKHR.pNext значение pVideoProfileInfo->pNext
1022       Записывает в pVideoProfileInfo->pNext значение &var_VideoDecodeAV1ProfileInfoKHR
1023       Записывает в var_VideoDecodeAV1ProfileInfoKHR.stdProfile значение STD_VIDEO_AV1_PROFILE_MAIN
1024       Записывает в var_VideoDecodeAV1ProfileInfoKHR.filmGrainSupport значение VK_TRUE
1025       Вызывает pfnCb(reinterpret_cast<VkBaseOutStructure*>(pVideoProfileInfo), pUser)
1026       Записывает в var_VideoDecodeAV1ProfileInfoKHR.stdProfile значение STD_VIDEO_AV1_PROFILE_HIGH
1027       Вызывает pfnCb(reinterpret_cast<VkBaseOutStructure*>(pVideoProfileInfo), pUser)
1028       Записывает в var_VideoDecodeAV1ProfileInfoKHR.stdProfile значение STD_VIDEO_AV1_PROFILE_PROFESSIONAL
1029       Вызывает pfnCb(reinterpret_cast<VkBaseOutStructure*>(pVideoProfileInfo), pUser)
1030       Записывает в var_VideoDecodeAV1ProfileInfoKHR.stdProfile значение STD_VIDEO_AV1_PROFILE_MAIN
1031       Записывает в var_VideoDecodeAV1ProfileInfoKHR.filmGrainSupport значение VK_FALSE
1032       Вызывает pfnCb(reinterpret_cast<VkBaseOutStructure*>(pVideoProfileInfo), pUser)
1033       Записывает в var_VideoDecodeAV1ProfileInfoKHR.stdProfile значение STD_VIDEO_AV1_PROFILE_HIGH
1034       Вызывает pfnCb(reinterpret_cast<VkBaseOutStructure*>(pVideoProfileInfo), pUser)
1035       Записывает в var_VideoDecodeAV1ProfileInfoKHR.stdProfile значение STD_VIDEO_AV1_PROFILE_PROFESSIONAL
1036       Вызывает pfnCb(reinterpret_cast<VkBaseOutStructure*>(pVideoProfileInfo), pUser)
1039       Записывает в pVideoProfileInfo->pNext значение nullptr
1040       Записывает в pVideoProfileInfo->videoCodecOperation значение VK_VIDEO_CODEC_OPERATION_ENCODE_H264_BIT_KHR
1041       Объявляет — VkVideoEncodeH264ProfileInfoKHR var_VideoEncodeH264ProfileInfoKHR = { VK_STRUCTURE_TYPE_VIDEO_ENCODE_H264_PROFILE_INFO_KHR };
1042       Записывает в var_VideoEncodeH264ProfileInfoKHR.pNext значение pVideoProfileInfo->pNext
1043       Записывает в pVideoProfileInfo->pNext значение &var_VideoEncodeH264ProfileInfoKHR
1044       Записывает в var_VideoEncodeH264ProfileInfoKHR.stdProfileIdc значение STD_VIDEO_H264_PROFILE_IDC_BASELINE
1045       Вызывает pfnCb(reinterpret_cast<VkBaseOutStructure*>(pVideoProfileInfo), pUser)
1046       Записывает в var_VideoEncodeH264ProfileInfoKHR.stdProfileIdc значение STD_VIDEO_H264_PROFILE_IDC_MAIN
1047       Вызывает pfnCb(reinterpret_cast<VkBaseOutStructure*>(pVideoProfileInfo), pUser)
1048       Записывает в var_VideoEncodeH264ProfileInfoKHR.stdProfileIdc значение STD_VIDEO_H264_PROFILE_IDC_HIGH
1049       Вызывает pfnCb(reinterpret_cast<VkBaseOutStructure*>(pVideoProfileInfo), pUser)
1050       Записывает в var_VideoEncodeH264ProfileInfoKHR.stdProfileIdc значение STD_VIDEO_H264_PROFILE_IDC_HIGH_444_PREDICTIVE
1051       Вызывает pfnCb(reinterpret_cast<VkBaseOutStructure*>(pVideoProfileInfo), pUser)
1054       Записывает в pVideoProfileInfo->pNext значение nullptr
1055       Записывает в pVideoProfileInfo->videoCodecOperation значение VK_VIDEO_CODEC_OPERATION_ENCODE_H265_BIT_KHR
1056       Объявляет — VkVideoEncodeH265ProfileInfoKHR var_VideoEncodeH265ProfileInfoKHR = { VK_STRUCTURE_TYPE_VIDEO_ENCODE_H265_PROFILE_INFO_KHR };
1057       Записывает в var_VideoEncodeH265ProfileInfoKHR.pNext значение pVideoProfileInfo->pNext
1058       Записывает в pVideoProfileInfo->pNext значение &var_VideoEncodeH265ProfileInfoKHR
1059       Записывает в var_VideoEncodeH265ProfileInfoKHR.stdProfileIdc значение STD_VIDEO_H265_PROFILE_IDC_MAIN
1060       Вызывает pfnCb(reinterpret_cast<VkBaseOutStructure*>(pVideoProfileInfo), pUser)
1061       Записывает в var_VideoEncodeH265ProfileInfoKHR.stdProfileIdc значение STD_VIDEO_H265_PROFILE_IDC_MAIN_10
1062       Вызывает pfnCb(reinterpret_cast<VkBaseOutStructure*>(pVideoProfileInfo), pUser)
1063       Записывает в var_VideoEncodeH265ProfileInfoKHR.stdProfileIdc значение STD_VIDEO_H265_PROFILE_IDC_MAIN_STILL_PICTURE
1064       Вызывает pfnCb(reinterpret_cast<VkBaseOutStructure*>(pVideoProfileInfo), pUser)
1065       Записывает в var_VideoEncodeH265ProfileInfoKHR.stdProfileIdc значение STD_VIDEO_H265_PROFILE_IDC_FORMAT_RANGE_EXTENSIONS
1066       Вызывает pfnCb(reinterpret_cast<VkBaseOutStructure*>(pVideoProfileInfo), pUser)
1067       Записывает в var_VideoEncodeH265ProfileInfoKHR.stdProfileIdc значение STD_VIDEO_H265_PROFILE_IDC_SCC_EXTENSIONS
1068       Вызывает pfnCb(reinterpret_cast<VkBaseOutStructure*>(pVideoProfileInfo), pUser)
1071       Записывает в pVideoProfileInfo->pNext значение nullptr
1072       Записывает в pVideoProfileInfo->videoCodecOperation значение VK_VIDEO_CODEC_OPERATION_ENCODE_AV1_BIT_KHR
1073       Объявляет — VkVideoEncodeAV1ProfileInfoKHR var_VideoEncodeAV1ProfileInfoKHR = { VK_STRUCTURE_TYPE_VIDEO_ENCODE_AV1_PROFILE_INFO_KHR };
1074       Записывает в var_VideoEncodeAV1ProfileInfoKHR.pNext значение pVideoProfileInfo->pNext
1075       Записывает в pVideoProfileInfo->pNext значение &var_VideoEncodeAV1ProfileInfoKHR
1076       Записывает в var_VideoEncodeAV1ProfileInfoKHR.stdProfile значение STD_VIDEO_AV1_PROFILE_MAIN
1077       Вызывает pfnCb(reinterpret_cast<VkBaseOutStructure*>(pVideoProfileInfo), pUser)
1078       Записывает в var_VideoEncodeAV1ProfileInfoKHR.stdProfile значение STD_VIDEO_AV1_PROFILE_HIGH
1079       Вызывает pfnCb(reinterpret_cast<VkBaseOutStructure*>(pVideoProfileInfo), pUser)
1080       Записывает в var_VideoEncodeAV1ProfileInfoKHR.stdProfile значение STD_VIDEO_AV1_PROFILE_PROFESSIONAL
1081       Вызывает pfnCb(reinterpret_cast<VkBaseOutStructure*>(pVideoProfileInfo), pUser)
```

<a id="sym-1950988"></a>

## detail::VP_KHR_ROADMAP_2022::__anon3d87c05c0102

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_profiles.hpp, строка 1110 · function

```
detail::VP_KHR_ROADMAP_2022::__anon3d87c05c0102()
```

Лямбда AST · строки 1110–1187

```
1110 Захват лямбды — []
1110 Операция — (void)p
1111 Выбор ветви — switch (p->sType)
1112   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_FEATURES_2_KHR
1113     Объявляет — VkPhysicalDeviceFeatures2KHR* s = static_cast<VkPhysicalDeviceFeatures2KHR*>(static_cast<void*>(p));
1114     Записывает в s->features.depthBiasClamp значение VK_TRUE
1115     Записывает в s->features.depthClamp значение VK_TRUE
1116     Записывает в s->features.drawIndirectFirstInstance значение VK_TRUE
1117     Записывает в s->features.fragmentStoresAndAtomics значение VK_TRUE
1118     Записывает в s->features.fullDrawIndexUint32 значение VK_TRUE
1119     Записывает в s->features.imageCubeArray значение VK_TRUE
1120     Записывает в s->features.independentBlend значение VK_TRUE
1121     Записывает в s->features.occlusionQueryPrecise значение VK_TRUE
1122     Записывает в s->features.robustBufferAccess значение VK_TRUE
1123     Записывает в s->features.sampleRateShading значение VK_TRUE
1124     Записывает в s->features.samplerAnisotropy значение VK_TRUE
1125     Записывает в s->features.shaderSampledImageArrayDynamicIndexing значение VK_TRUE
1126     Записывает в s->features.shaderStorageBufferArrayDynamicIndexing значение VK_TRUE
1127     Записывает в s->features.shaderStorageImageArrayDynamicIndexing значение VK_TRUE
1128     Записывает в s->features.shaderStorageImageExtendedFormats значение VK_TRUE
1129     Записывает в s->features.shaderUniformBufferArrayDynamicIndexing значение VK_TRUE
1130     Выходит из ближайшего цикла или switch — break;
1131   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VULKAN_1_1_FEATURES
1132     Объявляет — VkPhysicalDeviceVulkan11Features* s = static_cast<VkPhysicalDeviceVulkan11Features*>(static_cast<void*>(p));
1133     Записывает в s->multiview значение VK_TRUE
1134     Записывает в s->samplerYcbcrConversion значение VK_TRUE
1135     Выходит из ближайшего цикла или switch — break;
1136   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VULKAN_1_2_FEATURES
1137     Объявляет — VkPhysicalDeviceVulkan12Features* s = static_cast<VkPhysicalDeviceVulkan12Features*>(static_cast<void*>(p));
1138     Записывает в s->bufferDeviceAddress значение VK_TRUE
1139     Записывает в s->descriptorBindingPartiallyBound значение VK_TRUE
1140     Записывает в s->descriptorBindingSampledImageUpdateAfterBind значение VK_TRUE
1141     Записывает в s->descriptorBindingStorageBufferUpdateAfterBind значение VK_TRUE
1142     Записывает в s->descriptorBindingStorageImageUpdateAfterBind значение VK_TRUE
1143     Записывает в s->descriptorBindingStorageTexelBufferUpdateAfterBind значение VK_TRUE
1144     Записывает в s->descriptorBindingUniformTexelBufferUpdateAfterBind значение VK_TRUE
1145     Записывает в s->descriptorBindingUpdateUnusedWhilePending значение VK_TRUE
1146     Записывает в s->descriptorBindingVariableDescriptorCount значение VK_TRUE
1147     Записывает в s->descriptorIndexing значение VK_TRUE
1148     Записывает в s->hostQueryReset значение VK_TRUE
1149     Записывает в s->imagelessFramebuffer значение VK_TRUE
1150     Записывает в s->runtimeDescriptorArray значение VK_TRUE
1151     Записывает в s->samplerMirrorClampToEdge значение VK_TRUE
1152     Записывает в s->scalarBlockLayout значение VK_TRUE
1153     Записывает в s->separateDepthStencilLayouts значение VK_TRUE
1154     Записывает в s->shaderSampledImageArrayNonUniformIndexing значение VK_TRUE
1155     Записывает в s->shaderStorageBufferArrayNonUniformIndexing значение VK_TRUE
1156     Записывает в s->shaderStorageImageArrayNonUniformIndexing значение VK_TRUE
1157     Записывает в s->shaderStorageTexelBufferArrayDynamicIndexing значение VK_TRUE
1158     Записывает в s->shaderStorageTexelBufferArrayNonUniformIndexing значение VK_TRUE
1159     Записывает в s->shaderSubgroupExtendedTypes значение VK_TRUE
1160     Записывает в s->shaderUniformBufferArrayNonUniformIndexing значение VK_TRUE
1161     Записывает в s->shaderUniformTexelBufferArrayDynamicIndexing значение VK_TRUE
1162     Записывает в s->shaderUniformTexelBufferArrayNonUniformIndexing значение VK_TRUE
1163     Записывает в s->subgroupBroadcastDynamicId значение VK_TRUE
1164     Записывает в s->timelineSemaphore значение VK_TRUE
1165     Записывает в s->uniformBufferStandardLayout значение VK_TRUE
1166     Записывает в s->vulkanMemoryModel значение VK_TRUE
1167     Записывает в s->vulkanMemoryModelDeviceScope значение VK_TRUE
1168     Выходит из ближайшего цикла или switch — break;
1169   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VULKAN_1_3_FEATURES
1170     Объявляет — VkPhysicalDeviceVulkan13Features* s = static_cast<VkPhysicalDeviceVulkan13Features*>(static_cast<void*>(p));
1171     Записывает в s->computeFullSubgroups значение VK_TRUE
1172     Записывает в s->descriptorBindingInlineUniformBlockUpdateAfterBind значение VK_TRUE
1173     Записывает в s->dynamicRendering значение VK_TRUE
1174     Записывает в s->inlineUniformBlock значение VK_TRUE
1175     Записывает в s->maintenance4 значение VK_TRUE
1176     Записывает в s->pipelineCreationCacheControl значение VK_TRUE
1177     Записывает в s->robustImageAccess значение VK_TRUE
1178     Записывает в s->shaderDemoteToHelperInvocation значение VK_TRUE
1179     Записывает в s->shaderIntegerDotProduct значение VK_TRUE
1180     Записывает в s->shaderTerminateInvocation значение VK_TRUE
1181     Записывает в s->shaderZeroInitializeWorkgroupMemory значение VK_TRUE
1182     Записывает в s->subgroupSizeControl значение VK_TRUE
1183     Записывает в s->synchronization2 значение VK_TRUE
1184     Выходит из ближайшего цикла или switch — break;
1185   Ветка default
1185     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1950989"></a>

## detail::VP_KHR_ROADMAP_2022::__anon3d87c05c0202

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_profiles.hpp, строка 1188 · function

```
bool detail::VP_KHR_ROADMAP_2022::__anon3d87c05c0202()
```

Лямбда AST · строки 1188–1267

```
1188 Захват лямбды — []
1188 Операция — (void)p
1189 Объявляет — bool ret = true;
1190 Выбор ветви — switch (p->sType)
1191   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_FEATURES_2_KHR
1192     Объявляет — VkPhysicalDeviceFeatures2KHR* prettify_VkPhysicalDeviceFeatures2KHR = static_cast<VkPhysicalDeviceFeatures2KHR*>(static_cast<void*>(p));
1193     Записывает в ret значение ret && (prettify_VkPhysicalDeviceFeatures2KHR->features.depthBiasClamp == VK_TRUE)
1193     Вызывает VP_DEBUG_COND_MSG(!(prettify_VkPhysicalDeviceFeatures2KHR->features.depthBiasClamp == VK_TRUE), "Unsupported feature condition: VkPhysicalDeviceFeatures2KHR::features.depthBiasClamp == VK_TRUE")
1194     Записывает в ret значение ret && (prettify_VkPhysicalDeviceFeatures2KHR->features.depthClamp == VK_TRUE)
1194     Вызывает VP_DEBUG_COND_MSG(!(prettify_VkPhysicalDeviceFeatures2KHR->features.depthClamp == VK_TRUE), "Unsupported feature condition: VkPhysicalDeviceFeatures2KHR::features.depthClamp == VK_TRUE")
1195     Записывает в ret значение ret && (prettify_VkPhysicalDeviceFeatures2KHR->features.drawIndirectFirstInstance == VK_TRUE)
1195     Вызывает VP_DEBUG_COND_MSG(!(prettify_VkPhysicalDeviceFeatures2KHR->features.drawIndirectFirstInstance == VK_TRUE), "Unsupported feature condition: VkPhysicalDeviceFeatures2KHR::features.drawIndirectFirstInstance == VK_TRUE")
1196     Записывает в ret значение ret && (prettify_VkPhysicalDeviceFeatures2KHR->features.fragmentStoresAndAtomics == VK_TRUE)
1196     Вызывает VP_DEBUG_COND_MSG(!(prettify_VkPhysicalDeviceFeatures2KHR->features.fragmentStoresAndAtomics == VK_TRUE), "Unsupported feature condition: VkPhysicalDeviceFeatures2KHR::features.fragmentStoresAndAtomics == VK_TRUE")
1197     Записывает в ret значение ret && (prettify_VkPhysicalDeviceFeatures2KHR->features.fullDrawIndexUint32 == VK_TRUE)
1197     Вызывает VP_DEBUG_COND_MSG(!(prettify_VkPhysicalDeviceFeatures2KHR->features.fullDrawIndexUint32 == VK_TRUE), "Unsupported feature condition: VkPhysicalDeviceFeatures2KHR::features.fullDrawIndexUint32 == VK_TRUE")
1198     Записывает в ret значение ret && (prettify_VkPhysicalDeviceFeatures2KHR->features.imageCubeArray == VK_TRUE)
1198     Вызывает VP_DEBUG_COND_MSG(!(prettify_VkPhysicalDeviceFeatures2KHR->features.imageCubeArray == VK_TRUE), "Unsupported feature condition: VkPhysicalDeviceFeatures2KHR::features.imageCubeArray == VK_TRUE")
1199     Записывает в ret значение ret && (prettify_VkPhysicalDeviceFeatures2KHR->features.independentBlend == VK_TRUE)
1199     Вызывает VP_DEBUG_COND_MSG(!(prettify_VkPhysicalDeviceFeatures2KHR->features.independentBlend == VK_TRUE), "Unsupported feature condition: VkPhysicalDeviceFeatures2KHR::features.independentBlend == VK_TRUE")
1200     Записывает в ret значение ret && (prettify_VkPhysicalDeviceFeatures2KHR->features.occlusionQueryPrecise == VK_TRUE)
1200     Вызывает VP_DEBUG_COND_MSG(!(prettify_VkPhysicalDeviceFeatures2KHR->features.occlusionQueryPrecise == VK_TRUE), "Unsupported feature condition: VkPhysicalDeviceFeatures2KHR::features.occlusionQueryPrecise == VK_TRUE")
1201     Записывает в ret значение ret && (prettify_VkPhysicalDeviceFeatures2KHR->features.robustBufferAccess == VK_TRUE)
1201     Вызывает VP_DEBUG_COND_MSG(!(prettify_VkPhysicalDeviceFeatures2KHR->features.robustBufferAccess == VK_TRUE), "Unsupported feature condition: VkPhysicalDeviceFeatures2KHR::features.robustBufferAccess == VK_TRUE")
1202     Записывает в ret значение ret && (prettify_VkPhysicalDeviceFeatures2KHR->features.sampleRateShading == VK_TRUE)
1202     Вызывает VP_DEBUG_COND_MSG(!(prettify_VkPhysicalDeviceFeatures2KHR->features.sampleRateShading == VK_TRUE), "Unsupported feature condition: VkPhysicalDeviceFeatures2KHR::features.sampleRateShading == VK_TRUE")
1203     Записывает в ret значение ret && (prettify_VkPhysicalDeviceFeatures2KHR->features.samplerAnisotropy == VK_TRUE)
1203     Вызывает VP_DEBUG_COND_MSG(!(prettify_VkPhysicalDeviceFeatures2KHR->features.samplerAnisotropy == VK_TRUE), "Unsupported feature condition: VkPhysicalDeviceFeatures2KHR::features.samplerAnisotropy == VK_TRUE")
1204     Записывает в ret значение ret && (prettify_VkPhysicalDeviceFeatures2KHR->features.shaderSampledImageArrayDynamicIndexing == VK_TRUE)
1204     Вызывает VP_DEBUG_COND_MSG(!(prettify_VkPhysicalDeviceFeatures2KHR->features.shaderSampledImageArrayDynamicIndexing == VK_TRUE), "Unsupported feature condition: VkPhysicalDeviceFeatures2KHR::features.shaderSampledImageArrayDynamicIndexing == VK_TRUE")
1205     Записывает в ret значение ret && (prettify_VkPhysicalDeviceFeatures2KHR->features.shaderStorageBufferArrayDynamicIndexing == VK_TRUE)
1205     Вызывает VP_DEBUG_COND_MSG(!(prettify_VkPhysicalDeviceFeatures2KHR->features.shaderStorageBufferArrayDynamicIndexing == VK_TRUE), "Unsupported feature condition: VkPhysicalDeviceFeatures2KHR::features.shaderStorageBufferArrayDynamicIndexing == VK_TRUE")
1206     Записывает в ret значение ret && (prettify_VkPhysicalDeviceFeatures2KHR->features.shaderStorageImageArrayDynamicIndexing == VK_TRUE)
1206     Вызывает VP_DEBUG_COND_MSG(!(prettify_VkPhysicalDeviceFeatures2KHR->features.shaderStorageImageArrayDynamicIndexing == VK_TRUE), "Unsupported feature condition: VkPhysicalDeviceFeatures2KHR::features.shaderStorageImageArrayDynamicIndexing == VK_TRUE")
1207     Записывает в ret значение ret && (prettify_VkPhysicalDeviceFeatures2KHR->features.shaderStorageImageExtendedFormats == VK_TRUE)
1207     Вызывает VP_DEBUG_COND_MSG(!(prettify_VkPhysicalDeviceFeatures2KHR->features.shaderStorageImageExtendedFormats == VK_TRUE), "Unsupported feature condition: VkPhysicalDeviceFeatures2KHR::features.shaderStorageImageExtendedFormats == VK_TRUE")
1208     Записывает в ret значение ret && (prettify_VkPhysicalDeviceFeatures2KHR->features.shaderUniformBufferArrayDynamicIndexing == VK_TRUE)
1208     Вызывает VP_DEBUG_COND_MSG(!(prettify_VkPhysicalDeviceFeatures2KHR->features.shaderUniformBufferArrayDynamicIndexing == VK_TRUE), "Unsupported feature condition: VkPhysicalDeviceFeatures2KHR::features.shaderUniformBufferArrayDynamicIndexing == VK_TRUE")
1209     Выходит из ближайшего цикла или switch — break;
1210   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VULKAN_1_1_FEATURES
1211     Объявляет — VkPhysicalDeviceVulkan11Features* prettify_VkPhysicalDeviceVulkan11Features = static_cast<VkPhysicalDeviceVulkan11Features*>(static_cast<void*>(p));
1212     Записывает в ret значение ret && (prettify_VkPhysicalDeviceVulkan11Features->multiview == VK_TRUE)
1212     Вызывает VP_DEBUG_COND_MSG(!(prettify_VkPhysicalDeviceVulkan11Features->multiview == VK_TRUE), "Unsupported feature condition: VkPhysicalDeviceVulkan11Features::multiview == VK_TRUE")
1213     Записывает в ret значение ret && (prettify_VkPhysicalDeviceVulkan11Features->samplerYcbcrConversion == VK_TRUE)
1213     Вызывает VP_DEBUG_COND_MSG(!(prettify_VkPhysicalDeviceVulkan11Features->samplerYcbcrConversion == VK_TRUE), "Unsupported feature condition: VkPhysicalDeviceVulkan11Features::samplerYcbcrConversion == VK_TRUE")
1214     Выходит из ближайшего цикла или switch — break;
1215   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VULKAN_1_2_FEATURES
1216     Объявляет — VkPhysicalDeviceVulkan12Features* prettify_VkPhysicalDeviceVulkan12Features = static_cast<VkPhysicalDeviceVulkan12Features*>(static_cast<void*>(p));
1217     Записывает в ret значение ret && (prettify_VkPhysicalDeviceVulkan12Features->bufferDeviceAddress == VK_TRUE)
1217     Вызывает VP_DEBUG_COND_MSG(!(prettify_VkPhysicalDeviceVulkan12Features->bufferDeviceAddress == VK_TRUE), "Unsupported feature condition: VkPhysicalDeviceVulkan12Features::bufferDeviceAddress == VK_TRUE")
1218     Записывает в ret значение ret && (prettify_VkPhysicalDeviceVulkan12Features->descriptorBindingPartiallyBound == VK_TRUE)
1218     Вызывает VP_DEBUG_COND_MSG(!(prettify_VkPhysicalDeviceVulkan12Features->descriptorBindingPartiallyBound == VK_TRUE), "Unsupported feature condition: VkPhysicalDeviceVulkan12Features::descriptorBindingPartiallyBound == VK_TRUE")
1219     Записывает в ret значение ret && (prettify_VkPhysicalDeviceVulkan12Features->descriptorBindingSampledImageUpdateAfterBind == VK_TRUE)
1219     Вызывает VP_DEBUG_COND_MSG(!(prettify_VkPhysicalDeviceVulkan12Features->descriptorBindingSampledImageUpdateAfterBind == VK_TRUE), "Unsupported feature condition: VkPhysicalDeviceVulkan12Features::descriptorBindingSampledImageUpdateAfterBind == VK_TRUE")
1220     Записывает в ret значение ret && (prettify_VkPhysicalDeviceVulkan12Features->descriptorBindingStorageBufferUpdateAfterBind == VK_TRUE)
1220     Вызывает VP_DEBUG_COND_MSG(!(prettify_VkPhysicalDeviceVulkan12Features->descriptorBindingStorageBufferUpdateAfterBind == VK_TRUE), "Unsupported feature condition: VkPhysicalDeviceVulkan12Features::descriptorBindingStorageBufferUpdateAfterBind == VK_TRUE")
1221     Записывает в ret значение ret && (prettify_VkPhysicalDeviceVulkan12Features->descriptorBindingStorageImageUpdateAfterBind == VK_TRUE)
1221     Вызывает VP_DEBUG_COND_MSG(!(prettify_VkPhysicalDeviceVulkan12Features->descriptorBindingStorageImageUpdateAfterBind == VK_TRUE), "Unsupported feature condition: VkPhysicalDeviceVulkan12Features::descriptorBindingStorageImageUpdateAfterBind == VK_TRUE")
1222     Записывает в ret значение ret && (prettify_VkPhysicalDeviceVulkan12Features->descriptorBindingStorageTexelBufferUpdateAfterBind == VK_TRUE)
1222     Вызывает VP_DEBUG_COND_MSG(!(prettify_VkPhysicalDeviceVulkan12Features->descriptorBindingStorageTexelBufferUpdateAfterBind == VK_TRUE), "Unsupported feature condition: VkPhysicalDeviceVulkan12Features::descriptorBindingStorageTexelBufferUpdateAfterBind == VK_TRUE")
1223     Записывает в ret значение ret && (prettify_VkPhysicalDeviceVulkan12Features->descriptorBindingUniformTexelBufferUpdateAfterBind == VK_TRUE)
1223     Вызывает VP_DEBUG_COND_MSG(!(prettify_VkPhysicalDeviceVulkan12Features->descriptorBindingUniformTexelBufferUpdateAfterBind == VK_TRUE), "Unsupported feature condition: VkPhysicalDeviceVulkan12Features::descriptorBindingUniformTexelBufferUpdateAfterBind == VK_TRUE")
1224     Записывает в ret значение ret && (prettify_VkPhysicalDeviceVulkan12Features->descriptorBindingUpdateUnusedWhilePending == VK_TRUE)
1224     Вызывает VP_DEBUG_COND_MSG(!(prettify_VkPhysicalDeviceVulkan12Features->descriptorBindingUpdateUnusedWhilePending == VK_TRUE), "Unsupported feature condition: VkPhysicalDeviceVulkan12Features::descriptorBindingUpdateUnusedWhilePending == VK_TRUE")
1225     Записывает в ret значение ret && (prettify_VkPhysicalDeviceVulkan12Features->descriptorBindingVariableDescriptorCount == VK_TRUE)
1225     Вызывает VP_DEBUG_COND_MSG(!(prettify_VkPhysicalDeviceVulkan12Features->descriptorBindingVariableDescriptorCount == VK_TRUE), "Unsupported feature condition: VkPhysicalDeviceVulkan12Features::descriptorBindingVariableDescriptorCount == VK_TRUE")
1226     Записывает в ret значение ret && (prettify_VkPhysicalDeviceVulkan12Features->descriptorIndexing == VK_TRUE)
1226     Вызывает VP_DEBUG_COND_MSG(!(prettify_VkPhysicalDeviceVulkan12Features->descriptorIndexing == VK_TRUE), "Unsupported feature condition: VkPhysicalDeviceVulkan12Features::descriptorIndexing == VK_TRUE")
1227     Записывает в ret значение ret && (prettify_VkPhysicalDeviceVulkan12Features->hostQueryReset == VK_TRUE)
1227     Вызывает VP_DEBUG_COND_MSG(!(prettify_VkPhysicalDeviceVulkan12Features->hostQueryReset == VK_TRUE), "Unsupported feature condition: VkPhysicalDeviceVulkan12Features::hostQueryReset == VK_TRUE")
1228     Записывает в ret значение ret && (prettify_VkPhysicalDeviceVulkan12Features->imagelessFramebuffer == VK_TRUE)
1228     Вызывает VP_DEBUG_COND_MSG(!(prettify_VkPhysicalDeviceVulkan12Features->imagelessFramebuffer == VK_TRUE), "Unsupported feature condition: VkPhysicalDeviceVulkan12Features::imagelessFramebuffer == VK_TRUE")
1229     Записывает в ret значение ret && (prettify_VkPhysicalDeviceVulkan12Features->runtimeDescriptorArray == VK_TRUE)
1229     Вызывает VP_DEBUG_COND_MSG(!(prettify_VkPhysicalDeviceVulkan12Features->runtimeDescriptorArray == VK_TRUE), "Unsupported feature condition: VkPhysicalDeviceVulkan12Features::runtimeDescriptorArray == VK_TRUE")
1230     Записывает в ret значение ret && (prettify_VkPhysicalDeviceVulkan12Features->samplerMirrorClampToEdge == VK_TRUE)
1230     Вызывает VP_DEBUG_COND_MSG(!(prettify_VkPhysicalDeviceVulkan12Features->samplerMirrorClampToEdge == VK_TRUE), "Unsupported feature condition: VkPhysicalDeviceVulkan12Features::samplerMirrorClampToEdge == VK_TRUE")
1231     Записывает в ret значение ret && (prettify_VkPhysicalDeviceVulkan12Features->scalarBlockLayout == VK_TRUE)
1231     Вызывает VP_DEBUG_COND_MSG(!(prettify_VkPhysicalDeviceVulkan12Features->scalarBlockLayout == VK_TRUE), "Unsupported feature condition: VkPhysicalDeviceVulkan12Features::scalarBlockLayout == VK_TRUE")
1232     Записывает в ret значение ret && (prettify_VkPhysicalDeviceVulkan12Features->separateDepthStencilLayouts == VK_TRUE)
1232     Вызывает VP_DEBUG_COND_MSG(!(prettify_VkPhysicalDeviceVulkan12Features->separateDepthStencilLayouts == VK_TRUE), "Unsupported feature condition: VkPhysicalDeviceVulkan12Features::separateDepthStencilLayouts == VK_TRUE")
1233     Записывает в ret значение ret && (prettify_VkPhysicalDeviceVulkan12Features->shaderSampledImageArrayNonUniformIndexing == VK_TRUE)
1233     Вызывает VP_DEBUG_COND_MSG(!(prettify_VkPhysicalDeviceVulkan12Features->shaderSampledImageArrayNonUniformIndexing == VK_TRUE), "Unsupported feature condition: VkPhysicalDeviceVulkan12Features::shaderSampledImageArrayNonUniformIndexing == VK_TRUE")
1234     Записывает в ret значение ret && (prettify_VkPhysicalDeviceVulkan12Features->shaderStorageBufferArrayNonUniformIndexing == VK_TRUE)
1234     Вызывает VP_DEBUG_COND_MSG(!(prettify_VkPhysicalDeviceVulkan12Features->shaderStorageBufferArrayNonUniformIndexing == VK_TRUE), "Unsupported feature condition: VkPhysicalDeviceVulkan12Features::shaderStorageBufferArrayNonUniformIndexing == VK_TRUE")
1235     Записывает в ret значение ret && (prettify_VkPhysicalDeviceVulkan12Features->shaderStorageImageArrayNonUniformIndexing == VK_TRUE)
1235     Вызывает VP_DEBUG_COND_MSG(!(prettify_VkPhysicalDeviceVulkan12Features->shaderStorageImageArrayNonUniformIndexing == VK_TRUE), "Unsupported feature condition: VkPhysicalDeviceVulkan12Features::shaderStorageImageArrayNonUniformIndexing == VK_TRUE")
1236     Записывает в ret значение ret && (prettify_VkPhysicalDeviceVulkan12Features->shaderStorageTexelBufferArrayDynamicIndexing == VK_TRUE)
1236     Вызывает VP_DEBUG_COND_MSG(!(prettify_VkPhysicalDeviceVulkan12Features->shaderStorageTexelBufferArrayDynamicIndexing == VK_TRUE), "Unsupported feature condition: VkPhysicalDeviceVulkan12Features::shaderStorageTexelBufferArrayDynamicIndexing == VK_TRUE")
1237     Записывает в ret значение ret && (prettify_VkPhysicalDeviceVulkan12Features->shaderStorageTexelBufferArrayNonUniformIndexing == VK_TRUE)
1237     Вызывает VP_DEBUG_COND_MSG(!(prettify_VkPhysicalDeviceVulkan12Features->shaderStorageTexelBufferArrayNonUniformIndexing == VK_TRUE), "Unsupported feature condition: VkPhysicalDeviceVulkan12Features::shaderStorageTexelBufferArrayNonUniformIndexing == VK_TRUE")
1238     Записывает в ret значение ret && (prettify_VkPhysicalDeviceVulkan12Features->shaderSubgroupExtendedTypes == VK_TRUE)
1238     Вызывает VP_DEBUG_COND_MSG(!(prettify_VkPhysicalDeviceVulkan12Features->shaderSubgroupExtendedTypes == VK_TRUE), "Unsupported feature condition: VkPhysicalDeviceVulkan12Features::shaderSubgroupExtendedTypes == VK_TRUE")
1239     Записывает в ret значение ret && (prettify_VkPhysicalDeviceVulkan12Features->shaderUniformBufferArrayNonUniformIndexing == VK_TRUE)
1239     Вызывает VP_DEBUG_COND_MSG(!(prettify_VkPhysicalDeviceVulkan12Features->shaderUniformBufferArrayNonUniformIndexing == VK_TRUE), "Unsupported feature condition: VkPhysicalDeviceVulkan12Features::shaderUniformBufferArrayNonUniformIndexing == VK_TRUE")
1240     Записывает в ret значение ret && (prettify_VkPhysicalDeviceVulkan12Features->shaderUniformTexelBufferArrayDynamicIndexing == VK_TRUE)
1240     Вызывает VP_DEBUG_COND_MSG(!(prettify_VkPhysicalDeviceVulkan12Features->shaderUniformTexelBufferArrayDynamicIndexing == VK_TRUE), "Unsupported feature condition: VkPhysicalDeviceVulkan12Features::shaderUniformTexelBufferArrayDynamicIndexing == VK_TRUE")
1241     Записывает в ret значение ret && (prettify_VkPhysicalDeviceVulkan12Features->shaderUniformTexelBufferArrayNonUniformIndexing == VK_TRUE)
1241     Вызывает VP_DEBUG_COND_MSG(!(prettify_VkPhysicalDeviceVulkan12Features->shaderUniformTexelBufferArrayNonUniformIndexing == VK_TRUE), "Unsupported feature condition: VkPhysicalDeviceVulkan12Features::shaderUniformTexelBufferArrayNonUniformIndexing == VK_TRUE")
1242     Записывает в ret значение ret && (prettify_VkPhysicalDeviceVulkan12Features->subgroupBroadcastDynamicId == VK_TRUE)
1242     Вызывает VP_DEBUG_COND_MSG(!(prettify_VkPhysicalDeviceVulkan12Features->subgroupBroadcastDynamicId == VK_TRUE), "Unsupported feature condition: VkPhysicalDeviceVulkan12Features::subgroupBroadcastDynamicId == VK_TRUE")
1243     Записывает в ret значение ret && (prettify_VkPhysicalDeviceVulkan12Features->timelineSemaphore == VK_TRUE)
1243     Вызывает VP_DEBUG_COND_MSG(!(prettify_VkPhysicalDeviceVulkan12Features->timelineSemaphore == VK_TRUE), "Unsupported feature condition: VkPhysicalDeviceVulkan12Features::timelineSemaphore == VK_TRUE")
1244     Записывает в ret значение ret && (prettify_VkPhysicalDeviceVulkan12Features->uniformBufferStandardLayout == VK_TRUE)
1244     Вызывает VP_DEBUG_COND_MSG(!(prettify_VkPhysicalDeviceVulkan12Features->uniformBufferStandardLayout == VK_TRUE), "Unsupported feature condition: VkPhysicalDeviceVulkan12Features::uniformBufferStandardLayout == VK_TRUE")
1245     Записывает в ret значение ret && (prettify_VkPhysicalDeviceVulkan12Features->vulkanMemoryModel == VK_TRUE)
1245     Вызывает VP_DEBUG_COND_MSG(!(prettify_VkPhysicalDeviceVulkan12Features->vulkanMemoryModel == VK_TRUE), "Unsupported feature condition: VkPhysicalDeviceVulkan12Features::vulkanMemoryModel == VK_TRUE")
1246     Записывает в ret значение ret && (prettify_VkPhysicalDeviceVulkan12Features->vulkanMemoryModelDeviceScope == VK_TRUE)
1246     Вызывает VP_DEBUG_COND_MSG(!(prettify_VkPhysicalDeviceVulkan12Features->vulkanMemoryModelDeviceScope == VK_TRUE), "Unsupported feature condition: VkPhysicalDeviceVulkan12Features::vulkanMemoryModelDeviceScope == VK_TRUE")
1247     Выходит из ближайшего цикла или switch — break;
1248   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VULKAN_1_3_FEATURES
1249     Объявляет — VkPhysicalDeviceVulkan13Features* prettify_VkPhysicalDeviceVulkan13Features = static_cast<VkPhysicalDeviceVulkan13Features*>(static_cast<void*>(p));
1250     Записывает в ret значение ret && (prettify_VkPhysicalDeviceVulkan13Features->computeFullSubgroups == VK_TRUE)
1250     Вызывает VP_DEBUG_COND_MSG(!(prettify_VkPhysicalDeviceVulkan13Features->computeFullSubgroups == VK_TRUE), "Unsupported feature condition: VkPhysicalDeviceVulkan13Features::computeFullSubgroups == VK_TRUE")
1251     Записывает в ret значение ret && (prettify_VkPhysicalDeviceVulkan13Features->descriptorBindingInlineUniformBlockUpdateAfterBind == VK_TRUE)
1251     Вызывает VP_DEBUG_COND_MSG(!(prettify_VkPhysicalDeviceVulkan13Features->descriptorBindingInlineUniformBlockUpdateAfterBind == VK_TRUE), "Unsupported feature condition: VkPhysicalDeviceVulkan13Features::descriptorBindingInlineUniformBlockUpdateAfterBind == VK_TRUE")
1252     Записывает в ret значение ret && (prettify_VkPhysicalDeviceVulkan13Features->dynamicRendering == VK_TRUE)
1252     Вызывает VP_DEBUG_COND_MSG(!(prettify_VkPhysicalDeviceVulkan13Features->dynamicRendering == VK_TRUE), "Unsupported feature condition: VkPhysicalDeviceVulkan13Features::dynamicRendering == VK_TRUE")
1253     Записывает в ret значение ret && (prettify_VkPhysicalDeviceVulkan13Features->inlineUniformBlock == VK_TRUE)
1253     Вызывает VP_DEBUG_COND_MSG(!(prettify_VkPhysicalDeviceVulkan13Features->inlineUniformBlock == VK_TRUE), "Unsupported feature condition: VkPhysicalDeviceVulkan13Features::inlineUniformBlock == VK_TRUE")
1254     Записывает в ret значение ret && (prettify_VkPhysicalDeviceVulkan13Features->maintenance4 == VK_TRUE)
1254     Вызывает VP_DEBUG_COND_MSG(!(prettify_VkPhysicalDeviceVulkan13Features->maintenance4 == VK_TRUE), "Unsupported feature condition: VkPhysicalDeviceVulkan13Features::maintenance4 == VK_TRUE")
1255     Записывает в ret значение ret && (prettify_VkPhysicalDeviceVulkan13Features->pipelineCreationCacheControl == VK_TRUE)
1255     Вызывает VP_DEBUG_COND_MSG(!(prettify_VkPhysicalDeviceVulkan13Features->pipelineCreationCacheControl == VK_TRUE), "Unsupported feature condition: VkPhysicalDeviceVulkan13Features::pipelineCreationCacheControl == VK_TRUE")
1256     Записывает в ret значение ret && (prettify_VkPhysicalDeviceVulkan13Features->robustImageAccess == VK_TRUE)
1256     Вызывает VP_DEBUG_COND_MSG(!(prettify_VkPhysicalDeviceVulkan13Features->robustImageAccess == VK_TRUE), "Unsupported feature condition: VkPhysicalDeviceVulkan13Features::robustImageAccess == VK_TRUE")
1257     Записывает в ret значение ret && (prettify_VkPhysicalDeviceVulkan13Features->shaderDemoteToHelperInvocation == VK_TRUE)
1257     Вызывает VP_DEBUG_COND_MSG(!(prettify_VkPhysicalDeviceVulkan13Features->shaderDemoteToHelperInvocation == VK_TRUE), "Unsupported feature condition: VkPhysicalDeviceVulkan13Features::shaderDemoteToHelperInvocation == VK_TRUE")
1258     Записывает в ret значение ret && (prettify_VkPhysicalDeviceVulkan13Features->shaderIntegerDotProduct == VK_TRUE)
1258     Вызывает VP_DEBUG_COND_MSG(!(prettify_VkPhysicalDeviceVulkan13Features->shaderIntegerDotProduct == VK_TRUE), "Unsupported feature condition: VkPhysicalDeviceVulkan13Features::shaderIntegerDotProduct == VK_TRUE")
1259     Записывает в ret значение ret && (prettify_VkPhysicalDeviceVulkan13Features->shaderTerminateInvocation == VK_TRUE)
1259     Вызывает VP_DEBUG_COND_MSG(!(prettify_VkPhysicalDeviceVulkan13Features->shaderTerminateInvocation == VK_TRUE), "Unsupported feature condition: VkPhysicalDeviceVulkan13Features::shaderTerminateInvocation == VK_TRUE")
1260     Записывает в ret значение ret && (prettify_VkPhysicalDeviceVulkan13Features->shaderZeroInitializeWorkgroupMemory == VK_TRUE)
1260     Вызывает VP_DEBUG_COND_MSG(!(prettify_VkPhysicalDeviceVulkan13Features->shaderZeroInitializeWorkgroupMemory == VK_TRUE), "Unsupported feature condition: VkPhysicalDeviceVulkan13Features::shaderZeroInitializeWorkgroupMemory == VK_TRUE")
1261     Записывает в ret значение ret && (prettify_VkPhysicalDeviceVulkan13Features->subgroupSizeControl == VK_TRUE)
1261     Вызывает VP_DEBUG_COND_MSG(!(prettify_VkPhysicalDeviceVulkan13Features->subgroupSizeControl == VK_TRUE), "Unsupported feature condition: VkPhysicalDeviceVulkan13Features::subgroupSizeControl == VK_TRUE")
1262     Записывает в ret значение ret && (prettify_VkPhysicalDeviceVulkan13Features->synchronization2 == VK_TRUE)
1262     Вызывает VP_DEBUG_COND_MSG(!(prettify_VkPhysicalDeviceVulkan13Features->synchronization2 == VK_TRUE), "Unsupported feature condition: VkPhysicalDeviceVulkan13Features::synchronization2 == VK_TRUE")
1263     Выходит из ближайшего цикла или switch — break;
1264   Ветка default
1264     Выходит из ближайшего цикла или switch — break;
1266 Возвращает ret
```

<a id="sym-1950990"></a>

## detail::VP_KHR_ROADMAP_2022::__anon3d87c05c0302

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_profiles.hpp, строка 1271 · function

```
detail::VP_KHR_ROADMAP_2022::__anon3d87c05c0302()
```

Лямбда AST · строки 1271–1272

```
1271 Захват лямбды — []
1271 Операция — (void)p
```

<a id="sym-1950991"></a>

## detail::VP_KHR_ROADMAP_2022::__anon3d87c05c0402

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_profiles.hpp, строка 1273 · function

```
bool detail::VP_KHR_ROADMAP_2022::__anon3d87c05c0402()
```

Лямбда AST · строки 1273–1276

```
1273 Захват лямбды — []
1273 Операция — (void)p
1274 Объявляет — bool ret = true;
1275 Возвращает ret
```

<a id="sym-1950992"></a>

## detail::VP_KHR_ROADMAP_2022::__anon3d87c05c0502

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_profiles.hpp, строка 1280 · function

```
detail::VP_KHR_ROADMAP_2022::__anon3d87c05c0502()
```

Лямбда AST · строки 1280–1286

```
1280 Захват лямбды — []
1281 Объявляет — VkPhysicalDeviceVulkan11Features physicalDeviceVulkan11Features{ VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VULKAN_1_1_FEATURES, nullptr };
1282 Объявляет — VkPhysicalDeviceVulkan12Features physicalDeviceVulkan12Features{ VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VULKAN_1_2_FEATURES, &physicalDeviceVulkan11Features };
1283 Объявляет — VkPhysicalDeviceVulkan13Features physicalDeviceVulkan13Features{ VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VULKAN_1_3_FEATURES, &physicalDeviceVulkan12Features };
1284 Записывает в p->pNext значение static_cast<VkBaseOutStructure*>(static_cast<void*>(&physicalDeviceVulkan13Features))
1285 Вызывает pfnCb(p, pUser)
```

<a id="sym-1950993"></a>

## detail::VP_KHR_ROADMAP_2022::__anon3d87c05c0602

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_profiles.hpp, строка 1287 · function

```
detail::VP_KHR_ROADMAP_2022::__anon3d87c05c0602()
```

Лямбда AST · строки 1287–1293

```
1287 Захват лямбды — []
1288 Объявляет — VkPhysicalDeviceVulkan11Properties physicalDeviceVulkan11Properties{ VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VULKAN_1_1_PROPERTIES, nullptr };
1289 Объявляет — VkPhysicalDeviceVulkan12Properties physicalDeviceVulkan12Properties{ VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VULKAN_1_2_PROPERTIES, &physicalDeviceVulkan11Properties };
1290 Объявляет — VkPhysicalDeviceVulkan13Properties physicalDeviceVulkan13Properties{ VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VULKAN_1_3_PROPERTIES, &physicalDeviceVulkan12Properties };
1291 Записывает в p->pNext значение static_cast<VkBaseOutStructure*>(static_cast<void*>(&physicalDeviceVulkan13Properties))
1292 Вызывает pfnCb(p, pUser)
```

<a id="sym-1950994"></a>

## detail::VP_KHR_ROADMAP_2022::__anon3d87c05c0702

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_profiles.hpp, строка 1294 · function

```
detail::VP_KHR_ROADMAP_2022::__anon3d87c05c0702()
```

Лямбда AST · строки 1294–1296

```
1294 Захват лямбды — []
1295 Вызывает pfnCb(count, p, pUser)
```

<a id="sym-1950995"></a>

## detail::VP_KHR_ROADMAP_2022::__anon3d87c05c0802

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_profiles.hpp, строка 1297 · function

```
detail::VP_KHR_ROADMAP_2022::__anon3d87c05c0802()
```

Лямбда AST · строки 1297–1299

```
1297 Захват лямбды — []
1298 Вызывает pfnCb(p, pUser)
```

<a id="sym-1950996"></a>

## detail::VP_KHR_ROADMAP_2022::blocks::vulkan10requirements::__anon3d87c05c0902

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_profiles.hpp, строка 1306 · function

```
detail::VP_KHR_ROADMAP_2022::blocks::vulkan10requirements::__anon3d87c05c0902()
```

Лямбда AST · строки 1306–1314

```
1306 Захват лямбды — []
1306 Операция — (void)p
1307 Выбор ветви — switch (p->sType)
1308   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_FEATURES_2_KHR
1309     Объявляет — VkPhysicalDeviceFeatures2KHR* s = static_cast<VkPhysicalDeviceFeatures2KHR*>(static_cast<void*>(p));
1310     Записывает в s->features.robustBufferAccess значение VK_TRUE
1311     Выходит из ближайшего цикла или switch — break;
1312   Ветка default
1312     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1950997"></a>

## detail::VP_KHR_ROADMAP_2022::blocks::vulkan10requirements::__anon3d87c05c0a02

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_profiles.hpp, строка 1315 · function

```
bool detail::VP_KHR_ROADMAP_2022::blocks::vulkan10requirements::__anon3d87c05c0a02()
```

Лямбда AST · строки 1315–1325

```
1315 Захват лямбды — []
1315 Операция — (void)p
1316 Объявляет — bool ret = true;
1317 Выбор ветви — switch (p->sType)
1318   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_FEATURES_2_KHR
1319     Объявляет — VkPhysicalDeviceFeatures2KHR* prettify_VkPhysicalDeviceFeatures2KHR = static_cast<VkPhysicalDeviceFeatures2KHR*>(static_cast<void*>(p));
1320     Записывает в ret значение ret && (prettify_VkPhysicalDeviceFeatures2KHR->features.robustBufferAccess == VK_TRUE)
1320     Вызывает VP_DEBUG_COND_MSG(!(prettify_VkPhysicalDeviceFeatures2KHR->features.robustBufferAccess == VK_TRUE), "Unsupported feature condition: VkPhysicalDeviceFeatures2KHR::features.robustBufferAccess == VK_TRUE")
1321     Выходит из ближайшего цикла или switch — break;
1322   Ветка default
1322     Выходит из ближайшего цикла или switch — break;
1324 Возвращает ret
```

<a id="sym-1950998"></a>

## detail::VP_KHR_ROADMAP_2022::blocks::vulkan10requirements::__anon3d87c05c0b02

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_profiles.hpp, строка 1329 · function

```
detail::VP_KHR_ROADMAP_2022::blocks::vulkan10requirements::__anon3d87c05c0b02()
```

Лямбда AST · строки 1329–1330

```
1329 Захват лямбды — []
1329 Операция — (void)p
```

<a id="sym-1950999"></a>

## detail::VP_KHR_ROADMAP_2022::blocks::vulkan10requirements::__anon3d87c05c0c02

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_profiles.hpp, строка 1331 · function

```
bool detail::VP_KHR_ROADMAP_2022::blocks::vulkan10requirements::__anon3d87c05c0c02()
```

Лямбда AST · строки 1331–1334

```
1331 Захват лямбды — []
1331 Операция — (void)p
1332 Объявляет — bool ret = true;
1333 Возвращает ret
```

<a id="sym-1951000"></a>

## detail::VP_KHR_ROADMAP_2022::blocks::vulkan10requirements::__anon3d87c05c0d02

Source/ThirdParty/Vulkan/Include/vulkan/vulkan_profiles.hpp, строка 1338 · function

```
detail::VP_KHR_ROADMAP_2022::blocks::vulkan10requirements::__anon3d87c05c0d02()
```

Лямбда AST · строки 1338–1344

```
1338 Захват лямбды — []
1339 Объявляет — VkPhysicalDeviceVulkan11Features physicalDeviceVulkan11Features{ VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VULKAN_1_1_FEATURES, nullptr };
1340 Объявляет — VkPhysicalDeviceVulkan12Features physicalDeviceVulkan12Features{ VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VULKAN_1_2_FEATURES, &physicalDeviceVulkan11Features };
1341 Объявляет — VkPhysicalDeviceVulkan13Features physicalDeviceVulkan13Features{ VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VULKAN_1_3_FEATURES, &physicalDeviceVulkan12Features };
1342 Записывает в p->pNext значение static_cast<VkBaseOutStructure*>(static_cast<void*>(&physicalDeviceVulkan13Features))
1343 Вызывает pfnCb(p, pUser)
```

