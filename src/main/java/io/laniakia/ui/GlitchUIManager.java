package io.laniakia.ui;

import java.awt.image.BufferedImage;
import java.io.ByteArrayInputStream;
import java.io.File;
import java.nio.file.Files;
import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import java.util.concurrent.Future;
import java.util.concurrent.LinkedBlockingQueue;
import java.util.concurrent.ThreadPoolExecutor;
import java.util.concurrent.TimeUnit;

import javax.imageio.ImageIO;
import javax.swing.ImageIcon;
import javax.swing.JComboBox;
import javax.swing.JComponent;
import javax.swing.JFileChooser;
import javax.swing.JFrame;
import javax.swing.JOptionPane;
import javax.swing.JPanel;
import javax.swing.JSlider;
import javax.swing.filechooser.FileNameExtensionFilter;


import io.laniakia.algo.BitSort;
import io.laniakia.algo.DataAsSound;
import io.laniakia.algo.FractalPixelSort;
import io.laniakia.algo.GlitchAlgorithm;
import io.laniakia.algo.GlitchController;
import io.laniakia.algo.HorizontalPixelSort;
import io.laniakia.algo.OffsetPixelSort;
import io.laniakia.algo.PixelSlice;
import io.laniakia.algo.PixelSort;
import io.laniakia.algo.VerticalPixelGlitch;
import io.laniakia.filter.BrightnessFilter;
import io.laniakia.filter.RGBShiftFilter;
import io.laniakia.util.AnimatedGifEncoder;
import io.laniakia.util.FileChooserImageFilter;
import io.laniakia.util.GifDecoder;
import io.laniakia.util.GlitchTypes;
import io.laniakia.util.ImageUtil;

public class GlitchUIManager
{
	private static final java.util.logging.Logger logger = java.util.logging.Logger.getLogger(GlitchUIManager.class.getName());
	private GlitchArt glitchArt;
	private List<byte[]> modifiedImageBytes = new ArrayList<byte[]>();
	private List<byte[]> originalImageBytes = new ArrayList<byte[]>();
	private List<StretchIcon> gifImageFramePreview = new ArrayList<StretchIcon>();
	private GlitchController glitchController;
	private Map<GlitchTypes, JPanel> jPanelMapping = new HashMap<GlitchTypes, JPanel>();
	private StretchIcon icon;
	private int frameCount = 0;
	private boolean isGIFImage = false;
	private final ThreadPoolExecutor renderExecutor = new ThreadPoolExecutor(1, 1, 0L, TimeUnit.MILLISECONDS,
			new LinkedBlockingQueue<Runnable>());
	private Future<?> renderTask;
	private long renderGeneration;
	private boolean updatingControls;

	public GlitchUIManager(GlitchArt glitchArt)
	{
		this.glitchArt = glitchArt;
		this.glitchController = new GlitchController();
	}

	public void changeSliderValue(JComponent jComponent)
	{
		if (updatingControls) return;
		if (jComponent instanceof JSlider && !((JSlider) jComponent).getValueIsAdjusting()
				&& this.glitchArt.jAlgorithmList.getSelectedIndex() >= 0)
		{
			refreshSliderValues(true);
		} else if (jComponent instanceof JComboBox && this.glitchArt.jAlgorithmList.getSelectedIndex() >= 0)
		{
			refreshSliderValues(true);
		}
	}

	public void changeAlgorithmOrder(boolean up)
	{
		if (this.glitchController.getAlgorithmList().isEmpty() || isBlank(this.glitchArt.txtPath.getText()))
		{
			return;
		}
		int sourcePosition = this.glitchArt.jAlgorithmList.getSelectedIndex();
		if (sourcePosition < 0 || sourcePosition >= this.glitchController.getAlgorithmList().size()) return;
		int targetPosition = -1;
		if (up && sourcePosition > 0)
		{
			targetPosition = sourcePosition - 1;
		} else if (!up && sourcePosition < this.glitchController.getAlgorithmList().size() - 1)
		{
			targetPosition = sourcePosition + 1;
		}
		if (targetPosition < 0) return;
		this.glitchController.moveAlgorithmAtIndex(sourcePosition, targetPosition);
		this.glitchArt.jAlgorithmList.setListData(glitchController.getGlitchAlgorithmChainList());
		this.glitchArt.jAlgorithmList.setSelectedIndex(targetPosition);
		refreshPreviewImage();
	}

	public void addAlgorithm()
	{
		try
		{
			GlitchTypes glitchType = (GlitchTypes) this.glitchArt.jAlgorithmSelection.getSelectedItem();
			logger.fine("Adding algorithm. GlitchType=" + glitchType.toString());
			if (!this.glitchController.containsAlgorithmOfType(glitchType)
					&& !isBlank(this.glitchArt.txtPath.getText()))
			{
				this.glitchController.addAlgorithm(glitchType, null);
				this.glitchArt.jAlgorithmList.setListData(glitchController.getGlitchAlgorithmChainList());
				this.glitchArt.jAlgorithmList.setSelectedIndex(this.glitchController.getAlgorithmList().size() - 1);
				refreshSliderValues(true);
				resetPanelOptions();
			}
		} catch (Exception e)
		{
			logger.fine("Error adding algorithm: " + e.getMessage());
		}
	}

	public void removeAlgorithm()
	{
		logger.fine("Removing algorithm...");
		if (this.glitchArt.jAlgorithmList.getSelectedIndex() >= 0)
		{
			this.glitchController.removeAlgorithm(this.glitchArt.jAlgorithmList.getSelectedIndex());
			this.glitchArt.jAlgorithmList.setListData(glitchController.getGlitchAlgorithmChainList());
			refreshSliderValues(true);
			resetPanelOptions();
		}
	}

	public void resetUI()
	{
		cancelRender();
		resetPanelOptions();
		this.glitchArt.txtPath.setText("");
		this.glitchController.getAlgorithmList().clear();
		this.glitchArt.jAlgorithmList.setListData(glitchController.getGlitchAlgorithmChainList());
		this.glitchArt.lblImageRender.setIcon(null);
		this.glitchController = new GlitchController();
		this.glitchArt.selectionPointManager.setGlitchController(this.glitchController);
		this.originalImageBytes = null;
		this.modifiedImageBytes = null;
	}

	public void changeAlgorithmSelection()
	{
		if (this.glitchArt.jAlgorithmList.getSelectedIndex() >= 0
				&& this.glitchArt.jAlgorithmList.getSelectedIndex() < this.glitchController.getAlgorithmList().size())
		{
			resetPanelOptions();
			this.jPanelMapping.get(this.glitchArt.jAlgorithmList.getSelectedValue().getName()).setVisible(true);
			this.jPanelMapping.get(this.glitchArt.jAlgorithmList.getSelectedValue().getName())
					.setLocation(this.glitchArt.pixelSortPanel.getLocation());
			try
			{
				updatingControls = true;
				setSliderValues(this.glitchArt.jAlgorithmList.getSelectedValue(), false);
			} catch (Exception e)
			{
				logger.fine("Error changing algorithm selection:" + e.getMessage());
			} finally {
				updatingControls = false;
			}
		}
	}

	public void openFile()
	{
		cancelRender();
		this.originalImageBytes.clear();
		this.modifiedImageBytes.clear();
		JFileChooser jFileChooser = new JFileChooser();
		if (!isBlank(this.glitchArt.txtPath.getText()))
		{
			this.glitchArt.lblImageRender.setIcon(null);
			jFileChooser.setCurrentDirectory(new File(this.glitchArt.txtPath.getText()).getParentFile());
		} else
		{
			jFileChooser.setCurrentDirectory(new File("C:\\"));
		}

		jFileChooser.setAcceptAllFileFilterUsed(false);
		jFileChooser.addChoosableFileFilter(new FileChooserImageFilter("JPG", "JPEG Image"));
		jFileChooser.addChoosableFileFilter(new FileChooserImageFilter("JPEG", "JPEG Image"));
		jFileChooser.addChoosableFileFilter(new FileChooserImageFilter("PNG", "PNG Image"));
		jFileChooser.addChoosableFileFilter(new FileChooserImageFilter("GIF", "GIF Image"));
		int result = jFileChooser.showOpenDialog(new JFrame());
		if (result == JFileChooser.APPROVE_OPTION)
		{
			File selectedFile = jFileChooser.getSelectedFile();
			this.glitchArt.txtPath.setText(selectedFile.getAbsolutePath());
			ImageIcon icon = null;
			try
			{
				this.glitchController.clearSelectionPoints();
				byte[] imageBytes = Files.readAllBytes(selectedFile.toPath());
				String imageType = ImageUtil.getImageType(imageBytes);
				if (!isBlank(imageType) && imageType.equalsIgnoreCase("image/gif"))
				{
					this.setGIFImage(true);
					this.glitchArt.txtGIFSpeed.setEnabled(true);
					this.glitchArt.lblGifSpeed.setEnabled(true);
					this.glitchArt.gifFrameSlider.setEnabled(true);
					GifDecoder d = new GifDecoder();
					d.read(new ByteArrayInputStream(imageBytes));
					this.frameCount = d.getFrameCount();
					this.glitchArt.txtGIFSpeed.setText(String.valueOf(d.getDelay(0)));
					this.gifImageFramePreview = new ArrayList<StretchIcon>();
					for (int i = 0; i < d.getFrameCount(); i++)
					{
						originalImageBytes.add(ImageUtil.getImageBytes(d.getFrame(i)));
						this.gifImageFramePreview.add(new StretchIcon(d.getFrame(i), this.glitchArt));
					}
					this.glitchArt.gifFrameSlider.setMaximum(d.getFrameCount() - 1);
					this.glitchArt.gifFrameSlider.setValue(0);

				} else
				{
					this.setGIFImage(false);
					this.glitchArt.txtGIFSpeed.setEnabled(false);
					this.glitchArt.lblGifSpeed.setEnabled(false);
					this.glitchArt.gifFrameSlider.setEnabled(false);
					this.glitchArt.gifFrameSlider.setValue(0);
					this.originalImageBytes.add(imageBytes);
				}
				icon = new StretchIcon(ImageIO.read(new ByteArrayInputStream(originalImageBytes.get(0))),
						this.glitchArt);
				this.glitchArt.lblImageRender.setIcon(icon);
				if (this.glitchController.getAlgorithmList().size() > 0)
				{
					refreshSliderValues(true);
				}
			} catch (Exception e)
			{
				e.printStackTrace();
			}
		}
	}

	public void exportFile()
	{
		if (!isBlank(this.glitchArt.txtPath.getText()))
		{
			JFileChooser fileChooser = new JFileChooser();
			FileNameExtensionFilter filter = new FileNameExtensionFilter("PNG Image", "png", "image");
			FileNameExtensionFilter gifFilter = new FileNameExtensionFilter("GIF Image", "gif", "image");
			fileChooser.addChoosableFileFilter(filter);
			fileChooser.addChoosableFileFilter(gifFilter);
			if (fileChooser.showSaveDialog(new JFrame()) == JFileChooser.APPROVE_OPTION)
			{
				File file = fileChooser.getSelectedFile();
//				if (!FilenameUtils.getExtension(file.getName()).equalsIgnoreCase("png")
//						&& !FilenameUtils.getExtension(file.getName()).equalsIgnoreCase("gif"))
//				{
//					file = new File(file.toString() + ".png");
//					file = new File(file.getParentFile(), FilenameUtils.getBaseName(file.getName()) + ".png");
//				}

				try
				{
					if (this.isGIFImage())
					{
						AnimatedGifEncoder gifEncoder = new AnimatedGifEncoder();
						gifEncoder.start(file.getAbsolutePath());
						gifEncoder.setDelay(Integer.parseInt(this.glitchArt.txtGIFSpeed.getText()));
						gifEncoder.setQuality(1);
						gifEncoder.setRepeat(0);
						for (byte[] imageBytes : this.modifiedImageBytes)
						{
							gifEncoder.addFrame(ImageUtil.getImageFromBytes(imageBytes));
						}
						gifEncoder.finish();
						JOptionPane.showMessageDialog(null, "Exported GIF Image to: " + file.toPath().toString(), "",
								JOptionPane.INFORMATION_MESSAGE);

					} else
					{
						BufferedImage outputImage = ImageUtil.getImageFromBytes(modifiedImageBytes.get(0));
						ImageIO.write(outputImage, "png", file);
						JOptionPane.showMessageDialog(null, "Exported Image to: " + file.toPath().toString(), "",
								JOptionPane.INFORMATION_MESSAGE);
					}

				} catch (Exception e1)
				{
					JOptionPane.showMessageDialog(null, "Failed to save image: " + e1.getMessage(), "",
							JOptionPane.INFORMATION_MESSAGE);
				}
			}
		}
	}

	private void setSliderValues(GlitchAlgorithm algorithm, boolean refreshImage) throws Exception
	{
		logger.fine("Setting slider values. refreshImage = " + refreshImage + ", algorithm=" + algorithm.getName());
		if (algorithm instanceof PixelSort)
		{
			this.glitchArt.pixelSortBrightness
					.setValue(((Integer) algorithm.getPixelGlitchParameters().get("brightness")).intValue());
			this.glitchArt.pixelSortLength
					.setValue(((Double) algorithm.getPixelGlitchParameters().get("distortionLength")).intValue());
		} else if (algorithm instanceof FractalPixelSort)
		{
			this.glitchArt.fractalSortDistortionAmount
					.setValue(((Integer) algorithm.getPixelGlitchParameters().get("distortionAmount")).intValue());
		} else if (algorithm instanceof OffsetPixelSort)
		{
			this.glitchArt.offsetDistortionAmount
					.setValue(((Integer) algorithm.getPixelGlitchParameters().get("renderBrightness")).intValue());
			this.glitchArt.offsetBrightness
					.setValue(((Integer) algorithm.getPixelGlitchParameters().get("distortionAmount")).intValue());
			if ((Boolean) algorithm.getPixelGlitchParameters().get("scanlines"))
			{
				this.glitchArt.offsetScanLines.setSelectedItem(0);
			} else
			{
				this.glitchArt.offsetScanLines.setSelectedItem(1);
			}
		} else if (algorithm instanceof PixelSlice)
		{
			this.glitchArt.pixelSliceAmount
					.setValue(((Integer) algorithm.getPixelGlitchParameters().get("distortionAmount")).intValue());
		} else if (algorithm instanceof DataAsSound)
		{
			this.glitchArt.dataAsSoundBitRate
					.setValue((((Integer) algorithm.getPixelGlitchParameters().get("bitRateBlend")).intValue()));
		} else if (algorithm instanceof HorizontalPixelSort)
		{
			this.glitchArt.verticalInterval
					.setValue((((Integer) algorithm.getPixelGlitchParameters().get("interval")).intValue()));
		} else if (algorithm instanceof BrightnessFilter)
		{
			this.glitchArt.brightnessSlider
					.setValue(((Integer) algorithm.getPixelGlitchParameters().get("renderBrightness")).intValue());
		} else if (algorithm instanceof RGBShiftFilter)
		{
			this.glitchArt.rgbShiftColor
					.setSelectedIndex(((Integer) algorithm.getPixelGlitchParameters().get("rgbShiftcolor")).intValue());
			this.glitchArt.rgbShiftAmount
					.setValue(((Integer) algorithm.getPixelGlitchParameters().get("rgbShiftAmount")).intValue());
		} else if (algorithm instanceof VerticalPixelGlitch)
		{
			this.glitchArt.randomGlitchDistortion
					.setValue(((Integer) algorithm.getPixelGlitchParameters().get("distortionAmount")).intValue());
		} else if (algorithm instanceof BitSort)
		{
			this.glitchArt.bitSortVerticalInterval.setValue(
					((Integer) algorithm.getPixelGlitchParameters().get("bitSortVerticalInterval")).intValue());
			this.glitchArt.bitSortHorizontalInterval.setValue(
					((Integer) algorithm.getPixelGlitchParameters().get("bitSortHorizontalInterval")).intValue());
			this.glitchArt.bitSortDistortion
					.setValue(((Integer) algorithm.getPixelGlitchParameters().get("bitSortDistortion")).intValue());
		}
		if (refreshImage)
		{
			refreshPreviewImage();
		}
	}

	private void refreshSliderValues(boolean refreshImage)
	{
		logger.fine("Syncing slider values. refreshImage = " + refreshImage + ", algorithms="
				+ this.glitchController.getAlgorithmList().size());
		int index = this.glitchArt.jAlgorithmList.getSelectedIndex();
		if (index >= 0 && index < this.glitchController.getAlgorithmList().size()) {
			GlitchAlgorithm algorithm = this.glitchController.getAlgorithmList().get(index);
			Map<String, Object> parameterMap = new HashMap<>();
			if (algorithm instanceof PixelSort) {
				parameterMap.put("brightness", new Integer(this.glitchArt.pixelSortBrightness.getValue()));
				parameterMap.put("distortionLength", new Double(this.glitchArt.pixelSortLength.getValue()));
			} else if (algorithm instanceof FractalPixelSort) {
				parameterMap.put("distortionAmount",
						new Integer(this.glitchArt.fractalSortDistortionAmount.getValue()));
			} else if (algorithm instanceof OffsetPixelSort) {
				parameterMap.put("distortionAmount", new Integer(this.glitchArt.offsetDistortionAmount.getValue()));
				parameterMap.put("renderBrightness", new Integer(this.glitchArt.offsetBrightness.getValue()));
				parameterMap.put("scanlines", new Boolean(!(this.glitchArt.offsetScanLines.getSelectedIndex() == 0)));
			} else if (algorithm instanceof PixelSlice) {
				parameterMap.put("distortionAmount", new Integer(this.glitchArt.pixelSliceAmount.getValue()));
			} else if (algorithm instanceof BrightnessFilter) {
				parameterMap.put("renderBrightness", new Integer(this.glitchArt.brightnessSlider.getValue()));
			} else if (algorithm instanceof RGBShiftFilter) {
				parameterMap.put("rgbShiftcolor", new Integer(this.glitchArt.rgbShiftColor.getSelectedIndex()));
				parameterMap.put("rgbShiftAmount", new Integer(this.glitchArt.rgbShiftAmount.getValue()));
			} else if (algorithm instanceof DataAsSound) {
				parameterMap.put("bitRateBlend", new Integer(this.glitchArt.dataAsSoundBitRate.getValue()));
			} else if (algorithm instanceof HorizontalPixelSort) {
				parameterMap.put("interval", new Integer(this.glitchArt.verticalInterval.getValue()));
			} else if (algorithm instanceof VerticalPixelGlitch) {
				parameterMap.put("distortionAmount", new Integer(this.glitchArt.randomGlitchDistortion.getValue()));
			} else if (algorithm instanceof BitSort) {
				parameterMap.put("bitSortVerticalInterval",
						new Integer(this.glitchArt.bitSortVerticalInterval.getValue()));
				parameterMap.put("bitSortHorizontalInterval",
						new Integer(this.glitchArt.bitSortHorizontalInterval.getValue()));
				parameterMap.put("bitSortDistortion", new Integer(this.glitchArt.bitSortDistortion.getValue()));
			}
			algorithm.setPixelGlitchParameters(parameterMap);
		}

		if (refreshImage)
		{
			refreshPreviewImage();
		}
	}

	public void refreshPreviewImage()
	{
		if (isBlank(this.glitchArt.txtPath.getText()) || originalImageBytes == null || originalImageBytes.isEmpty()) return;
		cancelRender();
		final long generation = ++renderGeneration;
		final List<byte[]> sourceFrames = new ArrayList<>(originalImageBytes);
		final boolean gif = isGIFImage();
		final GlitchController controller;
		try { controller = snapshotController(); }
		catch (Exception e) { JOptionPane.showMessageDialog(glitchArt, "Could not prepare effect chain: " + e.getMessage(), "Render error", JOptionPane.ERROR_MESSAGE); return; }
		renderTask = renderExecutor.submit(() -> {
			try {
				List<byte[]> rendered = new ArrayList<>(sourceFrames.size());
				for (byte[] frameBytes : sourceFrames) {
					if (Thread.currentThread().isInterrupted()) return;
					BufferedImage output = controller.getGlitchChain(new ByteArrayInputStream(frameBytes));
					rendered.add(ImageUtil.getImageBytes(output));
				}
				javax.swing.SwingUtilities.invokeLater(() -> {
					if (generation != renderGeneration) return;
					modifiedImageBytes = rendered;
					gifImageFramePreview = new ArrayList<>(rendered.size());
					try {
						for (byte[] bytes : rendered) gifImageFramePreview.add(new StretchIcon(ImageUtil.getImageFromBytes(bytes), glitchArt));
						if (!rendered.isEmpty()) {
							int frame = gif ? Math.min(glitchArt.gifFrameSlider.getValue(), rendered.size() - 1) : 0;
						icon = gifImageFramePreview.get(frame);
						glitchArt.lblImageRender.setIcon(icon);
						}
					} catch (Exception e) { showRenderError(generation, e); }
				});
			} catch (Exception e) {
				javax.swing.SwingUtilities.invokeLater(() -> showRenderError(generation, e));
			}
		});
	}

	private GlitchController snapshotController() throws Exception {
		List<GlitchAlgorithm> copy = new ArrayList<>();
		for (GlitchAlgorithm source : glitchController.getAlgorithmList()) {
			GlitchAlgorithm target = source.getClass().getDeclaredConstructor().newInstance();
			target.setPixelGlitchParameters(source.getPixelGlitchParameters());
			target.setIterations(source.getIterations());
			target.setSeed(source.getSeed());
			target.setSelectionPoint(source.getSelectionPoint());
			copy.add(target);
		}
		return new GlitchController(copy);
	}

	private void cancelRender() {
		++renderGeneration;
		if (renderTask != null) renderTask.cancel(true);
		renderExecutor.getQueue().clear();
	}

	private void showRenderError(long generation, Exception error) {
		if (generation != renderGeneration) return;
		logger.log(java.util.logging.Level.WARNING, "Preview render failed", error);
		JOptionPane.showMessageDialog(glitchArt, "Preview failed: " + error.getMessage(), "Render error", JOptionPane.ERROR_MESSAGE);
	}

	public void regeneratePreviewImage() { glitchController.randomizeSeeds(); refreshPreviewImage(); }

	public void saveRecipe() { chooseRecipe(true); }
	public void loadRecipe() { chooseRecipe(false); }
	private void chooseRecipe(boolean save) {
		JFileChooser chooser = new JFileChooser();
		chooser.setFileFilter(new FileNameExtensionFilter("Glitch Kernel recipe (*.gkrecipe)", "gkrecipe"));
		int result = save ? chooser.showSaveDialog(glitchArt) : chooser.showOpenDialog(glitchArt);
		if (result != JFileChooser.APPROVE_OPTION) return;
		File file = chooser.getSelectedFile();
		if (!file.getName().toLowerCase(java.util.Locale.ROOT).endsWith(".gkrecipe")) file = new File(file.getParentFile(), file.getName() + ".gkrecipe");
		try {
			if (save) io.laniakia.util.RecipeIO.save(file.toPath(), glitchController);
			else {
				glitchController = io.laniakia.util.RecipeIO.load(file.toPath());
				glitchArt.selectionPointManager.setGlitchController(glitchController);
				glitchArt.jAlgorithmList.setListData(glitchController.getGlitchAlgorithmChainList());
				if (!glitchController.getAlgorithmList().isEmpty()) glitchArt.jAlgorithmList.setSelectedIndex(0);
				if (!isBlank(glitchArt.txtPath.getText())) refreshPreviewImage();
			}
		} catch (Exception e) {
			JOptionPane.showMessageDialog(glitchArt, "Recipe operation failed: " + e.getMessage(), "Recipe error", JOptionPane.ERROR_MESSAGE);
		}
	}

	private static boolean isBlank(String value) { return value == null || value.trim().isEmpty(); }

	public void changeGIFFrame(int currentFrame)
	{
		if (this.isGIFImage() && currentFrame >= 0 && currentFrame < gifImageFramePreview.size())
		{
			logger.fine("Setting current gif frame to: " + currentFrame);
			icon = this.gifImageFramePreview.get(currentFrame);
			this.glitchArt.lblImageRender.setIcon(icon);
		}
	}

	private void resetPanelOptions()
	{
		logger.fine("Reseting all panels...");
		this.glitchArt.pixelSortPanel.setVisible(false);
		this.glitchArt.fractalSortPanel.setVisible(false);
		this.glitchArt.offsetSortPanel.setVisible(false);
		this.glitchArt.pixelSlicePanel.setVisible(false);
		this.glitchArt.randomPixelPanel.setVisible(false);
		this.glitchArt.fractalSortPanel.setVisible(false);
		this.glitchArt.dataAsSoundPanel.setVisible(false);
		this.glitchArt.rgbShiftPanel.setVisible(false);
		this.glitchArt.brightnessPanel.setVisible(false);
		this.glitchArt.bitSortPanel.setVisible(false);
		this.glitchArt.verticalPixelSortPanel.setVisible(false);
		this.glitchArt.randomPixelGlitchPanel.setVisible(false);
	}

	public GlitchArt getGlitchArt()
	{
		return glitchArt;
	}

	public void setGlitchArt(GlitchArt glitchArt)
	{
		this.glitchArt = glitchArt;
	}

	public Map<GlitchTypes, JPanel> getjPanelMapping()
	{
		return jPanelMapping;
	}

	public void setjPanelMapping(Map<GlitchTypes, JPanel> jPanelMapping)
	{
		this.jPanelMapping = jPanelMapping;
	}

	public GlitchController getGlitchController()
	{
		return glitchController;
	}

	public void setGlitchController(GlitchController glitchController)
	{
		this.glitchController = glitchController;
	}

	public int getFrameCount()
	{
		return frameCount;
	}

	public void setFrameCount(int frameCount)
	{
		this.frameCount = frameCount;
	}

	public boolean isGIFImage()
	{
		return isGIFImage;
	}

	public void setGIFImage(boolean isGIFImage)
	{
		this.isGIFImage = isGIFImage;
	}
}
