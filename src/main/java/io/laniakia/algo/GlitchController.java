package io.laniakia.algo;

import java.awt.Graphics2D;
import java.awt.Rectangle;
import java.awt.image.BufferedImage;
import java.io.InputStream;
import java.util.ArrayList;
import java.util.Collections;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import java.util.Random;
import javax.imageio.ImageIO;

import io.laniakia.filter.BrightnessFilter;
import io.laniakia.filter.RGBShiftFilter;
import io.laniakia.ui.SelectionShape;
import io.laniakia.util.GlitchTypes;
import io.laniakia.util.ImageUtil;
import io.laniakia.util.SelectionTypes;

/** Applies an ordered chain of effects to an image. */
public class GlitchController {
	private final List<GlitchAlgorithm> algorithmList;
	private final Map<GlitchTypes, Class<? extends GlitchAlgorithm>> mappings = new HashMap<>();

	public GlitchController(List<GlitchAlgorithm> algorithms) {
		this();
		if (algorithms != null) algorithmList.addAll(algorithms);
	}

	public GlitchController() {
		algorithmList = new ArrayList<>();
		mappings.put(GlitchTypes.DATA_AS_SOUND, DataAsSound.class);
		mappings.put(GlitchTypes.FRACTAL_PIXEL_DISPERSE, FractalPixelSort.class);
		mappings.put(GlitchTypes.OFFSET_PIXEL_SORT, OffsetPixelSort.class);
		mappings.put(GlitchTypes.GENERIC_PIXEL_SORT_V1, PixelSort.class);
		mappings.put(GlitchTypes.HORIZONTAL_PIXEL_SORT, HorizontalPixelSort.class);
		mappings.put(GlitchTypes.PIXEL_SLICE, PixelSlice.class);
		mappings.put(GlitchTypes.RGB_SHIFT_FILTER, RGBShiftFilter.class);
		mappings.put(GlitchTypes.BRIGHTNESS_FILTER, BrightnessFilter.class);
		mappings.put(GlitchTypes.VERTICAL_PIXEL_GLITCH, VerticalPixelGlitch.class);
		mappings.put(GlitchTypes.BIT_SORT, BitSort.class);
	}

	public BufferedImage getGlitchChain(InputStream input) throws Exception {
		if (input == null) throw new IllegalArgumentException("Image input stream must not be null");
		BufferedImage image = ImageIO.read(input);
		if (image == null) throw new java.io.IOException("Input is not a supported image");
		byte[] result = ImageUtil.getImageBytes(image);
		for (GlitchAlgorithm algorithm : algorithmList) {
			algorithm.resetRandom();
			for (int iteration = 0; iteration < algorithm.getIterations(); iteration++) {
				try {
					SelectionShape selection = algorithm.getSelectionPoint();
					if (selection == null) {
						result = algorithm.glitchPixels(result);
					} else {
						result = applyToSelection(result, algorithm, selection);
					}
					if (result == null || ImageIO.read(new java.io.ByteArrayInputStream(result)) == null)
						throw new IllegalStateException("Effect returned invalid image data");
				} catch (Exception e) {
					throw new IllegalStateException("Failed to apply " + algorithm + " (iteration " + (iteration + 1) + ")", e);
				}
			}
		}
		return ImageUtil.getImageFromBytes(result);
	}

	private byte[] applyToSelection(byte[] source, GlitchAlgorithm algorithm, SelectionShape selection) throws Exception {
		BufferedImage full = ImageUtil.getImageFromBytes(source);
		Rectangle rect = selection.getTranslatedRectangle().intersection(new Rectangle(0, 0, full.getWidth(), full.getHeight()));
		if (rect.isEmpty()) return source;
		BufferedImage crop = full.getSubimage(rect.x, rect.y, rect.width, rect.height);
		BufferedImage effect = ImageUtil.getImageFromBytes(algorithm.glitchPixels(ImageUtil.getImageBytes(crop)));
		Graphics2D graphics = full.createGraphics();
		try {
			if (selection.getSelectionType() == SelectionTypes.FREEHAND && selection.getTranslatedPolygon() != null) {
				graphics.setClip(selection.getTranslatedPolygon());
			}
			graphics.drawImage(effect, rect.x, rect.y, null);
		} finally { graphics.dispose(); }
		return ImageUtil.getImageBytes(full);
	}

	public void randomizeSeeds() {
		Random seeds = new Random();
		for (GlitchAlgorithm algorithm : algorithmList) algorithm.setSeed(seeds.nextLong());
	}
	public void clearSelectionPoints() { for (GlitchAlgorithm a : algorithmList) a.setSelectionPoint(null); }
	public GlitchAlgorithm[] getGlitchAlgorithmChainList() { return algorithmList.toArray(new GlitchAlgorithm[0]); }
	public GlitchAlgorithm addAlgorithm(GlitchTypes type, Map<String, Object> parameters) throws Exception {
		GlitchAlgorithm algorithm = createAlgorithm(type);
		algorithm.setPixelGlitchParameters(parameters);
		addAlgorithm(algorithm);
		return algorithm;
	}
	private GlitchAlgorithm createAlgorithm(GlitchTypes type) throws Exception {
		Class<? extends GlitchAlgorithm> clazz = mappings.get(type);
		if (clazz == null) throw new IllegalArgumentException("Unsupported effect type: " + type);
		return clazz.getDeclaredConstructor().newInstance();
	}
	public boolean containsAlgorithmOfType(GlitchTypes type) { return algorithmList.stream().anyMatch(a -> a.getName() == type); }
	public void insertAlgorithmAtIndex(int index, GlitchTypes type, Map<String, Object> parameters) throws Exception {
		GlitchAlgorithm algorithm = createAlgorithm(type);
		algorithm.setPixelGlitchParameters(parameters);
		insertAlgorithmAtIndex(index, algorithm);
	}
	public void insertAlgorithmAtIndex(int index, GlitchAlgorithm algorithm) { algorithmList.add(index, algorithm); }
	public void addAlgorithm(GlitchAlgorithm algorithm) { algorithmList.add(algorithm); }
	public void removeAlgorithm(int index) { algorithmList.remove(index); }
	public void moveAlgorithmAtIndex(int source, int target) {
		if (source < 0 || source >= algorithmList.size() || target < 0 || target >= algorithmList.size())
			throw new IndexOutOfBoundsException("Invalid effect positions: " + source + " -> " + target);
		if (source < target) Collections.rotate(algorithmList.subList(source, target + 1), -1);
		else if (source > target) Collections.rotate(algorithmList.subList(target, source + 1), 1);
	}
	public List<SelectionShape> getSelectionPointList() { List<SelectionShape> out = new ArrayList<>(); for (GlitchAlgorithm a : algorithmList) out.add(a.getSelectionPoint()); return out; }
	public List<GlitchAlgorithm> getAlgorithmList() { return algorithmList; }
}
