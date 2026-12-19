<script lang="ts">
	import FormField from '$lib/components/ui/FormField.svelte';
	import { INPUT_CLASS } from '$lib/components/ui/input-styles';

	type AnnouncementLevel = 'info' | 'warning';

	type Props = {
		message: string;
		level: AnnouncementLevel;
	};

	let { message = $bindable(), level = $bindable() }: Props = $props();

	const MAX_CHARACTERS = 1000;
</script>

<FormField
	label="Message"
	hint="Shown at the top of every page for everyone who is signed in. Markdown links, bold and lists work. Leave empty to hide it"
>
	<textarea
		bind:value={message}
		rows="3"
		maxlength={MAX_CHARACTERS}
		placeholder="ZuluDrive will be down for maintenance on Saturday from 8:00 to 9:00."
		class="{INPUT_CLASS} h-auto py-2"
	></textarea>
</FormField>
<FormField label="Style" hint="People can close the banner. It shows again when the message changes">
	<select bind:value={level} class="{INPUT_CLASS} sm:w-60">
		<option value="info">Information</option>
		<option value="warning">Warning</option>
	</select>
</FormField>
