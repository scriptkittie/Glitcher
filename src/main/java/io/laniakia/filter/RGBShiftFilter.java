package io.laniakia.filter;

import java.awt.Color;
import java.awt.image.BufferedImage;


import io.laniakia.algo.GlitchAlgorithm;
import io.laniakia.util.GlitchTypes;
import io.laniakia.util.ImageUtil;

public class RGBShiftFilter extends GlitchAlgorithm
{
	public RGBShiftFilter()
	{
		setName(GlitchTypes.RGB_SHIFT_FILTER);
		setDescription("Randomize colors by bitshiting RGB values");
	}

	@Override
	public byte[] glitchPixels(byte[] inputImageBytes) throws Exception
	{
		int rgbShiftColor = ((Integer) getPixelGlitchParameters().get("rgbShiftcolor")).intValue();
		int rgbShiftAmount = ((Integer) getPixelGlitchParameters().get("rgbShiftAmount")).intValue();
		BufferedImage inputImage = ImageUtil.getImageFromBytes(inputImageBytes);
		if(rgbShiftColor == 3)
		{
			float strength = Math.max(0, Math.min(1, rgbShiftAmount / 100f));
			for (int y = 0; y < inputImage.getHeight(); y++) for (int x = 0; x < inputImage.getWidth(); x++) {
				Color c = new Color(inputImage.getRGB(x, y), true);
				int max = Math.max(c.getRed(), Math.max(c.getGreen(), c.getBlue()));
				int min = Math.min(c.getRed(), Math.min(c.getGreen(), c.getBlue()));
				float saturation = max == 0 ? 0 : (max - min) / (float) max;
				float factor = 1f + strength * (1f - saturation);
				int r = normalizeColor(Math.round((c.getRed() - max) * factor + max));
				int g = normalizeColor(Math.round((c.getGreen() - max) * factor + max));
				int b = normalizeColor(Math.round((c.getBlue() - max) * factor + max));
				inputImage.setRGB(x, y, new Color(r, g, b, c.getAlpha()).getRGB());
			}
		}
		else
		{
			for (int i = 0; i < inputImage.getHeight(); i++)
			{
				for (int j = 0; j < inputImage.getWidth(); j++)
				{
					Color pixelColor = new Color(inputImage.getRGB(j, i));
					Color shiftedColor = null;
					int shiftFactor = 0;
					if(rgbShiftColor == 0)
					{
						shiftFactor = pixelColor.getRed() + rgbShiftAmount;
						shiftedColor = new Color(normalizeColor(shiftFactor), normalizeColor(pixelColor.getGreen() - rgbShiftAmount), normalizeColor(pixelColor.getBlue() - rgbShiftAmount), pixelColor.getAlpha());
					}
					else if(rgbShiftColor == 1)
					{
						shiftFactor = pixelColor.getGreen() + rgbShiftAmount;
						shiftedColor = new Color(normalizeColor(pixelColor.getRed() - rgbShiftAmount), normalizeColor(shiftFactor), normalizeColor(pixelColor.getBlue() - rgbShiftAmount), pixelColor.getAlpha());
					}
					else if(rgbShiftColor == 2)
					{
						shiftFactor = pixelColor.getBlue() + rgbShiftAmount;
						shiftedColor = new Color(normalizeColor(pixelColor.getRed() - rgbShiftAmount), normalizeColor(pixelColor.getGreen() - rgbShiftAmount), normalizeColor(shiftFactor), pixelColor.getAlpha());
					}
					inputImage.setRGB(j, i, shiftedColor.getRGB());
				}
			}
		}
		return ImageUtil.getImageBytes(inputImage);
	}

	private int normalizeColor(int color)
	{
		if(color < 0)
		{
			color = 0;
		}
		else if(color > 255)
		{
			color = 255;
		}
		return color;
	}
}
